//! Stufe 5: Skripte (Updates, Ladeprozesse) als Teradata-SQL.
//!
//! Ein Skript ist eine Datei mit Anweisungen statt Objekten. Je Batch:
//! - ohne Variablen und Ablaufsteuerung: einzelne Statements. Prüf-`SELECT` gehen über die
//!   View-Regeln, alles andere über die Regeln der Procedures (gleiche Statements).
//! - mit Variablen, `IF`, `WHILE`: eine temporäre Procedure, die das Skript anlegt, aufruft
//!   und wieder löscht. Teradata kennt Variablen nur in Procedures.
//!
//! mAIgrate führt Skripte nicht aus; das ist Teil der Loads (T3).

use serde::Serialize;

use super::names::ident;
use super::proc::{ProcCatalog, split_statements, translate_proc};
use super::table::Status;
use super::view::{Catalog, Ctx, ViewRules, alias_eq, render, rw, split_args, strip_hints};
use crate::config::Config;
use crate::lexer::Token;
use crate::model::Loc;
use crate::parse::{ProcDef, ScriptBatch, render_tokens};

#[derive(Debug, Clone, Serialize)]
pub struct TargetBatch {
    pub loc: Loc,
    /// `statements` oder `procedure` (temporäre Procedure).
    pub mode: &'static str,
    /// Teradata-SQL, Statements mit `;`.
    pub sql: Vec<String>,
    pub llm_reasons: Vec<String>,
    pub missing: Vec<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TargetScript {
    pub file: String,
    /// Ziel-Datenbank des ersten Batches (für die Ablage).
    pub database: String,
    pub status: Status,
    pub batches: Vec<TargetBatch>,
}

/// Übersetzt die Batches einer Datei. `target_db`: Ziel-Datenbank zu einer Quell-Datenbank.
pub fn translate_script(
    file: &str,
    batches: &[&ScriptBatch],
    target_db: &dyn Fn(&str) -> Option<String>,
    cat: &Catalog,
    procs: &ProcCatalog,
    cfg: &Config,
) -> TargetScript {
    let mut out = Vec::new();
    let stem: String = file
        .rsplit('/')
        .next()
        .unwrap_or(file)
        .trim_end_matches(".sql")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let mut first_db = None;
    for (n, b) in batches.iter().enumerate() {
        // Datenbank: aus USE, sonst aus dem ersten dreiteiligen Namen
        let src_db = b.database.clone().or_else(|| first_db_name(&b.tokens));
        let Some(src_db) = src_db else {
            out.push(TargetBatch {
                loc: b.loc.clone(),
                mode: "statements",
                sql: Vec::new(),
                llm_reasons: Vec::new(),
                missing: vec!["Datenbank unbekannt (kein USE, kein dreiteiliger Name)".into()],
                notes: Vec::new(),
            });
            continue;
        };
        let tdb = target_db(&src_db).unwrap_or_else(|| src_db.clone());
        first_db.get_or_insert(tdb.clone());
        // IF EXISTS … DROP TABLE x: in Skripten nötig, damit ein zweiter Lauf geht
        if b.drops.is_some() {
            let k = b
                .tokens
                .windows(2)
                .position(|w| w[0].is_kw("DROP") && w[1].is_kw("TABLE"))
                .map(|p| p + 2)
                .unwrap_or(b.tokens.len());
            let end = name_end(&b.tokens, k);
            let mut c = ctx(&src_db, cat, cfg, &[]);
            let name = table_name(&b.tokens[k..end], &mut c);
            out.push(TargetBatch {
                loc: b.loc.clone(),
                mode: "statements",
                sql: vec![format!("DROP TABLE {name};")],
                llm_reasons: c.r.llm,
                missing: c.r.missing,
                notes: vec![
                    "IF EXISTS … DROP TABLE: Fehler 3807 (Tabelle fehlt) beim ersten Lauf ist erwartet".into(),
                ],
            });
            continue;
        }
        let needs_proc = b.tokens.iter().any(|t| {
            t.text.starts_with('@') && !t.text.starts_with("@@")
                || t.is_kw("IF")
                || t.is_kw("WHILE")
                || t.is_kw("GOTO")
        });
        if needs_proc {
            let name: String = format!("MG_SKRIPT_{stem}_{}", n + 1)
                .chars()
                .take(super::names::max_name_len())
                .collect();
            let r = translate_proc(
                &pseudo_proc(&src_db, &name, &b.tokens, &b.loc),
                &tdb,
                &name,
                cat,
                procs,
                cfg,
            );
            let q = format!("{}.{}", ident(&tdb), ident(&name));
            out.push(TargetBatch {
                loc: b.loc.clone(),
                mode: "procedure",
                sql: vec![
                    r.sql.trim_end().trim_end_matches(';').to_owned() + ";",
                    format!("CALL {q}();"),
                    format!("DROP PROCEDURE {q};"),
                ],
                llm_reasons: r.llm,
                missing: r.missing,
                notes: {
                    let mut v = r.notes;
                    v.push(
                        "Variablen oder Ablaufsteuerung: als temporäre Procedure (anlegen, aufrufen, löschen); braucht CREATE PROCEDURE"
                            .into(),
                    );
                    v
                },
            });
            continue;
        }
        // Einzelne Statements
        let mut tb = TargetBatch {
            loc: b.loc.clone(),
            mode: "statements",
            sql: Vec::new(),
            llm_reasons: Vec::new(),
            missing: Vec::new(),
            notes: Vec::new(),
        };
        for s in split_statements(&b.tokens) {
            // CREATE [UNIQUE] [NON]CLUSTERED INDEX n ON t (spalten): Teradata-Index
            if s.first().is_some_and(|x| x.is_kw("CREATE"))
                && s.iter().take(5).any(|x| x.is_kw("INDEX"))
            {
                let mut c = ctx(&src_db, cat, cfg, &[]);
                match create_index(&s, &mut c) {
                    Ok(q) => tb.sql.push(q),
                    Err(e) => tb.llm_reasons.push(e),
                }
                tb.missing.extend(c.r.missing);
                continue;
            }
            // SELECT … INTO neue_tabelle: CREATE TABLE … AS (SELECT …) WITH DATA
            if s.first().is_some_and(|x| x.is_kw("SELECT"))
                && let Some(into) = into_pos(&s)
            {
                let end = name_end(&s, into + 1);
                let mut sel: Vec<Token> = s[..into].to_vec();
                sel.extend(s[end..].iter().cloned());
                let mut c = ctx(&src_db, cat, cfg, &sel);
                let target = table_name(&s[into + 1..end], &mut c);
                let t = alias_eq(strip_hints(&sel));
                let q = render(&rw(&t, &mut c));
                tb.sql.push(format!(
                    "CREATE MULTISET TABLE {target} AS ({q}) WITH DATA NO PRIMARY INDEX;"
                ));
                tb.notes.push(
                    "SELECT … INTO wird CREATE MULTISET TABLE … AS (…) WITH DATA NO PRIMARY INDEX"
                        .into(),
                );
                tb.llm_reasons.extend(c.r.llm);
                tb.missing.extend(c.r.missing);
                continue;
            }
            if s.first().is_some_and(|x| x.is_kw("SELECT")) && !s.iter().any(|x| x.is_kw("INTO")) {
                let mut c = Ctx {
                    db: &src_db,
                    cat,
                    cfg,
                    r: ViewRules::default(),
                    dec_vars: Default::default(),
                    vars: Default::default(),
                    aliases: Default::default(),
                    local: super::view::cte_names(&s),
                };
                let t = alias_eq(strip_hints(&s));
                tb.sql.push(format!("{};", render(&rw(&t, &mut c))));
                tb.llm_reasons.extend(c.r.llm);
                tb.missing.extend(c.r.missing);
                continue;
            }
            let r = translate_proc(
                &pseudo_proc(&src_db, "S", &s, &b.loc),
                &tdb,
                "S",
                cat,
                procs,
                cfg,
            );
            tb.sql.extend(proc_body(&r.sql));
            tb.llm_reasons.extend(r.llm);
            tb.missing.extend(r.missing);
            tb.notes.extend(r.notes);
        }
        for v in [&mut tb.llm_reasons, &mut tb.missing, &mut tb.notes] {
            v.sort();
            v.dedup();
        }
        out.push(tb);
    }
    let status = if out.iter().any(|b| !b.missing.is_empty()) {
        Status::Manuell
    } else if out.iter().any(|b| !b.llm_reasons.is_empty()) {
        Status::Warnung
    } else {
        Status::Ok
    };
    TargetScript {
        file: file.to_owned(),
        database: first_db.unwrap_or_default(),
        status,
        batches: out,
    }
}

fn ctx<'a>(db: &'a str, cat: &'a Catalog, cfg: &'a Config, t: &[Token]) -> Ctx<'a> {
    Ctx {
        db,
        cat,
        cfg,
        r: ViewRules::default(),
        dec_vars: Default::default(),
        vars: Default::default(),
        aliases: Default::default(),
        local: super::view::cte_names(t),
    }
}

/// `CREATE [UNIQUE] [CLUSTERED|NONCLUSTERED] INDEX n ON t (a ASC, b) [WITH …] [ON fg]`
/// als `CREATE [UNIQUE] INDEX n (a, b) ON t;`. Gefilterte Indizes gibt es in Teradata nicht.
fn create_index(s: &[Token], c: &mut Ctx) -> Result<String, String> {
    let unique = s.iter().take(4).any(|x| x.is_kw("UNIQUE"));
    let ix = s
        .iter()
        .position(|x| x.is_kw("INDEX"))
        .ok_or("CREATE INDEX nicht lesbar")?;
    let name = s
        .get(ix + 1)
        .filter(|x| x.is_name())
        .ok_or("CREATE INDEX nicht lesbar")?;
    if s[..ix].iter().any(|x| x.is_kw("COLUMNSTORE")) {
        return Err("Columnstore-Index: gibt es in Teradata nicht".into());
    }
    let on = s
        .iter()
        .position(|x| x.is_kw("ON"))
        .ok_or("CREATE INDEX nicht lesbar")?;
    let open = s[on..]
        .iter()
        .position(|x| x.is_sym('('))
        .map(|p| p + on)
        .ok_or("CREATE INDEX nicht lesbar")?;
    let close = super::view::matching(s, open);
    if s[close..].iter().any(|x| x.is_kw("WHERE")) {
        return Err("gefilterter Index (WHERE): gibt es in Teradata nicht".into());
    }
    if s[close..].iter().any(|x| x.is_kw("INCLUDE")) {
        return Err("Index mit INCLUDE: gibt es in Teradata nicht".into());
    }
    let table = table_name(&s[on + 1..open], c);
    let cols: Vec<String> = split_args(&s[open + 1..close])
        .iter()
        .filter_map(|a| a.first())
        .map(|x| ident(&super::names::target_name(&x.text).0))
        .collect();
    Ok(format!(
        "CREATE {}INDEX {} ({}) ON {table};",
        if unique { "UNIQUE " } else { "" },
        ident(&super::names::target_name(&name.text).0),
        cols.join(", ")
    ))
}

/// `INTO` auf Tiefe 0 in einem SELECT.
fn into_pos(s: &[Token]) -> Option<usize> {
    let mut d = 0;
    for (i, x) in s.iter().enumerate() {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        } else if d == 0 && x.is_kw("INTO") {
            return Some(i);
        }
    }
    None
}

/// Ende eines mehrteiligen Namens ab Position k: Name, dann `.`-Teile (`a.b.c`, `a..c`).
fn name_end(t: &[Token], k: usize) -> usize {
    let mut i = k;
    if !t.get(i).is_some_and(|x| x.is_name()) {
        return i;
    }
    i += 1;
    while t.get(i).is_some_and(|x| x.is_sym('.')) {
        i += 1;
        if t.get(i).is_some_and(|x| x.is_sym('.')) {
            continue;
        }
        if t.get(i).is_some_and(|x| x.is_name()) {
            i += 1;
        }
    }
    i
}

/// Tabellenname im Ziel, aufgelöst wie nach FROM.
fn table_name(parts: &[Token], c: &mut Ctx) -> String {
    let mut t = vec![Token {
        kind: crate::lexer::TokKind::Word,
        text: "FROM".into(),
        line: parts.first().map(|x| x.line).unwrap_or(0),
    }];
    t.extend(parts.iter().cloned());
    render(&rw(&t, c))
        .trim_start_matches("FROM")
        .trim()
        .to_owned()
}

/// Tabellen, die ein Skript mit `SELECT … INTO` anlegt: (Datenbank, Schema, Name) der Quelle.
/// Die Pipeline nimmt sie vorab in den Katalog, damit folgende Statements sie finden.
pub fn select_into_targets(b: &ScriptBatch) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for s in split_statements(&b.tokens) {
        if !s.first().is_some_and(|x| x.is_kw("SELECT")) {
            continue;
        }
        let Some(into) = into_pos(&s) else { continue };
        let end = name_end(&s, into + 1);
        let parts: Vec<Option<String>> = {
            let mut v = Vec::new();
            let mut prev_dot = true;
            for x in &s[into + 1..end] {
                if x.is_sym('.') {
                    if prev_dot {
                        v.push(None);
                    }
                    prev_dot = true;
                } else {
                    v.push(Some(x.text.clone()));
                    prev_dot = false;
                }
            }
            v
        };
        let db = b.database.clone().unwrap_or_default();
        let get = |p: &Option<String>, d: &str| p.clone().unwrap_or_else(|| d.to_owned());
        let k = match parts.len() {
            1 => (db, "dbo".to_owned(), get(&parts[0], "")),
            2 => (db, get(&parts[0], "dbo"), get(&parts[1], "")),
            3 => (
                get(&parts[0], &db),
                get(&parts[1], "dbo"),
                get(&parts[2], ""),
            ),
            _ => continue,
        };
        if !k.2.starts_with('#') && !k.0.is_empty() {
            out.push(k);
        }
    }
    out
}

fn pseudo_proc(db: &str, name: &str, body: &[Token], loc: &Loc) -> ProcDef {
    ProcDef {
        database: db.to_owned(),
        schema: "dbo".into(),
        name: name.to_owned(),
        params: Vec::new(),
        body: body.to_vec(),
        source_sql: render_tokens(body),
        loc: loc.clone(),
    }
}

/// Statements zwischen `BEGIN` und `END;` einer Procedure, ohne Einzug.
fn proc_body(sql: &str) -> Vec<String> {
    let lines: Vec<&str> = sql.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.trim() == "BEGIN")
        .map(|p| p + 1);
    let end = lines.iter().rposition(|l| l.trim() == "END;");
    let (Some(a), Some(e)) = (start, end) else {
        return vec![sql.to_owned()];
    };
    // Zeilen zu Statements zusammenfassen: bis `;` am Zeilenende
    let mut out = Vec::new();
    let mut cur = String::new();
    for l in &lines[a..e] {
        let l = l.strip_prefix("  ").unwrap_or(l);
        if l.trim_start().starts_with("--") && cur.is_empty() {
            out.push(l.to_owned());
            continue;
        }
        if !cur.is_empty() {
            cur.push('\n');
        }
        cur.push_str(l);
        if l.trim_end().ends_with(';') {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Datenbank des ersten dreiteiligen Namens `db.schema.obj` (auch `db..obj`).
fn first_db_name(t: &[Token]) -> Option<String> {
    for i in 0..t.len().saturating_sub(2) {
        if t[i].is_name() && t[i + 1].is_sym('.') {
            let third = if t[i + 2].is_sym('.') {
                t.get(i + 3)
            } else if t[i + 2].is_name() && t.get(i + 3).is_some_and(|x| x.is_sym('.')) {
                t.get(i + 4)
            } else {
                None
            };
            if third.is_some_and(|x| x.is_name()) && (i == 0 || !t[i - 1].is_sym('.')) {
                return Some(t[i].text.clone());
            }
        }
    }
    None
}
