//! Stufe 5: Stored Procedures regelbasiert vorübersetzen.
//!
//! Der Rumpf wird in Statements zerlegt. Was eindeutig ist, übersetzen die Regeln:
//! `DECLARE`, `SET @x`, `TRUNCATE`, `INSERT`/`UPDATE`/`DELETE` (mit den Regeln der Views),
//! `EXEC` anderer Procedures, `RETURN` am Schluss. Alles andere wird als `-- TODO`
//! markiert und die Procedure geht ans LLM.

use std::collections::HashMap;

use super::book::active;
use super::names::{ident, target_name};
use super::types::map_type;
use super::view::{
    Catalog, Ctx, ViewRules, alias_eq, parse_type, render, rw, split_args, strip_hints,
};
use crate::config::Config;
use crate::lexer::{TokKind, Token};
use crate::parse::ProcDef;

/// Alle Procedures im Bestand: (Datenbank, Schema, Name) der Quelle, gross → (Datenbank, Name) im Ziel.
#[derive(Debug, Default)]
pub struct ProcCatalog {
    map: HashMap<(String, String, String), (String, String)>,
}

impl ProcCatalog {
    pub fn insert(&mut self, db: &str, schema: &str, name: &str, target: (String, String)) {
        self.map.insert(
            (
                db.to_uppercase(),
                schema.to_uppercase(),
                name.to_uppercase(),
            ),
            target,
        );
    }
    pub fn get(&self, db: &str, schema: &str, name: &str) -> Option<&(String, String)> {
        self.map.get(&(
            db.to_uppercase(),
            schema.to_uppercase(),
            name.to_uppercase(),
        ))
    }
}

/// Procedure im Ziel, nach den Regeln.
#[derive(Debug, Clone, serde::Serialize)]
pub struct TargetProc {
    pub source_database: String,
    pub source_schema: String,
    pub source_name: String,
    pub database: String,
    pub name: String,
    pub loc: crate::model::Loc,
    pub status: super::table::Status,
    /// `REPLACE PROCEDURE … END;` nach den Regeln.
    pub sql: String,
    pub source_sql: String,
    /// Gründe für das LLM; leer heisst: Regeln reichen.
    pub llm_reasons: Vec<String>,
    /// Objekte, die im Bestand fehlen; dann wird die Procedure nicht gesendet.
    pub missing: Vec<String>,
    pub view_refs: Vec<(String, String)>,
    pub table_refs: Vec<(String, String)>,
    /// Aufgerufene Procedures im Ziel (Datenbank, Name).
    pub proc_refs: Vec<(String, String)>,
    /// Aufgerufene Functions im Ziel (Datenbank, Name).
    pub func_refs: Vec<(String, String)>,
    /// Hinweise: weggefallene Aufrufe, Defaults usw.
    pub notes: Vec<String>,
}

/// Ergebnis der Regeln für eine Procedure.
#[derive(Debug, Clone, Default)]
pub struct ProcRules {
    pub sql: String,
    pub llm: Vec<String>,
    pub missing: Vec<String>,
    pub view_refs: Vec<(String, String)>,
    pub table_refs: Vec<(String, String)>,
    pub proc_refs: Vec<(String, String)>,
    pub func_refs: Vec<(String, String)>,
    pub notes: Vec<String>,
}

fn up(t: &Token) -> String {
    t.text.to_uppercase()
}

fn sym(text: &str, line: u32) -> Token {
    Token {
        kind: TokKind::Sym,
        text: text.into(),
        line,
    }
}

fn word(text: &str, line: u32) -> Token {
    Token {
        kind: TokKind::Word,
        text: text.into(),
        line,
    }
}

/// Wörter, mit denen in T-SQL ein neues Statement beginnt.
const STARTS: &[&str] = &[
    "DECLARE",
    "SET",
    "SELECT",
    "INSERT",
    "UPDATE",
    "DELETE",
    "TRUNCATE",
    "EXEC",
    "EXECUTE",
    "RETURN",
    "IF",
    "ELSE",
    "BEGIN",
    "END",
    "WHILE",
    "PRINT",
    "RAISERROR",
    "THROW",
    "ALTER",
    "CREATE",
    "DROP",
    "MERGE",
    "WITH",
    "GOTO",
    "BREAK",
    "CONTINUE",
    "COMMIT",
    "ROLLBACK",
    "OPEN",
    "FETCH",
    "CLOSE",
    "DEALLOCATE",
    "WAITFOR",
];

/// Zerlegt den Rumpf in Statements. T-SQL braucht kein `;`, darum zählt auch ein
/// Schlüsselwort auf Tiefe 0 als Beginn, ausser es gehört zum laufenden Statement
/// (`INSERT … SELECT`, `UPDATE … SET`, `UNION SELECT`, `WITH (TABLOCK)` …).
pub fn split_statements(t: &[Token]) -> Vec<Vec<Token>> {
    let mut out: Vec<Vec<Token>> = Vec::new();
    let mut cur: Vec<Token> = Vec::new();
    let mut depth = 0i32;
    let mut case_depth = 0i32;
    let mut kind = String::new();
    let mut seen_sel = false;
    let mut seen_set = false;
    let flush = |cur: &mut Vec<Token>, out: &mut Vec<Vec<Token>>| {
        if !cur.is_empty() {
            out.push(std::mem::take(cur));
        }
    };
    for (i, x) in t.iter().enumerate() {
        if x.is_sym(';') && depth == 0 && case_depth == 0 {
            flush(&mut cur, &mut out);
            kind.clear();
            continue;
        }
        let u = up(x);
        if depth == 0
            && case_depth == 0
            && x.kind == TokKind::Word
            && STARTS.contains(&u.as_str())
            && !cur.is_empty()
        {
            let prev = cur.last().map(up).unwrap_or_default();
            let next_paren = t.get(i + 1).is_some_and(|n| n.is_sym('('));
            let cont = match u.as_str() {
                "SELECT" => {
                    ["UNION", "ALL", "EXCEPT", "INTERSECT", "FOR", "AS"].contains(&prev.as_str())
                        || (kind == "INSERT" && !seen_sel)
                        || (kind == "WITH" && !seen_sel)
                }
                "SET" => kind == "UPDATE" && !seen_set,
                // neues Statement nur bei einer CTE: `WITH name AS (` oder `WITH name (spalten) AS`
                "WITH" => {
                    let cte = t.get(i + 1).is_some_and(|n| n.is_name())
                        && t.get(i + 2).is_some_and(|n| n.is_kw("AS") || n.is_sym('('));
                    next_paren || !cte
                }
                "INSERT" | "UPDATE" | "DELETE" => prev == "THEN" && kind == "MERGE",
                "EXEC" | "EXECUTE" => kind == "INSERT" && !seen_sel,
                _ => false,
            };
            let cte_body = kind == "WITH" && !seen_sel && u != "SELECT";
            if !cont && !cte_body {
                flush(&mut cur, &mut out);
                kind.clear();
                seen_sel = false;
                seen_set = false;
            }
        }
        if x.is_sym('(') {
            depth += 1;
        } else if x.is_sym(')') {
            depth -= 1;
        } else if x.is_kw("CASE") {
            case_depth += 1;
        } else if x.is_kw("END") && case_depth > 0 {
            case_depth -= 1;
        }
        if cur.is_empty() {
            kind = u.clone();
        }
        if depth == 0 && (x.is_kw("SELECT") || x.is_kw("VALUES")) && !cur.is_empty() {
            seen_sel = true;
        }
        if kind == "WITH" && depth == 0 && x.is_kw("SELECT") {
            seen_sel = true;
        }
        if depth == 0 && x.is_kw("SET") {
            seen_set = true;
        }
        cur.push(x.clone());
    }
    flush(&mut cur, &mut out);
    out
}

/// Ersetzt `OBJECT_NAME(@@PROCID)` durch den Namen der Procedure als Text.
fn replace_procid(t: &[Token], name: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < t.len() {
        if t[i].is_kw("OBJECT_NAME")
            && t.get(i + 1).is_some_and(|x| x.is_sym('('))
            && t.get(i + 2).is_some_and(|x| x.is_kw("@@PROCID"))
            && t.get(i + 3).is_some_and(|x| x.is_sym(')'))
        {
            out.push(Token {
                kind: TokKind::Str,
                text: name.into(),
                line: t[i].line,
            });
            i += 4;
            continue;
        }
        out.push(t[i].clone());
        i += 1;
    }
    out
}

/// Typ eines Parameters oder einer Variable; `None`, wenn es kein einfacher Typ ist.
pub(super) fn var_type(t: &[Token], ctx: &mut Ctx) -> Option<String> {
    let t: Vec<Token> = t.iter().filter(|x| !x.is_kw("AS")).cloned().collect();
    let first = t.first()?;
    if first.is_kw("TABLE") || first.is_kw("CURSOR") {
        return None;
    }
    let dt = parse_type(&t)?;
    let ty = map_type(&dt, ctx.cfg);
    if let Some(m) = ty.manual {
        ctx.r.llm.push(m);
    }
    Some(ty.sql)
}

#[derive(Default)]
struct Out {
    decls: Vec<String>,
    lines: Vec<String>,
    proc_refs: Vec<(String, String)>,
    notes: Vec<String>,
}

pub fn translate_proc(
    p: &ProcDef,
    target_db: &str,
    target_name_: &str,
    cat: &Catalog,
    procs: &ProcCatalog,
    cfg: &Config,
) -> ProcRules {
    let rules = &active().file.procedure;
    let mut ctx = Ctx {
        db: &p.database,
        cat,
        cfg,
        r: ViewRules::default(),
        dec_vars: Default::default(),
        vars: HashMap::new(),
        aliases: HashMap::new(),
        local: super::view::cte_names(&p.body),
    };
    ctx.vars
        .insert("@@ROWCOUNT".into(), "ACTIVITY_COUNT".into());
    // Teradata bricht ohne Handler bei einem Fehler ab; nach Erfolg ist SQLCODE 0.
    // ACTIVITY_COUNT bleibt nach `SET v = SQLCODE` erhalten (auf Teradata geprüft).
    ctx.vars.insert("@@ERROR".into(), "SQLCODE".into());
    let mut out = Out {
        decls: Vec::new(),
        lines: Vec::new(),
        proc_refs: Vec::new(),
        notes: Vec::new(),
    };

    // Parameter
    let mut params = Vec::new();
    if !p.params.is_empty() {
        for a in split_args(&p.params) {
            let Some(n) = a.first().filter(|x| x.text.starts_with('@')) else {
                ctx.r.llm.push("Parameterliste".into());
                continue;
            };
            let var = ident(&format!("{}{}", rules.param_prefix, &n.text[1..]));
            ctx.vars.insert(n.text.to_uppercase(), var.clone());
            if a[1..]
                .iter()
                .find(|x| !x.is_kw("AS"))
                .is_some_and(|x| super::view::is_dec_type(&x.text))
            {
                ctx.dec_vars.insert(n.text.to_uppercase());
            }
            let end = a
                .iter()
                .position(|x| {
                    x.is_sym('=') || x.is_kw("OUTPUT") || x.is_kw("OUT") || x.is_kw("READONLY")
                })
                .unwrap_or(a.len());
            let output = a.iter().any(|x| x.is_kw("OUTPUT") || x.is_kw("OUT"));
            if a.iter().any(|x| x.is_sym('=')) {
                out.notes.push(format!(
                    "Parameter {}: Default-Wert entfällt, Teradata kennt keine; Aufrufer übergeben alle Werte",
                    n.text
                ));
            }
            match var_type(&a[1..end], &mut ctx) {
                Some(ty) => params.push(format!(
                    "{} {var} {ty}",
                    if output { "INOUT" } else { "IN" }
                )),
                None => ctx
                    .r
                    .llm
                    .push(format!("Parameter {} mit Tabellentyp", n.text)),
            }
        }
    }

    let body = replace_procid(&p.body, target_name_);
    let mut stmts = split_statements(&body);
    // BEGIN … END um den ganzen Rumpf weglassen
    if stmts
        .first()
        .is_some_and(|s| s.len() == 1 && s[0].is_kw("BEGIN"))
        && stmts
            .last()
            .is_some_and(|s| s.len() == 1 && s[0].is_kw("END"))
        && stmts.len() >= 2
    {
        stmts.remove(0);
        stmts.pop();
    }
    // Variablen zuerst sammeln: sie gelten im ganzen Rumpf
    for s in &stmts {
        if s[0].is_kw("DECLARE") {
            for d in split_args(&s[1..]) {
                if let Some(n) = d.first().filter(|x| x.text.starts_with('@')) {
                    let var = ident(&format!("{}{}", rules.var_prefix, &n.text[1..]));
                    ctx.vars.insert(n.text.to_uppercase(), var);
                    if d[1..]
                        .iter()
                        .find(|x| !x.is_kw("AS"))
                        .is_some_and(|x| super::view::is_dec_type(&x.text))
                    {
                        ctx.dec_vars.insert(n.text.to_uppercase());
                    }
                }
            }
        }
    }
    // Namen der Cursor: `FETCH NEXT FROM c` liest keine Tabelle. Eine gleichnamige Tabelle geht vor.
    for s in &stmts {
        if s[0].is_kw("DECLARE")
            && let Some(n) = s.get(1).filter(|x| x.is_name())
            && s.iter().skip(2).take(3).any(|x| x.is_kw("CURSOR"))
            && cat.get(&p.database, "dbo", &n.text).is_none()
        {
            ctx.local.insert(n.text.to_uppercase());
        }
    }
    let last = stmts.len().saturating_sub(1);
    let mut flow = Flow::default();
    // Ablaufsteuerung (IF/ELSE/WHILE/BEGIN … END) als Baum; geht das nicht, Statement für Statement
    let nodes = parse_nodes(&stmts, 0, stmts.len()).ok();
    match nodes {
        Some(nodes) => {
            for n in &nodes {
                let mut tmp = Out::default();
                match node(n, &stmts, last, &mut ctx, procs, &mut tmp, &mut flow) {
                    Ok(lines) => {
                        out.merge(tmp);
                        out.lines.extend(lines);
                    }
                    Err(_) => {
                        let (a, b) = n.range();
                        for (k, st) in stmts.iter().enumerate().take(b + 1).skip(a) {
                            flat(st, k == last, &mut ctx, procs, &mut out);
                        }
                    }
                }
            }
        }
        None => {
            for (k, s) in stmts.iter().enumerate() {
                flat(s, k == last, &mut ctx, procs, &mut out);
            }
        }
    }

    let main = if flow.leave_main { "main: " } else { "" };
    let mut sql = format!(
        "REPLACE PROCEDURE {}.{} ({})\n{main}BEGIN\n",
        ident(target_db),
        ident(target_name_),
        params.join(", ")
    );
    for d in &out.decls {
        sql.push_str(&format!("  {d}\n"));
    }
    for l in &out.lines {
        for (i, x) in l.lines().enumerate() {
            sql.push_str(if i == 0 { "  " } else { "    " });
            sql.push_str(x.trim_end());
            sql.push('\n');
        }
    }
    sql.push_str(if flow.leave_main { "END main;" } else { "END;" });
    // Reste aufräumen; mit TODO noch nicht, das LLM braucht die Variablen evtl.
    if ctx.r.llm.is_empty() {
        let (t, n) = super::prune::prune_proc(&sql);
        sql = t;
        out.notes.extend(n);
        // kein LEAVE main mehr übrig: Label und RETURN-Hinweise weg
        if flow.leave_main && !sql.contains("LEAVE main;") {
            sql = sql.replacen("\nmain: BEGIN\n", "\nBEGIN\n", 1).replacen(
                "\nEND main;",
                "\nEND;",
                1,
            );
            out.notes.retain(|n| !n.starts_with("RETURN "));
        }
    }

    let mut r = ProcRules {
        sql,
        llm: ctx.r.llm,
        missing: ctx.r.missing,
        view_refs: ctx.r.view_refs,
        table_refs: ctx.r.table_refs,
        proc_refs: out.proc_refs,
        func_refs: ctx.r.func_refs,
        notes: out.notes,
    };
    for v in [&mut r.llm, &mut r.missing, &mut r.notes] {
        v.sort();
        v.dedup();
    }
    for v in [
        &mut r.view_refs,
        &mut r.table_refs,
        &mut r.proc_refs,
        &mut r.func_refs,
    ] {
        v.sort();
        v.dedup();
    }
    r
}

/// Ein Statement übersetzen. `Err(grund)`: geht ans LLM.
fn statement(
    s: &[Token],
    is_last: bool,
    ctx: &mut Ctx,
    procs: &ProcCatalog,
    out: &mut Out,
) -> Result<(), String> {
    let rules = &active().file.procedure;
    let head = up(&s[0]);
    let line = s[0].line;
    match head.as_str() {
        "DECLARE" => {
            let mut sets = Vec::new();
            for d in split_args(&s[1..]) {
                let Some(n) = d.first().filter(|x| x.text.starts_with('@')) else {
                    return Err("DECLARE ohne Variable".into());
                };
                let var = ctx.vars[&n.text.to_uppercase()].clone();
                let eq = d.iter().position(|x| x.is_sym('='));
                let ty_end = eq.unwrap_or(d.len());
                let Some(ty) = var_type(&d[1..ty_end], ctx) else {
                    return Err(format!("DECLARE {} (Tabelle oder Cursor)", n.text));
                };
                out.decls.push(format!("DECLARE {var} {ty};"));
                if let Some(e) = eq {
                    let expr = render(&rw(&d[e + 1..], ctx));
                    sets.push(format!("SET {var} = {expr};"));
                }
            }
            out.lines.extend(sets);
            Ok(())
        }
        "SET" => {
            let Some(n) = s.get(1) else {
                return Err("SET".into());
            };
            if n.text.starts_with('@') {
                let var = ctx
                    .vars
                    .get(&n.text.to_uppercase())
                    .cloned()
                    .ok_or_else(|| format!("Variable {} nicht deklariert", n.text))?;
                if !s.get(2).is_some_and(|x| x.is_sym('='))
                    || s.get(3).is_some_and(|x| x.is_sym('='))
                {
                    return Err(format!("SET {} mit Operator", n.text));
                }
                let expr = render(&rw(&s[3..], ctx));
                out.lines.push(format!("SET {var} = {expr};"));
                return Ok(());
            }
            if rules.drop_set_options.iter().any(|o| n.is_kw(o)) {
                return Ok(());
            }
            Err(format!("SET {}", n.text))
        }
        "SELECT" => {
            // SELECT @a = ausdruck, @b = … ohne FROM: Zuweisungen
            let items = split_args(&s[1..]);
            let all_assign = items.iter().all(|it| {
                it.first().is_some_and(|x| x.text.starts_with('@'))
                    && it.get(1).is_some_and(|x| x.is_sym('='))
            });
            let has_from = s.iter().any(|x| x.is_kw("FROM"));
            if all_assign && !has_from {
                for it in items {
                    let var = ctx
                        .vars
                        .get(&it[0].text.to_uppercase())
                        .cloned()
                        .ok_or_else(|| format!("Variable {} nicht deklariert", it[0].text))?;
                    let expr = render(&rw(&it[2..], ctx));
                    out.lines.push(format!("SET {var} = {expr};"));
                }
                return Ok(());
            }
            if let Some(q) = select_into_vars(s, ctx)? {
                out.lines.push(q);
                return Ok(());
            }
            if all_assign {
                return Err("SELECT @variable = … FROM".into());
            }
            Err("SELECT mit Ergebnismenge".into())
        }
        "TRUNCATE" => {
            if !s.get(1).is_some_and(|x| x.is_kw("TABLE")) {
                return Err("TRUNCATE".into());
            }
            let mut t = vec![word("DELETE", line), word("FROM", line)];
            t.extend(s[2..].iter().cloned());
            t.push(word("ALL", line));
            if s[2..].iter().any(|x| x.text.starts_with('#')) {
                return Err("temporäre Tabelle".into());
            }
            out.lines.push(format!("{};", render(&rw(&t, ctx))));
            Ok(())
        }
        "UPDATE" if has_from(s) => {
            let t = update_from(&strip_hints(s), out)?;
            dml_check(&t[..1])?;
            if t.iter().any(|x| x.text.starts_with('#')) {
                return Err("temporäre Tabelle".into());
            }
            if t.iter().any(|x| x.is_kw("OUTPUT")) {
                return Err("OUTPUT-Klausel".into());
            }
            out.lines.push(format!("{};", render(&rw(&t, ctx))));
            Ok(())
        }
        "INSERT" | "UPDATE" | "DELETE" => {
            dml_check(s)?;
            let t = alias_eq(strip_hints(s));
            out.lines.push(format!("{};", render(&rw(&t, ctx))));
            Ok(())
        }
        "EXEC" | "EXECUTE" => exec(s, ctx, procs, out),
        "RETURN" => {
            if is_last {
                Ok(())
            } else {
                Err("RETURN mitten in der Procedure".into())
            }
        }
        "PRINT" if rules.drop_print => {
            out.notes.push("PRINT entfällt".into());
            Ok(())
        }
        "BEGIN" => match s.get(1).map(up).as_deref() {
            Some("TRAN") | Some("TRANSACTION") => Err("Transaktion (BEGIN TRAN)".into()),
            Some("TRY") => Err("TRY … CATCH".into()),
            _ => Err("BEGIN … END-Block".into()),
        },
        "IF" | "ELSE" | "WHILE" => Err(format!("{head} (Ablaufsteuerung)")),
        "ALTER" => alter_fk(s, ctx, out),
        _ => Err(format!("Statement {head}")),
    }
}

/// `SELECT @a = COUNT(*), @b = MAX(x) FROM …` als `SELECT COUNT(*), MAX(x) INTO v_a, v_b FROM …;`.
/// Nur, wenn jeder Ausdruck ein Aggregat ist und kein GROUP BY dasteht: dann gibt es genau
/// eine Zeile, wie in MS SQL. Sonst `None` (MS SQL nimmt bei mehreren Zeilen still die letzte,
/// Teradata bricht ab).
fn select_into_vars(s: &[Token], ctx: &mut Ctx) -> Result<Option<String>, String> {
    let mut d = 0;
    let mut from = None;
    for (i, x) in s.iter().enumerate() {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        } else if d == 0 && x.is_kw("FROM") && from.is_none() {
            from = Some(i);
        } else if d == 0 && x.is_kw("GROUP") {
            return Ok(None);
        }
    }
    let Some(from) = from else { return Ok(None) };
    let items = split_args(&s[1..from]);
    const AGG: [&str; 5] = ["COUNT", "SUM", "MIN", "MAX", "AVG"];
    let mut vars = Vec::new();
    let mut exprs = Vec::new();
    for it in &items {
        let ok = it.first().is_some_and(|x| x.text.starts_with('@'))
            && it.get(1).is_some_and(|x| x.is_sym('='))
            && it.get(2).is_some_and(|x| AGG.iter().any(|a| x.is_kw(a)))
            && it.get(3).is_some_and(|x| x.is_sym('('))
            && super::view::matching(it, 3) == it.len() - 1;
        if !ok {
            return Ok(None);
        }
        let var = ctx
            .vars
            .get(&it[0].text.to_uppercase())
            .cloned()
            .ok_or_else(|| format!("Variable {} nicht deklariert", it[0].text))?;
        vars.push(var);
        exprs.push(render(&rw(&it[2..], ctx)));
    }
    let rest = render(&rw(&s[from..], ctx));
    Ok(Some(format!(
        "SELECT {} INTO {} {rest};",
        exprs.join(", "),
        vars.join(", ")
    )))
}

/// `FROM` auf oberster Ebene (nicht in Unterabfragen).
fn has_from(s: &[Token]) -> bool {
    let mut d = 0;
    for x in s {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        } else if d == 0 && x.is_kw("FROM") {
            return true;
        }
    }
    false
}

/// `UPDATE ziel SET … FROM t AS a [JOIN u AS b ON …] [WHERE …]` in die Teradata-Form
/// `UPDATE a FROM t AS a, u AS b SET … WHERE (…) AND (…)`. Teradata erlaubt im FROM
/// eines UPDATE keine JOINs (Fehler 3706) und keinen Alias vor der Spalte im SET (3810).
fn update_from(s: &[Token], out: &mut Out) -> Result<Vec<Token>, String> {
    let line = s.first().map(|t| t.line).unwrap_or(0);
    // Positionen auf Tiefe 0
    let (mut set, mut from, mut wher, mut opt) = (None, None, None, None);
    let mut d = 0;
    for (i, x) in s.iter().enumerate() {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        } else if d == 0 {
            if x.is_kw("SET") && set.is_none() {
                set = Some(i);
            } else if x.is_kw("FROM") && set.is_some() && from.is_none() {
                from = Some(i);
            } else if x.is_kw("WHERE") && from.is_some() && wher.is_none() {
                wher = Some(i);
            } else if x.is_kw("OPTION") {
                opt = Some(i);
            }
        }
    }
    let (Some(set), Some(from)) = (set, from) else {
        return Err("UPDATE mit FROM/JOIN".into());
    };
    if s.get(1).is_some_and(|x| x.is_kw("TOP")) {
        return Err("UPDATE TOP".into());
    }
    let end = opt.unwrap_or(s.len());
    let target = &s[1..set];
    let assigns = &s[set + 1..from];
    let from_list = &s[from + 1..wher.unwrap_or(end)];
    let where_part = wher.map(|w| &s[w + 1..end]);

    // FROM-Liste in Einträge: (Tokens des Eintrags, Alias, ON-Bedingung)
    let mut items: Vec<(Vec<Token>, Option<String>)> = Vec::new();
    let mut conds: Vec<Vec<Token>> = Vec::new();
    let mut cur: Vec<Token> = Vec::new();
    let mut on: Option<Vec<Token>> = None;
    let flush = |cur: &mut Vec<Token>,
                 on: &mut Option<Vec<Token>>,
                 items: &mut Vec<(Vec<Token>, Option<String>)>,
                 conds: &mut Vec<Vec<Token>>| {
        if let Some(c) = on.take() {
            conds.push(c);
        }
        if cur.is_empty() {
            return;
        }
        // Alias: letztes Wort (nach AS oder direkt nach dem Namen)
        let n = cur.len();
        let alias = if n >= 2 && cur[n - 1].is_name() && !cur[n - 2].is_sym('.') {
            Some(cur[n - 1].text.clone())
        } else {
            None
        };
        items.push((std::mem::take(cur), alias));
    };
    // LEFT JOIN: Aliase der rechten Seite; nur zulässig, wenn WHERE sie zu INNER macht
    let mut left_aliases: Vec<Option<String>> = Vec::new();
    let mut next_left = false;
    let mut cur_left = false;
    let mut d = 0;
    let mut i = 0;
    while i < from_list.len() {
        let x = &from_list[i];
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        }
        if d == 0 {
            if ["RIGHT", "FULL", "CROSS"].iter().any(|k| x.is_kw(k)) || x.is_kw("APPLY") {
                return Err("UPDATE mit FROM/JOIN".into());
            }
            if x.is_kw("LEFT") || (x.is_kw("OUTER") && next_left) {
                next_left = true;
                i += 1;
                continue;
            }
            if x.is_kw("OUTER") {
                return Err("UPDATE mit FROM/JOIN".into());
            }
            if x.is_sym(',') || x.is_kw("JOIN") {
                flush(&mut cur, &mut on, &mut items, &mut conds);
                if cur_left {
                    left_aliases.push(items.last().and_then(|it| it.1.clone()));
                }
                cur_left = x.is_kw("JOIN") && next_left;
                next_left = false;
                i += 1;
                continue;
            }
            if x.is_kw("INNER") {
                i += 1;
                continue;
            }
            if x.is_kw("ON") && on.is_none() {
                // Eintrag ist fertig, Bedingung bis zum nächsten JOIN/Komma
                let item_done = std::mem::take(&mut cur);
                cur = item_done;
                let mut c = Vec::new();
                let mut k = i + 1;
                let mut dd = 0;
                while let Some(y) = from_list.get(k) {
                    if y.is_sym('(') {
                        dd += 1;
                    } else if y.is_sym(')') {
                        dd -= 1;
                    } else if dd == 0
                        && (y.is_sym(',') || y.is_kw("JOIN") || y.is_kw("INNER") || y.is_kw("LEFT"))
                    {
                        break;
                    }
                    c.push(y.clone());
                    k += 1;
                }
                on = Some(c);
                i = k;
                continue;
            }
        }
        cur.push(x.clone());
        i += 1;
    }
    flush(&mut cur, &mut on, &mut items, &mut conds);
    if cur_left {
        left_aliases.push(items.last().and_then(|it| it.1.clone()));
    }
    if items.is_empty() {
        return Err("UPDATE mit FROM/JOIN".into());
    }
    // LEFT JOIN wirkt wie INNER JOIN, wenn das WHERE (ohne OR) `alias.spalte IS NOT NULL`
    // verlangt: dann fallen die Zeilen ohne Partner ohnehin weg
    for a in &left_aliases {
        let w = where_part.unwrap_or(&[]);
        let null_rejecting = a.as_ref().is_some_and(|a| {
            !w.iter().any(|x| x.is_kw("OR"))
                && w.windows(6).any(|q| {
                    q[0].text.eq_ignore_ascii_case(a)
                        && q[1].is_sym('.')
                        && q[2].is_name()
                        && q[3].is_kw("IS")
                        && q[4].is_kw("NOT")
                        && q[5].is_kw("NULL")
                })
        });
        if !null_rejecting {
            return Err("UPDATE mit FROM/LEFT JOIN".into());
        }
    }
    // Ziel: Alias aus der FROM-Liste, oder derselbe Tabellenname
    let tname: Vec<String> = target
        .iter()
        .filter(|x| x.is_name())
        .map(|x| x.text.to_uppercase())
        .collect();
    let Some(last) = tname.last() else {
        return Err("UPDATE mit FROM/JOIN".into());
    };
    let mut alias = None;
    // Ziel ohne Alias im FROM: dort weglassen, Name bleibt nach UPDATE (Teradata lehnt den
    // Tabellennamen als Alias ab, Fehler 3994)
    let mut plain_target = false;
    if tname.len() == 1 {
        alias = items
            .iter()
            .filter_map(|(_, a)| a.clone())
            .find(|a| a.eq_ignore_ascii_case(last));
    }
    if alias.is_none() {
        for (toks, a) in items.iter_mut() {
            let names: Vec<String> = toks
                .iter()
                .filter(|x| x.is_name() && !x.is_kw("AS"))
                .map(|x| x.text.to_uppercase())
                .collect();
            let table_last = if a.is_some() {
                names.iter().rev().nth(1)
            } else {
                names.last()
            };
            if table_last == Some(last) {
                if a.is_none() {
                    toks.clear();
                    plain_target = true;
                } else {
                    alias = a.clone();
                }
                break;
            }
        }
    }
    items.retain(|(toks, _)| !toks.is_empty());
    let head: Vec<Token> = match (alias, plain_target) {
        (Some(a), _) => vec![Token {
            kind: TokKind::Ident,
            text: a,
            line,
        }],
        (None, true) => target.to_vec(),
        (None, false) => return Err("UPDATE … FROM: Ziel nicht in der FROM-Liste".into()),
    };
    if items.len() > 1 {
        out.notes.push(
            "UPDATE … FROM mit mehreren Tabellen: trifft mehr als eine Quellzeile dieselbe Zielzeile, bricht Teradata ab (Fehler 7547); MS SQL nimmt still eine"
                .into(),
        );
    }
    // SET: Alias vor der Spalte weg
    let mut set_toks: Vec<Token> = Vec::new();
    for (n, a) in split_args(assigns).into_iter().enumerate() {
        if n > 0 {
            set_toks.push(sym(",", line));
        }
        let eq = a.iter().position(|x| x.is_sym('=')).unwrap_or(0);
        let col = a[..eq].iter().rev().find(|x| x.is_name());
        match col {
            Some(c) if eq > 0 => {
                set_toks.push(c.clone());
                set_toks.extend(a[eq..].iter().cloned());
            }
            _ => set_toks.extend(a.iter().cloned()),
        }
    }
    let mut t = vec![word("UPDATE", line)];
    t.extend(head);
    if !items.is_empty() {
        t.push(word("FROM", line));
    }
    for (n, (toks, _)) in items.into_iter().enumerate() {
        if n > 0 {
            t.push(sym(",", line));
        }
        t.extend(toks);
    }
    t.push(word("SET", line));
    t.extend(set_toks);
    let mut parts: Vec<Vec<Token>> = Vec::new();
    if let Some(w) = where_part {
        parts.push(w.to_vec());
    }
    parts.extend(conds);
    for (n, p) in parts.into_iter().enumerate() {
        t.push(word(if n == 0 { "WHERE" } else { "AND" }, line));
        t.push(sym("(", line));
        t.extend(p);
        t.push(sym(")", line));
    }
    Ok(t)
}

/// `INSERT`, `UPDATE`, `DELETE`: Formen, die die Regeln nicht abdecken.
fn dml_check(s: &[Token]) -> Result<(), String> {
    if s.iter().any(|x| x.text.starts_with('#')) {
        return Err("temporäre Tabelle".into());
    }
    if s.iter().any(|x| x.is_kw("OUTPUT")) {
        return Err("OUTPUT-Klausel".into());
    }
    let head = up(&s[0]);
    let mut d = 0;
    let mut froms = 0;
    for (i, x) in s.iter().enumerate() {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        } else if d == 0 {
            if head == "INSERT" && (x.is_kw("EXEC") || x.is_kw("EXECUTE")) {
                return Err("INSERT … EXEC".into());
            }
            if head == "UPDATE" && (x.is_kw("FROM") || x.is_kw("JOIN")) {
                return Err("UPDATE mit FROM/JOIN".into());
            }
            if head == "DELETE" && (x.is_kw("JOIN") || (x.is_kw("FROM") && i > 0)) {
                froms += 1;
            }
        }
    }
    // DELETE FROM t WHERE … hat ein FROM; DELETE a FROM t a … zwei bzw. eines nach dem Ziel
    let from_first = s.get(1).is_some_and(|x| x.is_kw("FROM"));
    if head == "DELETE" && (froms > 1 || (froms == 1 && !from_first)) {
        return Err("DELETE mit FROM/JOIN".into());
    }
    Ok(())
}

/// `EXEC name args`: Regel aus dem Regelwerk, sonst `CALL` auf eine Procedure im Bestand.
fn exec(s: &[Token], ctx: &mut Ctx, procs: &ProcCatalog, out: &mut Out) -> Result<(), String> {
    let mut j = 1;
    // `EXEC @rc = name`: Rückgabewert einer Procedure, gibt es in Teradata nicht
    let rueckgabe = s.get(1).is_some_and(|x| x.text.starts_with('@'))
        && s.get(2).is_some_and(|x| x.is_sym('='))
        && s.get(3).is_some_and(|x| !x.text.starts_with('@'));
    if rueckgabe {
        j = 3;
    } else if s.get(1).is_some_and(|x| x.is_sym('('))
        || s.get(1).is_some_and(|x| x.text.starts_with('@'))
    {
        return Err("dynamisches SQL (EXEC)".into());
    }
    let mut parts: Vec<String> = Vec::new();
    while let Some(x) = s.get(j) {
        if x.is_name() {
            parts.push(x.text.clone());
            j += 1;
            if s.get(j).is_some_and(|d| d.is_sym('.')) {
                j += 1;
                if s.get(j).is_some_and(|d| d.is_sym('.')) {
                    parts.push(String::new());
                    j += 1;
                }
                continue;
            }
        }
        break;
    }
    let Some(name) = parts.last().cloned() else {
        return Err("EXEC ohne Name".into());
    };
    if name.eq_ignore_ascii_case("sp_executesql") {
        return Err("dynamisches SQL (sp_executesql)".into());
    }
    if let Some(r) = active().call_rule(&name)
        && r.action == "drop"
        && !rueckgabe
    {
        out.notes.push(match &r.note {
            Some(n) => format!("Aufruf {name} entfällt: {n}"),
            None => format!("Aufruf {name} entfällt"),
        });
        return Ok(());
    }
    let n = parts.len();
    let db = if n >= 3 && !parts[n - 3].is_empty() {
        parts[n - 3].clone()
    } else {
        ctx.db.to_owned()
    };
    let schema = if n >= 2 && !parts[n - 2].is_empty() {
        parts[n - 2].clone()
    } else {
        "dbo".into()
    };
    let Some((tdb, tname)) = procs.get(&db, &schema, &name).cloned() else {
        ctx.r
            .missing
            .push(format!("{db}.{schema}.{name} (Procedure)"));
        return if rueckgabe {
            Err(format!("EXEC @variable = {name} (Rückgabewert)"))
        } else {
            Ok(())
        };
    };
    if rueckgabe {
        out.proc_refs.push((tdb, tname));
        return Err(format!("EXEC @variable = {name} (Rückgabewert)"));
    }
    let rest = &s[j..];
    let mut args = Vec::new();
    if !rest.is_empty() {
        for a in split_args(rest) {
            if a.first().is_some_and(|x| x.text.starts_with('@'))
                && a.get(1).is_some_and(|x| x.is_sym('='))
            {
                return Err(format!("benannte Argumente beim Aufruf von {name}"));
            }
            let a: Vec<Token> = a
                .iter()
                .filter(|x| !x.is_kw("OUTPUT") && !x.is_kw("OUT"))
                .cloned()
                .collect();
            args.push(render(&rw(&a, ctx)));
        }
    }
    out.proc_refs.push((tdb.clone(), tname.clone()));
    out.lines.push(format!(
        "CALL {}.{}({});",
        ident(&tdb),
        ident(&tname),
        args.join(", ")
    ));
    Ok(())
}

/// Zielname einer Procedure.
pub fn proc_target_name(name: &str) -> String {
    target_name(name).0
}

impl Out {
    /// Ergebnis eines Teilbaums übernehmen (ohne `lines`).
    fn merge(&mut self, o: Out) {
        self.decls.extend(o.decls);
        self.proc_refs.extend(o.proc_refs);
        self.notes.extend(o.notes);
    }
}

/// Ein Statement wie bisher: übersetzen oder als `-- TODO` fürs LLM markieren.
fn flat(s: &[Token], is_last: bool, ctx: &mut Ctx, procs: &ProcCatalog, out: &mut Out) {
    if let Err(reason) = statement(s, is_last, ctx, procs, out) {
        ctx.r.llm.push(reason.clone());
        // Aufrufe nicht über die Namensregeln: Procedures stehen nicht im Tabellen-Katalog
        let text = if s[0].is_kw("EXEC") || s[0].is_kw("EXECUTE") {
            crate::parse::render_tokens(s)
        } else {
            render(&rw(s, ctx))
        };
        out.lines.push(format!("-- TODO ({reason}):"));
        for l in text.lines() {
            out.lines.push(format!("-- {l}"));
        }
    }
}

/// Ablaufsteuerung als Baum über den Statements (Indizes in die Liste).
#[derive(Debug)]
enum Node {
    Stmt(usize),
    If {
        cond: usize,
        then: Box<Node>,
        els: Option<Box<Node>>,
        end: usize,
    },
    While {
        cond: usize,
        body: Box<Node>,
    },
    Block {
        start: usize,
        items: Vec<Node>,
        end: usize,
    },
}

impl Node {
    /// Erstes und letztes Statement.
    fn range(&self) -> (usize, usize) {
        match self {
            Node::Stmt(i) => (*i, *i),
            Node::If { cond, end, .. } => (*cond, *end),
            Node::While { cond, body } => (*cond, body.range().1),
            Node::Block { start, end, .. } => (*start, *end),
        }
    }
}

fn single(s: &[Token], kw: &str) -> bool {
    s.len() == 1 && s[0].is_kw(kw)
}

fn parse_nodes(st: &[Vec<Token>], from: usize, to: usize) -> Result<Vec<Node>, ()> {
    let mut out = Vec::new();
    let mut i = from;
    while i < to {
        let (n, next) = parse_node(st, i, to)?;
        out.push(n);
        i = next;
    }
    Ok(out)
}

/// Ein Knoten ab `i`; gibt den Index danach zurück.
fn parse_node(st: &[Vec<Token>], i: usize, to: usize) -> Result<(Node, usize), ()> {
    let s = st.get(i).filter(|_| i < to).ok_or(())?;
    if (s[0].is_kw("IF") || s[0].is_kw("WHILE")) && s.len() > 1 {
        let (body, mut j) = parse_node(st, i + 1, to)?;
        if s[0].is_kw("WHILE") {
            return Ok((
                Node::While {
                    cond: i,
                    body: Box::new(body),
                },
                j,
            ));
        }
        let mut els = None;
        if j < to && single(&st[j], "ELSE") {
            let (e, k) = parse_node(st, j + 1, to)?;
            els = Some(Box::new(e));
            j = k;
        }
        return Ok((
            Node::If {
                cond: i,
                then: Box::new(body),
                els,
                end: j - 1,
            },
            j,
        ));
    }
    if single(s, "BEGIN") {
        // passendes END suchen
        let mut d = 0;
        let mut k = i;
        while k < to {
            if single(&st[k], "BEGIN") {
                d += 1;
            } else if single(&st[k], "END") {
                d -= 1;
                if d == 0 {
                    break;
                }
            }
            k += 1;
        }
        if k >= to {
            return Err(());
        }
        let items = parse_nodes(st, i + 1, k)?;
        return Ok((
            Node::Block {
                start: i,
                items,
                end: k,
            },
            k + 1,
        ));
    }
    if single(s, "ELSE") || single(s, "END") {
        return Err(());
    }
    Ok((Node::Stmt(i), i + 1))
}

#[derive(Default)]
struct Flow {
    /// `RETURN` mitten im Rumpf: Hauptblock braucht das Label `main`.
    leave_main: bool,
    /// Offene Schleifen: Label und ob es gebraucht wird.
    loops: Vec<(String, bool)>,
    next_loop: usize,
}

fn indent(lines: Vec<String>) -> Vec<String> {
    lines
        .into_iter()
        .map(|l| {
            l.lines()
                .map(|x| format!("  {x}"))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect()
}

/// Übersetzt einen Knoten in Zeilen. `Err`: das Konstrukt geht ans LLM.
fn node(
    n: &Node,
    st: &[Vec<Token>],
    last: usize,
    ctx: &mut Ctx,
    procs: &ProcCatalog,
    out: &mut Out,
    flow: &mut Flow,
) -> Result<Vec<String>, String> {
    match n {
        Node::Stmt(k) => {
            let s = &st[*k];
            let head = up(&s[0]);
            match head.as_str() {
                "RETURN" if *k != last => {
                    flow.leave_main = true;
                    if s.len() > 1 {
                        let v = render(&rw(&s[1..], ctx));
                        out.notes.push(format!(
                            "RETURN {v} wird LEAVE main; Teradata-Procedures haben keinen Rückgabewert"
                        ));
                    }
                    Ok(vec!["LEAVE main;".into()])
                }
                "BREAK" | "CONTINUE" => {
                    let Some(l) = flow.loops.last_mut() else {
                        return Err(format!("{head} ausserhalb einer Schleife"));
                    };
                    l.1 = true;
                    let kw = if head == "BREAK" { "LEAVE" } else { "ITERATE" };
                    Ok(vec![format!("{kw} {};", l.0)])
                }
                _ => {
                    let before = out.lines.len();
                    statement(s, *k == last, ctx, procs, out)?;
                    Ok(out.lines.drain(before..).collect())
                }
            }
        }
        Node::Block { items, .. } => {
            let mut lines = Vec::new();
            for i in items {
                lines.extend(node(i, st, last, ctx, procs, out, flow)?);
            }
            Ok(lines)
        }
        Node::If { .. } => {
            // Kette IF … ELSE IF … ELSE einsammeln
            let mut arms: Vec<(String, Vec<String>)> = Vec::new();
            let mut cur = n;
            let mut els: Option<Vec<String>> = None;
            loop {
                let Node::If {
                    cond, then, els: e, ..
                } = cur
                else {
                    unreachable!()
                };
                let c = render(&rw(&st[*cond][1..], ctx));
                let body = node(then, st, last, ctx, procs, out, flow)?;
                arms.push((c, body));
                match e {
                    Some(b) if matches!(**b, Node::If { .. }) => cur = b,
                    Some(b) => {
                        els = Some(node(b, st, last, ctx, procs, out, flow)?);
                        break;
                    }
                    None => break,
                }
            }
            let els = els.filter(|e| !e.is_empty());
            // leere Zweige: Teradata verlangt mindestens ein Statement
            if arms.iter().all(|a| a.1.is_empty()) && els.is_none() {
                out.notes.push("IF ohne Inhalt entfällt".into());
                return Ok(vec![]);
            }
            if arms.iter().any(|a| a.1.is_empty()) {
                return Err("IF mit leerem Zweig".into());
            }
            let mut lines = Vec::new();
            for (i, (c, body)) in arms.into_iter().enumerate() {
                lines.push(format!("{} {c} THEN", if i == 0 { "IF" } else { "ELSEIF" }));
                lines.extend(indent(body));
            }
            if let Some(e) = els {
                lines.push("ELSE".into());
                lines.extend(indent(e));
            }
            lines.push("END IF;".into());
            Ok(lines)
        }
        Node::While { cond, body } => {
            flow.next_loop += 1;
            let label = format!("loop{}", flow.next_loop);
            flow.loops.push((label.clone(), false));
            let c = render(&rw(&st[*cond][1..], ctx));
            let b = node(body, st, last, ctx, procs, out, flow);
            let (label, used) = flow.loops.pop().unwrap();
            let b = b?;
            if b.is_empty() {
                return Err("WHILE ohne Inhalt".into());
            }
            let (pre, post) = if used {
                (format!("{label}: "), format!(" {label}"))
            } else {
                (String::new(), String::new())
            };
            let mut lines = vec![format!("{pre}WHILE {c} DO")];
            lines.extend(indent(b));
            lines.push(format!("END WHILE{post};"));
            Ok(lines)
        }
    }
}

/// `ALTER TABLE t [WITH NOCHECK|WITH CHECK] ADD [CONSTRAINT c] FOREIGN KEY (…) REFERENCES p (…)
/// [, …]`: je Constraint ein `ALTER TABLE` mit Soft-RI (`REFERENCES WITH NO CHECK OPTION`),
/// wie die Foreign Keys aus der Tabellen-DDL. Alles andere geht ans LLM.
fn alter_fk(s: &[Token], ctx: &mut Ctx, out: &mut Out) -> Result<(), String> {
    let no = || Err("Statement ALTER".to_string());
    if !s.get(1).is_some_and(|x| x.is_kw("TABLE")) {
        return no();
    }
    let Some(add) = s.iter().position(|x| x.is_kw("ADD")) else {
        return no();
    };
    let mut end = add;
    if end >= 2
        && s[end - 2].is_kw("WITH")
        && (s[end - 1].is_kw("NOCHECK") || s[end - 1].is_kw("CHECK"))
    {
        end -= 2;
    }
    let table = &s[2..end];
    if table.is_empty()
        || table
            .iter()
            .any(|x| x.kind == TokKind::Word && !x.is_name())
    {
        return no();
    }
    let t = render(&rw(table, ctx));
    let mut lines = Vec::new();
    for item in split_args(&s[add + 1..]) {
        let mut i = 0;
        let mut name = None;
        if item.first().is_some_and(|x| x.is_kw("CONSTRAINT")) {
            let Some(n) = item.get(1).filter(|x| x.is_name()) else {
                return no();
            };
            name = Some(ident(&super::extras::object_name(&n.text)));
            i = 2;
        }
        if !(item.get(i).is_some_and(|x| x.is_kw("FOREIGN"))
            && item.get(i + 1).is_some_and(|x| x.is_kw("KEY")))
        {
            return no();
        }
        i += 2;
        let Some(r) = item.iter().position(|x| x.is_kw("REFERENCES")) else {
            return no();
        };
        let cols = &item[i..r];
        let rest = &item[r + 1..];
        let Some(open) = rest.iter().position(|x| x.is_sym('(')) else {
            return no();
        };
        // nur Spaltenliste am Ende; ON DELETE/UPDATE u. Ä. gibt es in Teradata nicht
        if !rest.last().is_some_and(|x| x.is_sym(')')) || open == 0 {
            return no();
        }
        let parent = render(&rw(&rest[..open], ctx));
        let pcols = render(&rw(&rest[open..], ctx));
        let cols = render(&rw(cols, ctx));
        let c = name.map(|n| format!("CONSTRAINT {n} ")).unwrap_or_default();
        lines.push(format!(
            "ALTER TABLE {t} ADD {c}FOREIGN KEY {cols} REFERENCES WITH NO CHECK OPTION {parent} {pcols};"
        ));
    }
    if lines.is_empty() {
        return no();
    }
    out.notes
        .push("Foreign Keys als Soft-RI (WITH NO CHECK OPTION)".into());
    out.lines.extend(lines);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse_files;
    use crate::rules::view::Target;
    use crate::source::SourceFile;

    #[test]
    fn nicht_jeder_name_ist_ein_fehlendes_objekt() {
        let r = run("USE Db1\nGO\nCREATE PROCEDURE dbo.P AS\n\
             DECLARE Liste CURSOR FAST_FORWARD READ_ONLY FOR SELECT A FROM dbo.T;\n\
             OPEN Liste;\nFETCH NEXT FROM Liste INTO @x;\n\
             DELETE FROM dbo.T WHERE dbo.T.A = 1;\n\
             SELECT A FROM #tmp;\n\
             SELECT name FROM sys.tables;\n\
             SELECT t.Ort.Lat FROM dbo.T t;\nGO\n");
        assert!(r.missing.is_empty(), "{:?}", r.missing);
        assert!(
            r.sql.contains("DELETE FROM MG_Db1.T WHERE MG_Db1.T.A = 1;"),
            "{}",
            r.sql
        );
        assert!(
            r.llm.iter().any(|x| x.contains("Systemtabelle sys.tables")),
            "{:?}",
            r.llm
        );
        assert!(
            r.llm.iter().any(|x| x.contains("Methode .Lat")),
            "{:?}",
            r.llm
        );
        // Procedure mit Rückgabewert: fehlt sie, steht sie in der Liste
        let r = run(
            "USE Db1\nGO\nCREATE PROCEDURE dbo.P AS\nDECLARE @rc int;\nEXEC @rc = dbo.Fehlt;\nGO\n",
        );
        assert_eq!(r.missing, vec!["Db1.dbo.Fehlt (Procedure)"]);
        assert!(
            r.llm.iter().any(|x| x.contains("Rückgabewert")),
            "{:?}",
            r.llm
        );
        // wirklich fehlende Objekte bleiben gemeldet
        let r = run("USE Db1\nGO\nCREATE PROCEDURE dbo.P AS\n\
             DELETE FROM Weg;\nDELETE FROM Db9.dbo.Weg;\nDELETE FROM s.Weg\nGO\n");
        assert_eq!(r.missing, vec!["Db1.dbo.Weg", "Db1.s.Weg", "Db9.dbo.Weg"]);
    }

    #[test]
    fn dezimal_division_mit_variablen() {
        let r = run(
            "USE Db1\nGO\nCREATE PROCEDURE dbo.P (@Satz decimal(5,2), @n int)\nAS\n\
             DECLARE @Betrag money, @k int\n\
             SET @Betrag = 10.77\n\
             SET @k = @n / 2\n\
             UPDATE dbo.T SET A = @Betrag / (1 + @Satz / 100), B = @k WHERE A > 0\nGO\n",
        );
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert!(r.sql.contains("v_k = p_n / 2;"), "{}", r.sql);
        assert!(
            r.sql
                .contains("A = v_Betrag * 1.000000 / (1 + p_Satz * 1.000000 / 100)"),
            "{}",
            r.sql
        );
    }

    #[test]
    fn update_from_als_regel() {
        let r = run("USE Db1\nGO\nCREATE PROCEDURE dbo.P AS\n\
             UPDATE [Db1].[dbo].[T] SET [A] = 298 FROM [Db1].[dbo].[T] AS [d] WHERE ([d].[A] = 229)\n\
             UPDATE d SET d.A = v.B, C = 1 FROM dbo.T d INNER JOIN dbo.V v ON v.K = d.K WHERE d.A > 0\n\
             UPDATE dbo.T SET A = 1 FROM dbo.T JOIN dbo.V AS v ON v.K = T.K\nGO\n");
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert!(
            r.sql
                .contains("UPDATE d FROM MG_Db1.T AS d SET A = 298 WHERE ((d.A = 229));"),
            "{}",
            r.sql
        );
        assert!(
            r.sql.contains("UPDATE d FROM MG_Db1.T d, MG_Db1.V v SET A = v.B, C = 1 WHERE (d.A > 0) AND (v.K = d.K);"),
            "{}",
            r.sql
        );
        assert!(
            r.sql
                .contains("UPDATE MG_Db1.T FROM MG_Db1.V AS v SET A = 1 WHERE (v.K = T.K);"),
            "{}",
            r.sql
        );
        assert!(r.notes.iter().any(|n| n.contains("7547")), "{:?}", r.notes);
        // LEFT JOIN mit IS NOT NULL im WHERE: wie INNER JOIN
        let r = run(
            "USE Db1\nGO\nCREATE PROCEDURE dbo.P AS\nUPDATE dbo.T SET A = -2 FROM dbo.T AS b LEFT OUTER JOIN dbo.V AS aa ON b.A = aa.K WHERE (aa.K IS NOT NULL)\nGO\n",
        );
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert!(
            r.sql.contains("UPDATE b FROM MG_Db1.T AS b, MG_Db1.V AS aa SET A = - 2 WHERE ((aa.K IS NOT NULL)) AND (b.A = aa.K);"),
            "{}",
            r.sql
        );
        // LEFT JOIN: LLM
        let r = run(
            "USE Db1\nGO\nCREATE PROCEDURE dbo.P AS\nUPDATE d SET A = 1 FROM dbo.T d LEFT JOIN dbo.V v ON v.K = d.K\nGO\n",
        );
        assert!(r.llm.iter().any(|x| x.contains("UPDATE")), "{:?}", r.llm);
    }

    fn run(sql: &str) -> ProcRules {
        let p = parse_files(&[SourceFile {
            path: "p.sql".into(),
            text: sql.into(),
            encoding: "UTF-8",
        }]);
        assert!(p.messages.is_empty(), "{:?}", p.messages);
        let pr = &p.procs[0];
        let mut cat = Catalog::default();
        for (n, v) in [("T", false), ("V", true)] {
            cat.insert(
                "Db1",
                "dbo",
                n,
                Target {
                    database: "MG_Db1".into(),
                    name: n.into(),
                    is_view: v,
                    ..Default::default()
                },
            );
        }
        let mut procs = ProcCatalog::default();
        procs.insert("Db1", "dbo", "Q", ("MG_Db1".into(), "Q".into()));
        translate_proc(pr, "MG_Db1", &pr.name, &cat, &procs, &Config::default())
    }

    #[test]
    fn einfache_procedure() {
        let r = run(
            "USE Db1\nGO\nCREATE PROCEDURE dbo.P (@Tag date, @n int OUTPUT)\nAS\n\
             DECLARE @Name varchar(20) = OBJECT_NAME(@@PROCID), @Anz int\n\
             SET NOCOUNT ON\n\
             TRUNCATE TABLE [Db1].[dbo].[T];\n\
             INSERT INTO Db1.dbo.T WITH (TABLOCK) SELECT [r].*, [X] = @Tag FROM Db1.dbo.V AS r WHERE r.A = @Name\n\
             SET @Anz = @@ROWCOUNT\n\
             EXEC Db1.dbo.Q @Anz, 'x'\n\
             SELECT @n = @Anz\n\
             RETURN(0)\nGO\n",
        );
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert!(r.missing.is_empty(), "{:?}", r.missing);
        assert_eq!(
            r.sql,
            "REPLACE PROCEDURE MG_Db1.P (IN p_Tag DATE, INOUT p_n INTEGER)\nBEGIN\n\
             \x20 DECLARE v_Name VARCHAR(20) CHARACTER SET UNICODE;\n\
             \x20 DECLARE v_Anz INTEGER;\n\
             \x20 SET v_Name = 'P';\n\
             \x20 DELETE FROM MG_Db1.T ALL;\n\
             \x20 INSERT INTO MG_Db1.T SELECT r.*, p_Tag AS X FROM MG_Db1.V AS r WHERE r.A = v_Name;\n\
             \x20 SET v_Anz = ACTIVITY_COUNT;\n\
             \x20 CALL MG_Db1.Q(v_Anz, 'x');\n\
             \x20 SET p_n = v_Anz;\n\
             END;"
        );
        assert_eq!(r.proc_refs, vec![("MG_Db1".to_string(), "Q".to_string())]);
    }

    #[test]
    fn markiert_fuer_llm() {
        let r = run("USE Db1\nGO\nCREATE PROCEDURE dbo.P AS\nBEGIN\n\
             UPDATE t SET A = 1 FROM Db1.dbo.T t LEFT JOIN Db1.dbo.T u ON u.A = t.A\n\
             EXEC Db1.dbo.Fehlt 1\n\
             EXEC Db1.dbo.Q @a = 1\n\
             END\nGO\n");
        assert!(r.llm.iter().any(|x| x.contains("UPDATE")), "{:?}", r.llm);
        assert!(r.llm.iter().any(|x| x.contains("benannte")), "{:?}", r.llm);
        assert_eq!(r.missing, vec!["Db1.dbo.Fehlt (Procedure)"]);
        assert!(r.sql.contains("-- TODO"));
    }

    #[test]
    fn foreign_keys_als_soft_ri() {
        let r = run("USE Db1\nGO\nCREATE PROCEDURE dbo.P AS\n\
             ALTER TABLE Db1.dbo.T WITH NOCHECK ADD\n\
             CONSTRAINT FK1 FOREIGN KEY(A) REFERENCES Db1.dbo.T (B)\n\
             , CONSTRAINT [FK2] FOREIGN KEY(A, C) REFERENCES [Db1].[dbo].[T] (B, D)\n\
             ALTER TABLE Db1.dbo.T ADD FOREIGN KEY (A) REFERENCES Db1.dbo.T (B)\nGO\n");
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert_eq!(
            r.sql,
            "REPLACE PROCEDURE MG_Db1.P ()\nBEGIN\n\
             \x20 ALTER TABLE MG_Db1.T ADD CONSTRAINT FK1 FOREIGN KEY (A) REFERENCES WITH NO CHECK OPTION MG_Db1.T (B);\n\
             \x20 ALTER TABLE MG_Db1.T ADD CONSTRAINT FK2 FOREIGN KEY (A, C) REFERENCES WITH NO CHECK OPTION MG_Db1.T (B, D);\n\
             \x20 ALTER TABLE MG_Db1.T ADD FOREIGN KEY (A) REFERENCES WITH NO CHECK OPTION MG_Db1.T (B);\n\
             END;"
        );
        let r = run("USE Db1\nGO\nCREATE PROCEDURE dbo.P AS\n\
             ALTER TABLE Db1.dbo.T ADD CONSTRAINT FK1 FOREIGN KEY(A) REFERENCES Db1.dbo.T (B) ON DELETE CASCADE\nGO\n");
        assert!(!r.llm.is_empty());
    }

    #[test]
    fn ablaufsteuerung_als_regel() {
        let r = run("USE Db1\nGO\nCREATE PROCEDURE dbo.P (@n int) AS\n\
             DECLARE @e int, @r bigint, @i int = 0\n\
             INSERT INTO Db1.dbo.T SELECT * FROM Db1.dbo.V\n\
             SELECT @e = @@error, @r = @@rowcount\n\
             IF (@e <> 0)\n BEGIN\n EXEC Db1.dbo.Q @e, 'x'\n RETURN(-1)\n END\n\
             ELSE IF (@r = 0)\n RETURN(-2)\n\
             ELSE\n BEGIN\n SET @i = @r\n END\n\
             WHILE @i < @n\n BEGIN\n SET @i = @i + 1\n IF @i = 5 BREAK\n END\n\
             INSERT INTO Db1.dbo.T VALUES (@i)\n\
             RETURN(0)\nGO\n");
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert_eq!(
            r.sql,
            "REPLACE PROCEDURE MG_Db1.P (IN p_n INTEGER)\nmain: BEGIN\n\
             \x20 DECLARE v_e INTEGER;\n\
             \x20 DECLARE v_r BIGINT;\n\
             \x20 DECLARE v_i INTEGER;\n\
             \x20 SET v_i = 0;\n\
             \x20 INSERT INTO MG_Db1.T SELECT * FROM MG_Db1.V;\n\
             \x20 SET v_e = SQLCODE;\n\
             \x20 SET v_r = ACTIVITY_COUNT;\n\
             \x20 IF (v_e <> 0) THEN\n\
             \x20   CALL MG_Db1.Q(v_e, 'x');\n\
             \x20   LEAVE main;\n\
             \x20 ELSEIF (v_r = 0) THEN\n\
             \x20   LEAVE main;\n\
             \x20 ELSE\n\
             \x20   SET v_i = v_r;\n\
             \x20 END IF;\n\
             \x20 loop1: WHILE v_i < p_n DO\n\
             \x20   SET v_i = v_i + 1;\n\
             \x20   IF v_i = 5 THEN\n\
             \x20     LEAVE loop1;\n\
             \x20   END IF;\n\
             \x20 END WHILE loop1;\n\
             \x20 INSERT INTO MG_Db1.T VALUES (v_i);\n\
             END main;"
        );
    }

    #[test]
    fn ablaufsteuerung_mit_try_bleibt_beim_llm() {
        let r = run("USE Db1\nGO\nCREATE PROCEDURE dbo.P AS\n\
             IF 1 = 1\n BEGIN\n BEGIN TRY\n DELETE FROM Db1.dbo.T\n END TRY\n BEGIN CATCH\n END CATCH\n END\n\
             INSERT INTO Db1.dbo.T VALUES (1)\nGO\n");
        assert!(r.llm.iter().any(|x| x.contains("TRY")), "{:?}", r.llm);
        assert!(r.sql.contains("-- TODO"));
        assert!(r.sql.contains("INSERT INTO MG_Db1.T VALUES (1);"));
    }

    #[test]
    fn statements_trennen() {
        let p = parse_files(&[SourceFile {
            path: "p.sql".into(),
            text: "USE Db1\nGO\nCREATE PROCEDURE dbo.P AS\nINSERT INTO t (a) SELECT a FROM u UNION ALL SELECT b FROM w\n\
                   UPDATE t SET a = CASE WHEN b = 1 THEN 2 ELSE 3 END WHERE c = 1\n\
                   WITH x AS (SELECT 1 AS a) INSERT INTO t SELECT a FROM x\nSELECT 1\n\
                   ALTER TABLE t WITH NOCHECK ADD CONSTRAINT c FOREIGN KEY (a) REFERENCES u (a)\nGO\n"
                .into(),
            encoding: "UTF-8",
        }]);
        let s = split_statements(&p.procs[0].body);
        let heads: Vec<String> = s.iter().map(|x| up(&x[0])).collect();
        assert_eq!(heads, vec!["INSERT", "UPDATE", "WITH", "SELECT", "ALTER"]);
    }
}
