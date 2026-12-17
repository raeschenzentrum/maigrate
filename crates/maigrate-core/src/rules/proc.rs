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
    pub notes: Vec<String>,
}

fn up(t: &Token) -> String {
    t.text.to_uppercase()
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
fn var_type(t: &[Token], ctx: &mut Ctx) -> Option<String> {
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
        vars: HashMap::new(),
    };
    ctx.vars
        .insert("@@ROWCOUNT".into(), "ACTIVITY_COUNT".into());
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
                }
            }
        }
    }
    let last = stmts.len().saturating_sub(1);
    for (k, s) in stmts.iter().enumerate() {
        if let Err(reason) = statement(s, k == last, &mut ctx, procs, &mut out) {
            ctx.r.llm.push(reason.clone());
            // Aufrufe nicht über die Namensregeln: Procedures stehen nicht im Tabellen-Katalog
            let text = if s[0].is_kw("EXEC") || s[0].is_kw("EXECUTE") {
                crate::parse::render_tokens(s)
            } else {
                render(&rw(s, &mut ctx))
            };
            out.lines.push(format!("-- TODO ({reason}):"));
            for l in text.lines() {
                out.lines.push(format!("-- {l}"));
            }
        }
    }

    let mut sql = format!(
        "REPLACE PROCEDURE {}.{} ({})\nBEGIN\n",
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
    sql.push_str("END;");
    // Reste aufräumen; mit TODO noch nicht, das LLM braucht die Variablen evtl.
    if ctx.r.llm.is_empty() {
        let (t, n) = super::prune::prune_proc(&sql);
        sql = t;
        out.notes.extend(n);
    }

    let mut r = ProcRules {
        sql,
        llm: ctx.r.llm,
        missing: ctx.r.missing,
        view_refs: ctx.r.view_refs,
        table_refs: ctx.r.table_refs,
        proc_refs: out.proc_refs,
        notes: out.notes,
    };
    for v in [&mut r.llm, &mut r.missing, &mut r.notes] {
        v.sort();
        v.dedup();
    }
    for v in [&mut r.view_refs, &mut r.table_refs, &mut r.proc_refs] {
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
    if s.get(1).is_some_and(|x| x.is_sym('(')) || s.get(1).is_some_and(|x| x.text.starts_with('@'))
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
        return Ok(());
    };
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
             IF EXISTS (SELECT 1 FROM Db1.dbo.T) BEGIN UPDATE t SET A = 1 FROM Db1.dbo.T t END\n\
             EXEC Db1.dbo.Fehlt 1\n\
             EXEC Db1.dbo.Q @a = 1\n\
             END\nGO\n");
        assert!(r.llm.iter().any(|x| x.contains("IF")), "{:?}", r.llm);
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
