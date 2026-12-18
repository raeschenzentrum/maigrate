//! Stufe 5: Procedures einspielen, mit LLM und Reparaturschleife.
//!
//! Teradata meldet bei einer fehlerhaften Procedure über den Treiber nur Fehler 5526,
//! ohne die Meldungen des Compilers. maigrate prüft darum nach einem 5526 jedes Statement
//! der Procedure einzeln mit `EXPLAIN` (Variablen als `CAST(NULL AS typ)`) und gibt den
//! ersten echten Fehler an das LLM weiter.

use std::collections::{BTreeSet, HashMap, HashSet};

use anyhow::Result;

use crate::config::Config;
use crate::deploy::{RunReport, Step, ViewOutcome, outcome_detail, run, up};
use crate::lexer::{TokKind, Token, lex};
use crate::lint::lint;
use crate::llm::LlmClient;
use crate::pipeline::Translation;
use crate::progress::{Progress, Tracker};
use crate::rules::names::ident;
use crate::rules::proc::TargetProc;
use crate::td::{Executor, TdError, lit};

/// Fehler, die das LLM nicht beheben kann: Rechte fehlen.
const NOT_REPAIRABLE: &[u32] = &[5315, 3523, 3524];

#[allow(clippy::too_many_arguments)]
pub fn deploy_procs(
    exec: &mut dyn Executor,
    mut llm: Option<&mut LlmClient>,
    tr: &Translation,
    cfg: &Config,
    rep: &mut RunReport,
    dry_run: bool,
    existing: &HashSet<(String, String)>,
    sample: Option<usize>,
    progress: &mut dyn Progress,
) -> Result<()> {
    if tr.procs.is_empty() {
        return Ok(());
    }
    // Reihenfolge: aufgerufene Procedures zuerst
    let pos: HashMap<(String, String), usize> = tr
        .procs
        .iter()
        .enumerate()
        .map(|(i, v)| ((up(&v.database), up(&v.name)), i))
        .collect();
    let mut order = Vec::new();
    let mut state = vec![0u8; tr.procs.len()];
    fn visit(
        i: usize,
        tr: &Translation,
        pos: &HashMap<(String, String), usize>,
        state: &mut [u8],
        order: &mut Vec<usize>,
    ) {
        if state[i] != 0 {
            return;
        }
        state[i] = 1;
        for (d, n) in &tr.procs[i].proc_refs {
            if let Some(&j) = pos.get(&(up(d), up(n))) {
                visit(j, tr, pos, state, order);
            }
        }
        state[i] = 2;
        order.push(i);
    }
    let starts: Vec<usize> = match sample {
        Some(n) => sample_procs(tr, n, existing),
        None => (0..tr.procs.len()).collect(),
    };
    if cfg.gezielt.objekte.is_empty() {
        for i in starts {
            visit(i, tr, &pos, &mut state, &mut order);
        }
    } else {
        // Gezielt (C1): nur die gewählten Procedures; aufgerufene bestehen schon
        order = (0..tr.procs.len())
            .filter(|&i| crate::deploy::gezielt_hat(cfg, &tr.procs[i].database, &tr.procs[i].name))
            .collect();
    }

    // Recht zum Anlegen: Der Ersteller einer Datenbank hat CREATE PROCEDURE nicht von selbst.
    let dbs: BTreeSet<String> = order
        .iter()
        .map(|&i| tr.procs[i].database.clone())
        .collect();
    if !dry_run && !dbs.is_empty() {
        let user = match exec.exec("SELECT USER AS u")? {
            Ok(rows) => rows
                .first()
                .and_then(|r| r.get("u").cloned().flatten())
                .unwrap_or_default(),
            Err(e) => {
                rep.aborted = Some(format!("Benutzer lesen: {e}"));
                return Ok(());
            }
        };
        for d in &dbs {
            let sql = format!(
                "GRANT CREATE PROCEDURE, DROP PROCEDURE, EXECUTE PROCEDURE ON {} TO {}",
                ident(d),
                ident(user.trim())
            );
            run(exec, rep, d, "GRANT CREATE PROCEDURE", sql, dry_run)?;
        }
    }

    // Lesen über Datenbanken hinweg: Die Procedure und jede View, die sie liest (auch über
    // weitere Views), brauchen SELECT WITH GRANT OPTION auf die fremde Datenbank. Views aus
    // früheren Läufen haben das Recht nicht immer, darum setzt der Proc-Lauf es selbst.
    let ours: HashSet<String> = tr.databases.iter().map(|d| up(&d.name)).collect();
    let mut grants: BTreeSet<(String, String)> = BTreeSet::new();
    let vpos: HashMap<(String, String), usize> = tr
        .views
        .iter()
        .enumerate()
        .map(|(i, v)| ((up(&v.database), up(&v.name)), i))
        .collect();
    let mut views: BTreeSet<usize> = BTreeSet::new();
    let mut todo: Vec<(String, String)> = Vec::new();
    for &i in &order {
        let p = &tr.procs[i];
        for (d, _) in p.table_refs.iter().chain(&p.view_refs) {
            if !d.eq_ignore_ascii_case(&p.database) && ours.contains(&up(d)) {
                grants.insert((d.clone(), p.database.clone()));
            }
        }
        todo.extend(p.view_refs.iter().cloned());
    }
    while let Some((d, n)) = todo.pop() {
        if let Some(&j) = vpos.get(&(up(&d), up(&n)))
            && views.insert(j)
        {
            todo.extend(tr.views[j].view_refs.iter().cloned());
        }
    }
    let views: Vec<usize> = views.into_iter().collect();
    crate::deploy::view_grants(tr, &views, &mut grants);
    crate::deploy::send_grants(exec, rep, &grants, dry_run)?;
    let mut fgrants = BTreeSet::new();
    for &i in &order {
        for (d, _) in &tr.procs[i].func_refs {
            fgrants.insert((d.clone(), tr.procs[i].database.clone()));
        }
    }
    for &j in &views {
        for (d, _) in &tr.views[j].func_refs {
            fgrants.insert((d.clone(), tr.views[j].database.clone()));
        }
    }
    crate::deploy::send_func_grants(exec, rep, &fgrants, dry_run)?;

    let mut ok_procs: HashSet<(String, String)> = existing.clone();
    let mut tk = Tracker::start(progress, "Procedures", order.len());
    for i in order {
        let v = &tr.procs[i];
        let object = format!("{}.{}", v.database, v.name);
        tk.begin();
        let out = 'item: {
            let mut out = ViewOutcome {
                object: object.clone(),
                database: v.database.clone(),
                name: v.name.clone(),
                origin: "regel".into(),
                attempts: 0,
                ok: false,
                sql: v.sql.clone(),
                error: None,
                note: None,
                llm_secs: 0.0,
                llm_requests: 0,
                review: None,
            };
            let blocked = if !v.missing.is_empty() {
                Some(format!("Objekt fehlt im Bestand: {}", v.missing.join(", ")))
            } else if dry_run {
                None
            } else if let Some((d, n)) = v
                .table_refs
                .iter()
                .chain(&v.view_refs)
                .find(|r| !existing.contains(&(up(&r.0), up(&r.1))))
            {
                Some(format!("Objekt {d}.{n} nicht angelegt"))
            } else if let Some((d, n)) = v
                .proc_refs
                .iter()
                .find(|r| !ok_procs.contains(&(up(&r.0), up(&r.1))))
            {
                Some(format!("Procedure {d}.{n} nicht angelegt"))
            } else {
                None
            };
            if let Some(b) = blocked {
                out.note = Some(b);
                break 'item out;
            }
            let (reasons, context) = crate::deploy::gezielt_llm(
                cfg,
                &v.database,
                &v.name,
                &v.llm_reasons,
                proc_context(tr, v),
            );
            if !reasons.is_empty() {
                if dry_run {
                    out.note = Some(format!("LLM nötig: {}", v.llm_reasons.join("; ")));
                    break 'item out;
                }
                let Some(l) = llm.as_deref_mut() else {
                    out.note = Some(format!(
                        "LLM nicht konfiguriert; nötig für: {}",
                        v.llm_reasons.join("; ")
                    ));
                    break 'item out;
                };
                let t0 = std::time::Instant::now();
                tk.working(progress, &object, "LLM übersetzt");
                let res = l.translate_proc(&v.source_sql, &v.sql, &reasons, &context);
                out.llm_secs += t0.elapsed().as_secs_f64();
                out.llm_requests += 1;
                match res {
                    Ok(s) => {
                        out.sql = llm_sql(&s);
                        out.origin = "llm".into();
                    }
                    Err(e) => {
                        out.note = Some(format!("LLM-Fehler: {e}"));
                        break 'item out;
                    }
                }
            }
            if dry_run {
                rep.steps.push(Step {
                    object,
                    action: "REPLACE PROCEDURE".into(),
                    sql: out.sql.clone(),
                    executed: false,
                    ok: true,
                    error: None,
                    lint: vec![],
                });
                break 'item out;
            }
            loop {
                out.attempts += 1;
                let err = match check_proc_sql(&out.sql, &v.database, &v.name) {
                    Some(e) => e,
                    None => match exec.exec(&out.sql)? {
                        Ok(_) => {
                            out.ok = true;
                            out.error = None;
                            break;
                        }
                        Err(e) if e.code == Some(5526) => {
                            tk.working(progress, &object, "Fehler 5526: Statements einzeln prüfen");
                            diagnose(exec, &out.sql)?.unwrap_or(e)
                        }
                        Err(e) => e,
                    },
                };
                out.error = Some(err.clone());
                let repairable = !err.code.is_some_and(|c| NOT_REPAIRABLE.contains(&c));
                let can = repairable && out.attempts <= cfg.llm.max_repairs && llm.is_some();
                if !can {
                    break;
                }
                let l = llm.as_deref_mut().unwrap();
                let t0 = std::time::Instant::now();
                tk.working(
                    progress,
                    &object,
                    &format!("LLM repariert nach Fehler {}", err.code.unwrap_or(0)),
                );
                let res = l.repair_proc(&v.source_sql, &out.sql, &err.to_string(), &context);
                out.llm_secs += t0.elapsed().as_secs_f64();
                out.llm_requests += 1;
                match res {
                    Ok(s) => {
                        out.sql = llm_sql(&s);
                        out.origin = "llm".into();
                    }
                    Err(e) => {
                        out.note = Some(format!("LLM-Fehler: {e}"));
                        break;
                    }
                }
            }
            if out.ok {
                ok_procs.insert((up(&v.database), up(&v.name)));
            }
            crate::deploy::review_llm(
                &mut out,
                &v.sql,
                &v.source_sql,
                false,
                tr,
                cfg,
                llm.as_deref_mut(),
                &mut tk,
                progress,
            );
            rep.steps.push(Step {
                object,
                action: if out.attempts > 1 {
                    format!(
                        "REPLACE PROCEDURE ({} Versuche, {})",
                        out.attempts, out.origin
                    )
                } else {
                    format!("REPLACE PROCEDURE ({})", out.origin)
                },
                sql: out.sql.clone(),
                executed: true,
                ok: out.ok,
                error: out.error.clone(),
                lint: vec![],
            });
            out
        };
        match &out.note {
            Some(n) => tk.skipped(progress, &out.object, n.clone()),
            None => tk.done(progress, &out.object, out.ok, outcome_detail(&out)),
        }
        rep.procs.push(out);
    }
    if let Some(l) = llm {
        rep.llm_calls = l.calls;
    }
    Ok(())
}

/// Stichprobe: halb mit LLM-Bedarf, halb über Regeln, gleichmässig verteilt.
/// Nur Procedures, deren Tabellen und Views schon bestehen.
fn sample_procs(tr: &Translation, n: usize, existing: &HashSet<(String, String)>) -> Vec<usize> {
    let sendable: Vec<usize> = (0..tr.procs.len())
        .filter(|&i| {
            let p = &tr.procs[i];
            p.missing.is_empty()
                && p.table_refs
                    .iter()
                    .chain(&p.view_refs)
                    .all(|r| existing.contains(&(up(&r.0), up(&r.1))))
        })
        .collect();
    let llm: Vec<usize> = sendable
        .iter()
        .copied()
        .filter(|&i| !tr.procs[i].llm_reasons.is_empty())
        .collect();
    let rest: Vec<usize> = sendable
        .iter()
        .copied()
        .filter(|&i| tr.procs[i].llm_reasons.is_empty())
        .collect();
    // halb LLM, halb Regeln, damit beide Wege geprüft werden
    let want_llm = n.div_ceil(2).min(llm.len());
    let mut pick = spread(&llm, want_llm);
    let need = n.saturating_sub(pick.len());
    pick.extend(spread(&rest, need));
    pick
}

fn spread(v: &[usize], n: usize) -> Vec<usize> {
    if n == 0 || v.is_empty() {
        return Vec::new();
    }
    let step = (v.len() as f64 / n as f64).max(1.0);
    let mut out = Vec::new();
    let mut k = 0.0;
    while out.len() < n && (k as usize) < v.len() {
        out.push(v[k as usize]);
        k += step;
    }
    out
}

/// Kontext fürs LLM: Spalten der Tabellen, auf die die Procedure verweist.
fn proc_context(tr: &Translation, v: &TargetProc) -> String {
    let mut s = String::from("Referenced objects in Teradata (name: columns):\n");
    for (d, n) in &v.table_refs {
        if let Some(t) = tr
            .tables
            .iter()
            .find(|t| t.database.eq_ignore_ascii_case(d) && t.name.eq_ignore_ascii_case(n))
        {
            s.push_str(&format!("- {d}.{n}: {}\n", t.columns.join(", ")));
        }
    }
    for (d, n) in &v.view_refs {
        s.push_str(&format!("- {d}.{n} (view)\n"));
    }
    for (d, n) in &v.proc_refs {
        s.push_str(&format!("- {d}.{n} (procedure)\n"));
    }
    if !v.notes.is_empty() {
        s.push_str(
            "\nDecisions already made by the rules (keep them; removed calls stay removed):\n",
        );
        for n in &v.notes {
            s.push_str(&format!("- {n}\n"));
        }
    }
    s
}

/// Antwort des LLM aufbereiten: weggelassene Aufrufe entfernen, `REPLACE PROCEDURE … ;`,
/// danach Reste aufräumen (unbenutzte Variablen, Prüfungen ohne Wirkung).
fn llm_sql(s: &str) -> String {
    crate::rules::prune::prune_proc(&normalize_proc_sql(&strip_dropped_calls(s))).0
}

/// Entfernt `CALL db.name(…);` für Procedures, deren Regel `drop` sagt. Das LLM baut
/// solche Aufrufe aus der Quelle sonst wieder ein.
fn strip_dropped_calls(sql: &str) -> String {
    strip_calls(sql, |n| {
        crate::rules::book::active()
            .call_rule(n)
            .is_some_and(|r| r.action == "drop")
    })
}

fn strip_calls(sql: &str, drop: impl Fn(&str) -> bool) -> String {
    let b = sql.as_bytes();
    let lower = sql.to_ascii_lowercase();
    let mut out = String::with_capacity(sql.len());
    let mut pos = 0;
    let mut from = 0;
    while let Some(k) = lower[from..].find("call") {
        let start = from + k;
        from = start + 4;
        let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
        if (start > 0 && word(b[start - 1])) || b.get(start + 4).is_some_and(|&c| word(c)) {
            continue;
        }
        let Some(open) = sql[start..].find('(').map(|o| start + o) else {
            break;
        };
        let name = sql[start + 4..open].trim();
        if name.is_empty() || name.contains(|c: char| c.is_whitespace() || c == ';') {
            continue;
        }
        let last = name.rsplit('.').next().unwrap_or(name).trim_matches('"');
        if !drop(last) {
            continue;
        }
        let mut d = 0;
        let mut close = None;
        for (i, c) in sql[open..].char_indices() {
            match c {
                '(' => d += 1,
                ')' => {
                    d -= 1;
                    if d == 0 {
                        close = Some(open + i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(close) = close else { break };
        let mut end = close + 1;
        let rest = &sql[end..];
        let ws = rest.len() - rest.trim_start_matches([' ', '\t']).len();
        if rest[ws..].starts_with(';') {
            end += ws + 1;
        }
        // ganze Zeile entfernen, wenn sonst nichts darauf steht
        let line_start = sql[..start].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let mut cut = start;
        if sql[line_start..start].trim().is_empty() {
            cut = line_start;
            if sql[end..].starts_with("\r\n") {
                end += 2;
            } else if sql[end..].starts_with('\n') {
                end += 1;
            }
        }
        out.push_str(&sql[pos..cut]);
        pos = end;
        from = end;
    }
    out.push_str(&sql[pos..]);
    out
}

/// `CREATE PROCEDURE` → `REPLACE PROCEDURE`; am Ende genau ein `;`.
fn normalize_proc_sql(s: &str) -> String {
    let t = s.trim().trim_end_matches(';').trim();
    let upper = t.to_uppercase();
    let t = match ["CREATE OR REPLACE PROCEDURE", "CREATE PROCEDURE"]
        .iter()
        .find(|p| upper.starts_with(*p))
    {
        Some(p) => format!("REPLACE PROCEDURE{}", &t[p.len()..]),
        None => t.to_owned(),
    };
    format!("{t};")
}

/// Prüft die Procedure vor dem Senden: richtiger Name, kein `:name`, keine verbotenen Muster.
fn check_proc_sql(sql: &str, db: &str, name: &str) -> Option<TdError> {
    let norm: String = sql.to_uppercase().replace('"', "");
    let want = format!(
        "REPLACE PROCEDURE {}.{}",
        db.to_uppercase(),
        name.to_uppercase()
    );
    if !norm
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .starts_with(&want)
    {
        return Some(TdError {
            code: None,
            message: format!("Statement muss mit «{want}» beginnen"),
        });
    }
    let found = lint(sql);
    if !found.is_empty() {
        return Some(TdError {
            code: None,
            message: format!(
                "{}. Variables and parameters must be written without a colon.",
                found.join("; ")
            ),
        });
    }
    None
}

/// Wörter, mit denen ein prüfbares Statement beginnt.
const DML: &[&str] = &["INSERT", "UPDATE", "DELETE", "SELECT", "MERGE", "CALL"];

/// Sucht nach einem 5526 den ersten Fehler, den Teradata für ein einzelnes Statement meldet.
pub fn diagnose(exec: &mut dyn Executor, sql: &str) -> Result<Option<TdError>> {
    let toks: Vec<Token> = lex(sql).into_iter().flat_map(|b| b.tokens).collect();
    let Some(begin) = toks.iter().position(|t| t.is_kw("BEGIN")) else {
        return Ok(None);
    };
    // Variablen: Parameter und DECLARE
    let mut vars: HashMap<String, String> = HashMap::new();
    if let Some(open) = toks[..begin].iter().position(|t| t.is_sym('(')) {
        let mut d = 0;
        let mut close = open;
        for (i, t) in toks.iter().enumerate().skip(open) {
            if t.is_sym('(') {
                d += 1;
            } else if t.is_sym(')') {
                d -= 1;
                if d == 0 {
                    close = i;
                    break;
                }
            }
        }
        for a in split_top(&toks[open + 1..close], ',') {
            let a: Vec<&Token> = a
                .iter()
                .filter(|t| !(t.is_kw("IN") || t.is_kw("OUT") || t.is_kw("INOUT")))
                .collect();
            if a.len() >= 2 {
                vars.insert(up(&a[0].text), render(&a[1..]));
            }
        }
    }
    let body = &toks[begin + 1..];
    let stmts = split_top(body, ';');
    let mut volatile: HashSet<String> = HashSet::new();
    for s in &stmts {
        if s.first().is_some_and(|t| t.is_kw("DECLARE"))
            && s.len() >= 3
            && !s
                .iter()
                .any(|t| t.is_kw("CURSOR") || t.is_kw("HANDLER") || t.is_kw("CONDITION"))
        {
            let end = s.iter().position(|t| t.is_kw("DEFAULT")).unwrap_or(s.len());
            let ty: Vec<&Token> = s[2..end].iter().collect();
            vars.insert(up(&s[1].text), render(&ty));
        }
        if let Some(k) = s.iter().position(|t| t.is_kw("VOLATILE"))
            && let Some(n) = s.iter().skip(k).position(|t| t.is_kw("TABLE"))
            && let Some(name) = s.get(k + n + 1)
        {
            volatile.insert(up(&name.text));
        }
    }
    for s in &stmts {
        // erstes prüfbares Wort auf Tiefe 0
        let mut d = 0;
        let mut start = None;
        for (i, t) in s.iter().enumerate() {
            if t.is_sym('(') {
                d += 1;
            } else if t.is_sym(')') {
                d -= 1;
            } else if d == 0 && DML.iter().any(|k| t.is_kw(k)) {
                start = Some(i);
                break;
            } else if d == 0 && t.is_kw("SET") {
                break;
            }
        }
        let Some(k) = start else { continue };
        let st = &s[k..];
        if st.iter().any(|t| volatile.contains(&up(&t.text))) {
            continue;
        }
        if st[0].is_kw("CALL") {
            if let Some(e) = check_call(exec, st)? {
                return Ok(Some(e));
            }
            continue;
        }
        // SELECT … INTO v FROM: INTO-Teil weg
        let mut probe: Vec<String> = Vec::new();
        let mut skip_into = false;
        for (i, t) in st.iter().enumerate() {
            if st[0].is_kw("SELECT") && t.is_kw("INTO") {
                skip_into = true;
                continue;
            }
            if skip_into {
                if t.is_kw("FROM") {
                    skip_into = false;
                } else {
                    continue;
                }
            }
            let is_var = t.kind == TokKind::Word
                && vars.contains_key(&up(&t.text))
                && !(i > 0 && st[i - 1].is_sym('.'))
                && !st.get(i + 1).is_some_and(|n| n.is_sym('.'));
            if is_var {
                probe.push(format!("CAST(NULL AS {})", vars[&up(&t.text)]));
            } else {
                probe.push(token_text(t));
            }
        }
        let text = glue(&probe);
        if let Err(e) = exec.exec(&format!("EXPLAIN {text}"))? {
            let short: String = text.chars().take(300).collect();
            return Ok(Some(TdError {
                code: e.code,
                message: format!(
                    "{} (Teradata meldet für die Procedure nur 5526; dieser Fehler stammt aus dem einzeln geprüften Statement: {short})",
                    e.message
                ),
            }));
        }
    }
    Ok(Some(TdError {
        code: Some(5526),
        message: "Stored Procedure is not created/replaced due to error(s). Teradata gives no details. \
                  All INSERT/UPDATE/DELETE/SELECT/CALL statements were checked one by one and are fine, \
                  so the error is in DECLARE, SET, IF/WHILE, a handler or the parameter list."
            .into(),
    }))
}

/// `CALL db.name(…)`: Gibt es die Procedure?
fn check_call(exec: &mut dyn Executor, st: &[Token]) -> Result<Option<TdError>> {
    let (Some(db), Some(name)) = (st.get(1), st.get(3)) else {
        return Ok(None);
    };
    if !st.get(2).is_some_and(|t| t.is_sym('.')) {
        return Ok(None);
    }
    let sql = format!(
        "SELECT 1 AS x FROM DBC.TablesV WHERE DatabaseName = {} AND TableName = {} AND TableKind IN ('P', 'E')",
        lit(&db.text),
        lit(&name.text)
    );
    match exec.exec(&sql)? {
        Ok(rows) if rows.is_empty() => Ok(Some(TdError {
            code: Some(5495),
            message: format!(
                "Stored Procedure {}.{} does not exist (called with CALL)",
                db.text, name.text
            ),
        })),
        _ => Ok(None),
    }
}

/// Teilt Tokens an `sep` auf Tiefe 0.
fn split_top(t: &[Token], sep: char) -> Vec<Vec<Token>> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    let mut d = 0;
    for x in t {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        }
        if d == 0 && x.is_sym(sep) {
            out.push(std::mem::take(&mut cur));
            continue;
        }
        cur.push(x.clone());
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn token_text(t: &Token) -> String {
    match t.kind {
        TokKind::Str => format!("'{}'", t.text.replace('\'', "''")),
        TokKind::Ident => format!("\"{}\"", t.text.replace('"', "\"\"")),
        _ => t.text.clone(),
    }
}

fn render(t: &[&Token]) -> String {
    glue(&t.iter().map(|x| token_text(x)).collect::<Vec<_>>())
}

/// Fügt Tokens als Teradata-SQL zusammen: `a.b`, `f(x)`, `<>`, `||`.
fn glue(parts: &[String]) -> String {
    let mut s = String::new();
    let mut prev = "";
    for p in parts {
        let glue = prev.is_empty()
            || prev == "."
            || prev == "("
            || p == "."
            || p == ")"
            || p == ","
            || (["<", ">", "!", "|"].contains(&prev) && [">", "=", "|"].contains(&p.as_str()));
        if !glue {
            s.push(' ');
        }
        s.push_str(p);
        prev = p;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aufrufe_mit_drop_entfernen() {
        let sql = "REPLACE PROCEDURE D.P ()\nBEGIN\n  INSERT INTO D.T SELECT 1;\n  CALL D.LOG('a', f(1), v_x);\n  call \"D\".\"LOG\" (1) ;\n  CALL D.KEEP(1);\n  SET v_recall = 1;\nEND;";
        let r = strip_calls(sql, |n| n.eq_ignore_ascii_case("LOG"));
        assert_eq!(
            r,
            "REPLACE PROCEDURE D.P ()\nBEGIN\n  INSERT INTO D.T SELECT 1;\n  CALL D.KEEP(1);\n  SET v_recall = 1;\nEND;"
        );
    }
    use crate::td::Row;

    struct Fake {
        sent: Vec<String>,
    }
    impl Executor for Fake {
        fn exec(&mut self, sql: &str) -> Result<Result<Vec<Row>, TdError>> {
            self.sent.push(sql.to_owned());
            if sql.contains("FEHLT") {
                return Ok(Err(TdError {
                    code: Some(3807),
                    message: "Object 'X.FEHLT' does not exist.".into(),
                }));
            }
            Ok(Ok(vec![]))
        }
    }

    #[test]
    fn diagnose_findet_statement() {
        let mut f = Fake { sent: vec![] };
        let sql = "REPLACE PROCEDURE X.P (IN p_a INTEGER)\nBEGIN\n  DECLARE v_n VARCHAR(10) CHARACTER SET UNICODE;\n  \
                   DELETE FROM X.T ALL;\n  IF p_a > 1 THEN INSERT INTO X.T SELECT p_a, v_n FROM X.U WHERE a <> 1; END IF;\n  \
                   INSERT INTO X.FEHLT SELECT 1;\nEND;";
        let e = diagnose(&mut f, sql).unwrap().unwrap();
        assert_eq!(e.code, Some(3807));
        assert!(f.sent.contains(&"EXPLAIN DELETE FROM X.T ALL".to_string()));
        assert!(f.sent.contains(
            &"EXPLAIN INSERT INTO X.T SELECT CAST(NULL AS INTEGER), CAST(NULL AS VARCHAR (10) CHARACTER SET UNICODE) FROM X.U WHERE a <> 1"
                .to_string()
        ), "{:?}", f.sent);
    }

    #[test]
    fn normalisieren() {
        assert_eq!(
            normalize_proc_sql("CREATE PROCEDURE a.b () BEGIN END;\n"),
            "REPLACE PROCEDURE a.b () BEGIN END;"
        );
    }
}
