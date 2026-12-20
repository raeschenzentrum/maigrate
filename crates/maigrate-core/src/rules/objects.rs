//! Stufe 5: Functions, Trigger, Synonyme und Sequences.
//!
//! - Skalare Function mit `RETURN ausdruck` wird eine SQL-UDF (`REPLACE FUNCTION … RETURN …`).
//!   Teradata-SQL-UDFs geben genau einen Ausdruck zurück und lesen keine Tabellen.
//! - Table-Function ohne Parameter (`RETURNS TABLE AS RETURN (SELECT …)`) wird eine View;
//!   Aufrufe `FROM dbo.f()` zeigen auf sie. Das erledigt die Pipeline mit den View-Regeln.
//! - Trigger `AFTER`/`FOR` wird je Ereignis ein Statement-Trigger
//!   (`REFERENCING NEW TABLE AS inserted OLD TABLE AS deleted FOR EACH STATEMENT`).
//! - Synonym auf Tabelle oder View wird eine View (`SELECT *`); auf Procedure oder Function
//!   zeigen Aufrufe direkt auf das Ziel.
//! - Sequence: Teradata kennt keine; Hinweis auf Ersatz, Handarbeit.

use std::collections::HashMap;

use serde::Serialize;

use super::names::ident;
use super::view::{Catalog, Ctx, ViewRules, render, rw, split_args};
use crate::config::Config;
use crate::lexer::Token;
use crate::model::{Loc, ObjectKind};
use crate::parse::{ModuleDef, ViewDef, render_tokens};

/// Übersetzte Function, Trigger oder Sequence.
#[derive(Debug, Clone, Serialize)]
pub struct TargetObject {
    pub kind: ObjectKind,
    pub source_database: String,
    pub source_schema: String,
    pub source_name: String,
    pub database: String,
    pub name: String,
    pub loc: Loc,
    pub status: super::table::Status,
    /// SQL im Ziel; mehrere Statements (z. B. ein Trigger je Ereignis). Leer: nichts zu senden.
    pub sql: Vec<String>,
    pub source_sql: String,
    /// Gründe für Handarbeit: Teradata kann das so nicht.
    pub manual: Vec<String>,
    /// Konstrukte ohne Regel (wie bei Views); Functions und Trigger gehen noch nicht ans LLM.
    pub llm_reasons: Vec<String>,
    pub missing: Vec<String>,
    pub notes: Vec<String>,
    pub table_refs: Vec<(String, String)>,
    pub view_refs: Vec<(String, String)>,
    pub func_refs: Vec<(String, String)>,
}

impl TargetObject {
    fn new(m: &ModuleDef, db: &str, name: &str) -> Self {
        Self {
            kind: m.kind,
            source_database: m.database.clone(),
            source_schema: m.schema.clone(),
            source_name: m.name.clone(),
            database: db.to_owned(),
            name: name.to_owned(),
            loc: m.loc.clone(),
            status: super::table::Status::Ok,
            sql: Vec::new(),
            source_sql: m.source_sql.clone(),
            manual: Vec::new(),
            llm_reasons: Vec::new(),
            missing: Vec::new(),
            notes: Vec::new(),
            table_refs: Vec::new(),
            view_refs: Vec::new(),
            func_refs: Vec::new(),
        }
    }

    /// Status aus den Befunden: fehlende Objekte oder Handarbeit → manuell, offene Regeln → Warnung.
    fn finish(mut self, r: ViewRules) -> Self {
        self.llm_reasons.extend(r.llm);
        self.missing.extend(r.missing);
        self.table_refs.extend(r.table_refs);
        self.view_refs.extend(r.view_refs);
        self.func_refs.extend(r.func_refs);
        for v in [&mut self.llm_reasons, &mut self.missing, &mut self.manual] {
            v.sort();
            v.dedup();
        }
        for v in [
            &mut self.table_refs,
            &mut self.view_refs,
            &mut self.func_refs,
        ] {
            v.sort();
            v.dedup();
        }
        self.status = if !self.missing.is_empty() || !self.manual.is_empty() {
            super::table::Status::Manuell
        } else if !self.llm_reasons.is_empty() {
            super::table::Status::Warnung
        } else {
            super::table::Status::Ok
        };
        if self.status != super::table::Status::Ok {
            self.sql.clear();
        }
        self
    }
}

fn ctx<'a>(db: &'a str, cat: &'a Catalog, cfg: &'a Config) -> Ctx<'a> {
    Ctx {
        db,
        cat,
        cfg,
        r: ViewRules::default(),
        dec_vars: Default::default(),
        vars: HashMap::new(),
        aliases: HashMap::new(),
        local: Default::default(),
    }
}

/// Teile einer skalaren Function, als Tokens.
pub struct ScalarParts {
    pub params: Vec<Token>,
    pub returns: Vec<Token>,
    pub body: Vec<Token>,
}

/// Art einer Function nach dem Kopf.
pub enum FunctionShape {
    /// Skalar: Parameter, Rückgabetyp, Rumpf.
    Scalar(ScalarParts),
    /// `RETURNS TABLE AS RETURN (SELECT …)`: Parameter und SELECT.
    InlineTable {
        params: Vec<Token>,
        select: Vec<Token>,
    },
    /// `RETURNS @t TABLE (…)`: mehrere Statements.
    MultiTable,
}

/// Liest den Kopf einer Function: `(params) RETURNS … [WITH …] [AS] rumpf`.
pub fn function_shape(rest: &[Token]) -> Option<FunctionShape> {
    let mut i = 0;
    let mut params = Vec::new();
    if rest.first().is_some_and(|t| t.is_sym('(')) {
        let close = super::view::matching(rest, 0);
        params = rest[1..close].to_vec();
        i = close + 1;
    }
    if !rest.get(i)?.is_kw("RETURNS") {
        return None;
    }
    i += 1;
    if rest.get(i)?.text.starts_with('@') {
        return Some(FunctionShape::MultiTable);
    }
    if rest[i].is_kw("TABLE") {
        // bis RETURN, dann das SELECT (mit oder ohne Klammern)
        let r = rest[i..].iter().position(|t| t.is_kw("RETURN"))? + i;
        let mut sel = rest[r + 1..].to_vec();
        while sel.last().is_some_and(|t| t.is_sym(';')) {
            sel.pop();
        }
        if sel.first().is_some_and(|t| t.is_sym('('))
            && super::view::matching(&sel, 0) == sel.len() - 1
        {
            sel = sel[1..sel.len() - 1].to_vec();
        }
        return Some(FunctionShape::InlineTable {
            params,
            select: sel,
        });
    }
    // Rückgabetyp bis WITH, AS oder BEGIN auf Tiefe 0
    let mut d = 0;
    let mut k = i;
    while k < rest.len() {
        let t = &rest[k];
        if t.is_sym('(') {
            d += 1;
        } else if t.is_sym(')') {
            d -= 1;
        } else if d == 0
            && (t.is_kw("WITH") || t.is_kw("AS") || t.is_kw("BEGIN") || t.is_kw("RETURN"))
        {
            break;
        }
        k += 1;
    }
    let returns = rest[i..k].to_vec();
    // WITH SCHEMABINDING, RETURNS NULL ON NULL INPUT … bis AS oder BEGIN
    while k < rest.len()
        && !(rest[k].is_kw("AS") || rest[k].is_kw("BEGIN") || rest[k].is_kw("RETURN"))
    {
        // `EXECUTE AS OWNER`: dieses AS leitet nicht den Rumpf ein
        let execute_as = (rest[k].is_kw("EXECUTE") || rest[k].is_kw("EXEC"))
            && rest.get(k + 1).is_some_and(|t| t.is_kw("AS"));
        k += if execute_as { 2 } else { 1 };
    }
    if rest.get(k).is_some_and(|t| t.is_kw("AS")) {
        k += 1;
    }
    Some(FunctionShape::Scalar(ScalarParts {
        params,
        returns,
        body: rest[k..].to_vec(),
    }))
}

/// Skalare Function als SQL-UDF.
pub fn translate_scalar_function(
    m: &ModuleDef,
    db: &str,
    name: &str,
    parts: &ScalarParts,
    cat: &Catalog,
    cfg: &Config,
) -> TargetObject {
    let ScalarParts {
        params,
        returns,
        body,
    } = parts;
    let mut o = TargetObject::new(m, db, name);
    let mut c = ctx(&m.database, cat, cfg);
    let prefix = &super::book::active().file.procedure.param_prefix;
    // Parameter
    let mut ps = Vec::new();
    if !params.is_empty() {
        for a in split_args(params) {
            let Some(n) = a.first().filter(|x| x.text.starts_with('@')) else {
                o.manual.push("Parameterliste nicht lesbar".into());
                continue;
            };
            let var = ident(&format!("{prefix}{}", &n.text[1..]));
            c.vars.insert(n.text.to_uppercase(), var.clone());
            if a[1..]
                .iter()
                .find(|x| !x.is_kw("AS"))
                .is_some_and(|x| super::view::is_dec_type(&x.text))
            {
                c.dec_vars.insert(n.text.to_uppercase());
            }
            let end = a
                .iter()
                .position(|x| x.is_sym('=') || x.is_kw("READONLY"))
                .unwrap_or(a.len());
            if a.iter().any(|x| x.is_sym('=')) {
                o.notes.push(format!(
                    "Parameter {}: Default-Wert entfällt, Teradata kennt keine",
                    n.text
                ));
            }
            match super::proc::var_type(&a[1..end], &mut c) {
                Some(ty) => ps.push(format!("{var} {ty}")),
                None => o
                    .manual
                    .push(format!("Parameter {} mit Tabellentyp", n.text)),
            }
        }
    }
    let ret = super::proc::var_type(returns, &mut c);
    if ret.is_none() {
        o.manual.push("Rückgabetyp nicht lesbar".into());
    }
    // Rumpf: [BEGIN] RETURN ausdruck [;] [END]
    let mut b: Vec<Token> = body.iter().filter(|t| !t.is_sym(';')).cloned().collect();
    if b.first().is_some_and(|t| t.is_kw("BEGIN")) && b.last().is_some_and(|t| t.is_kw("END")) {
        b = b[1..b.len() - 1].to_vec();
    }
    let expr = if b.first().is_some_and(|t| t.is_kw("RETURN")) {
        b[1..].to_vec()
    } else {
        Vec::new()
    };
    let only_return = !expr.is_empty()
        && !expr.iter().any(|t| {
            t.is_kw("DECLARE")
                || t.is_kw("SET")
                || t.is_kw("IF")
                || t.is_kw("RETURN")
                || t.is_kw("WHILE")
        });
    if !only_return {
        o.manual.push(
            "Function mit Variablen oder mehreren Statements: eine Teradata-SQL-UDF gibt genau einen Ausdruck zurück"
                .into(),
        );
    } else if expr.iter().any(|t| t.is_kw("SELECT")) {
        o.manual.push(
            "Function liest Tabellen: eine Teradata-SQL-UDF kann das nicht (Ersatz: View oder Join beim Aufrufer)"
                .into(),
        );
    }
    let r = if o.manual.is_empty() {
        let e = render(&rw(&expr, &mut c));
        let u = e.to_uppercase();
        let det = if ["CURRENT_", "RANDOM(", "NEWID"]
            .iter()
            .any(|k| u.contains(k))
        {
            "NOT DETERMINISTIC"
        } else {
            "DETERMINISTIC"
        };
        o.sql.push(format!(
            "REPLACE FUNCTION {}.{} ({}) RETURNS {} LANGUAGE SQL CONTAINS SQL {det} SQL SECURITY DEFINER COLLATION INVOKER INLINE TYPE 1 RETURN {e}",
            ident(db),
            ident(name),
            ps.join(", "),
            ret.unwrap_or_default()
        ));
        c.r
    } else {
        c.r
    };
    o.finish(r)
}

/// Function, die nicht übersetzt wird, mit Grund.
pub fn manual_function(m: &ModuleDef, db: &str, name: &str, why: &str) -> TargetObject {
    let mut o = TargetObject::new(m, db, name);
    o.manual.push(why.to_owned());
    o.finish(ViewRules::default())
}

/// Table-Function ohne Parameter als View.
pub fn inline_table_view(m: &ModuleDef, select: &[Token]) -> ViewDef {
    ViewDef {
        database: m.database.clone(),
        schema: m.schema.clone(),
        name: m.name.clone(),
        columns: Vec::new(),
        body: select.to_vec(),
        source_sql: m.source_sql.clone(),
        loc: m.loc.clone(),
    }
}

/// Trigger: je Ereignis ein Teradata-Statement-Trigger.
pub fn translate_trigger(
    m: &ModuleDef,
    db: &str,
    name: &str,
    cat: &Catalog,
    cfg: &Config,
) -> TargetObject {
    let mut o = TargetObject::new(m, db, name);
    let mut c = ctx(&m.database, cat, cfg);
    let t = &m.rest;
    // ON tabelle
    let Some(on) = t.iter().position(|x| x.is_kw("ON")) else {
        o.manual.push("Trigger ohne ON".into());
        return o.finish(c.r);
    };
    let mut k = on + 1;
    let mut parts: Vec<&Token> = Vec::new();
    while let Some(x) = t.get(k) {
        if x.is_name()
            && !(x.is_kw("AFTER") || x.is_kw("FOR") || x.is_kw("INSTEAD") || x.is_kw("WITH"))
        {
            parts.push(x);
            k += 1;
            if t.get(k).is_some_and(|d| d.is_sym('.')) {
                k += 1;
                continue;
            }
        }
        break;
    }
    if parts.is_empty()
        || t.get(on + 1)
            .is_some_and(|x| x.is_kw("DATABASE") || x.is_kw("ALL"))
    {
        o.manual
            .push("DDL-Trigger (ON DATABASE / ALL SERVER): gibt es in Teradata nicht".into());
        return o.finish(c.r);
    }
    let table_toks: Vec<Token> = {
        let mut v = Vec::new();
        for (n, p) in parts.iter().enumerate() {
            if n > 0 {
                v.push(Token {
                    kind: crate::lexer::TokKind::Sym,
                    text: ".".into(),
                    line: p.line,
                });
            }
            v.push((*p).clone());
        }
        v
    };
    // Tabelle wie in FROM auflösen
    let mut from = vec![Token {
        kind: crate::lexer::TokKind::Word,
        text: "FROM".into(),
        line: 0,
    }];
    from.extend(table_toks);
    let table = render(&rw(&from, &mut c))
        .trim_start_matches("FROM")
        .trim()
        .to_owned();
    // WITH ENCRYPTION / EXECUTE AS überspringen
    while t
        .get(k)
        .is_some_and(|x| !(x.is_kw("AFTER") || x.is_kw("FOR") || x.is_kw("INSTEAD")))
    {
        k += 1;
    }
    if t.get(k).is_some_and(|x| x.is_kw("INSTEAD")) {
        o.manual
            .push("INSTEAD OF-Trigger: gibt es in Teradata nicht".into());
        return o.finish(c.r);
    }
    k += 1;
    let mut events = Vec::new();
    while let Some(x) = t.get(k) {
        if x.is_kw("INSERT") || x.is_kw("UPDATE") || x.is_kw("DELETE") {
            events.push(x.text.to_uppercase());
        } else if !x.is_sym(',') {
            break;
        }
        k += 1;
    }
    let Some(as_pos) = t[k..].iter().position(|x| x.is_kw("AS")).map(|p| p + k) else {
        o.manual.push("Trigger ohne AS".into());
        return o.finish(c.r);
    };
    // Rumpf: BEGIN/END und SET NOCOUNT weg, Statements an `;` oder Statement-Anfang
    let mut body: Vec<Token> = t[as_pos + 1..].to_vec();
    if body.first().is_some_and(|x| x.is_kw("BEGIN")) && body.last().is_some_and(|x| x.is_kw("END"))
    {
        body = body[1..body.len() - 1].to_vec();
    }
    let stmts = split_dml(&body);
    let mut out_stmts = Vec::new();
    c.local.insert("INSERTED".into());
    c.local.insert("DELETED".into());
    for s in stmts {
        if s.first().is_some_and(|x| x.is_kw("SET")) && s.get(1).is_some_and(|x| x.is_kw("NOCOUNT"))
        {
            continue;
        }
        let head = s.first().map(|x| x.text.to_uppercase()).unwrap_or_default();
        if !["INSERT", "UPDATE", "DELETE"].contains(&head.as_str()) {
            o.manual.push(format!(
                "Trigger-Rumpf mit {head}: Teradata-Trigger führen nur INSERT, UPDATE, DELETE aus"
            ));
            continue;
        }
        if s.iter().any(|x| x.text.starts_with('@')) {
            o.manual.push("Trigger-Rumpf mit Variablen".into());
            continue;
        }
        if s.windows(2)
            .any(|w| (w[0].is_kw("UPDATE") || w[0].is_kw("COLUMNS_UPDATED")) && w[1].is_sym('('))
        {
            o.manual
                .push("UPDATE() / COLUMNS_UPDATED() im Trigger: gibt es in Teradata nicht".into());
            continue;
        }
        if head == "UPDATE" && s.iter().any(|x| x.is_kw("FROM")) {
            c.r.llm.push("UPDATE … FROM".into());
        }
        out_stmts.push(render(&rw(&s, &mut c)));
    }
    if events.is_empty() {
        o.manual.push("Trigger ohne Ereignis".into());
    }
    if out_stmts.is_empty() && o.manual.is_empty() {
        o.manual.push("Trigger ohne Statements".into());
    }
    // inserted gibt es nur bei INSERT und UPDATE, deleted nur bei UPDATE und DELETE
    let uses = |w: &str| body.iter().any(|x| x.text.eq_ignore_ascii_case(w));
    for ev in &events {
        if ev == "INSERT" && uses("deleted") {
            o.manual.push(
                "Trigger für INSERT liest deleted: in Teradata gibt es dort keine alte Tabelle"
                    .into(),
            );
        }
        if ev == "DELETE" && uses("inserted") {
            o.manual.push(
                "Trigger für DELETE liest inserted: in Teradata gibt es dort keine neue Tabelle"
                    .into(),
            );
        }
    }
    let refs = |ev: &str| match ev {
        "INSERT" => "REFERENCING NEW TABLE AS inserted",
        "DELETE" => "REFERENCING OLD TABLE AS deleted",
        _ => "REFERENCING OLD TABLE AS deleted NEW TABLE AS inserted",
    };
    let body_sql: String = out_stmts
        .iter()
        .map(|s| format!("{s};"))
        .collect::<Vec<_>>()
        .join(" ");
    for ev in &events {
        let n = if events.len() == 1 {
            name.to_owned()
        } else {
            let base: String = name.chars().take(126).collect();
            format!("{base}_{}", &ev[..1])
        };
        o.sql.push(format!(
            "REPLACE TRIGGER {}.{} AFTER {ev} ON {table} {} FOR EACH STATEMENT ({body_sql})",
            ident(db),
            ident(&n),
            refs(ev)
        ));
    }
    if events.len() > 1 {
        o.notes.push(format!(
            "Teradata kennt ein Ereignis je Trigger: {} Trigger mit Endung _I, _U, _D",
            events.len()
        ));
    }
    o.finish(c.r)
}

/// Trennt einen Rumpf in Statements: an `;` oder vor INSERT/UPDATE/DELETE/SET/IF/… auf Tiefe 0.
fn split_dml(t: &[Token]) -> Vec<Vec<Token>> {
    const STARTS: &[&str] = &[
        "INSERT",
        "UPDATE",
        "DELETE",
        "SET",
        "IF",
        "DECLARE",
        "EXEC",
        "EXECUTE",
        "PRINT",
        "RAISERROR",
        "ROLLBACK",
        "MERGE",
        "WHILE",
        "RETURN",
    ];
    let mut out: Vec<Vec<Token>> = Vec::new();
    let mut cur: Vec<Token> = Vec::new();
    let mut d = 0;
    for (k, x) in t.iter().enumerate() {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        }
        if d == 0 && x.is_sym(';') {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            continue;
        }
        // `INSERT … SELECT` und `UPDATE … SET`: SET nach UPDATE beginnt kein Statement
        let starts = d == 0
            && STARTS.iter().any(|w| x.is_kw(w))
            && !cur.is_empty()
            && !(x.is_kw("SET") && cur.first().is_some_and(|f| f.is_kw("UPDATE")))
            && !(k > 0 && t[k - 1].is_kw("ON") || k > 0 && t[k - 1].is_kw("FOR"));
        if starts {
            out.push(std::mem::take(&mut cur));
        }
        cur.push(x.clone());
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Ziel eines Synonyms: (Datenbank, Schema, Name) der Quelle; `None` bei Verweis auf einen
/// anderen Server.
pub fn synonym_target(m: &ModuleDef) -> Result<(String, String, String), String> {
    let t = &m.rest;
    let f = t
        .iter()
        .position(|x| x.is_kw("FOR"))
        .ok_or("Synonym ohne FOR")?;
    let parts: Vec<Option<String>> = {
        let mut v = Vec::new();
        let mut k = f + 1;
        while let Some(x) = t.get(k) {
            if x.is_name() {
                v.push(Some(x.text.clone()));
                k += 1;
            } else if x.is_sym('.') {
                if t.get(k + 1).is_some_and(|n| n.is_sym('.')) {
                    v.push(None);
                }
                k += 1;
                continue;
            } else {
                break;
            }
            if !t.get(k).is_some_and(|d| d.is_sym('.')) {
                break;
            }
            k += 1;
        }
        v
    };
    let get = |p: &Option<String>, d: &str| p.clone().unwrap_or_else(|| d.to_owned());
    match parts.len() {
        1 => Ok((m.database.clone(), m.schema.clone(), get(&parts[0], ""))),
        2 => Ok((
            m.database.clone(),
            get(&parts[0], "dbo"),
            get(&parts[1], ""),
        )),
        3 => Ok((
            get(&parts[0], &m.database),
            get(&parts[1], "dbo"),
            get(&parts[2], ""),
        )),
        4 => Err(
            "Synonym auf einen anderen Server (Linked Server): gibt es in Teradata nicht".into(),
        ),
        _ => Err("Synonym-Ziel nicht lesbar".into()),
    }
}

/// Synonym auf Tabelle oder View als View `SELECT * FROM ziel`.
pub fn synonym_view(m: &ModuleDef, target: &(String, String, String)) -> ViewDef {
    let l = m.loc.line;
    let w = |s: &str, k: crate::lexer::TokKind| Token {
        kind: k,
        text: s.to_owned(),
        line: l,
    };
    use crate::lexer::TokKind::{Ident, Sym, Word};
    let body = vec![
        w("SELECT", Word),
        w("*", Sym),
        w("FROM", Word),
        w(&target.0, Ident),
        w(".", Sym),
        w(&target.1, Ident),
        w(".", Sym),
        w(&target.2, Ident),
    ];
    ViewDef {
        database: m.database.clone(),
        schema: m.schema.clone(),
        name: m.name.clone(),
        columns: Vec::new(),
        source_sql: render_tokens(&body),
        body,
        loc: m.loc.clone(),
    }
}

/// Synonym ohne eigenes Objekt im Ziel (auf Procedure oder Function) oder mit Fehler.
pub fn synonym_object(
    m: &ModuleDef,
    db: &str,
    note: Option<String>,
    manual: Option<String>,
) -> TargetObject {
    let mut o = TargetObject::new(m, db, &m.name);
    o.notes.extend(note);
    o.manual.extend(manual);
    o.finish(ViewRules::default())
}

/// Sequence: Teradata kennt keine. Handarbeit mit Vorschlag.
pub fn translate_sequence(m: &ModuleDef, db: &str, name: &str) -> TargetObject {
    let mut o = TargetObject::new(m, db, name);
    o.manual.push(
        "Teradata kennt keine Sequences. Ersatz: IDENTITY-Spalte (GENERATED BY DEFAULT AS IDENTITY) in der Tabelle, die die Werte bekommt, oder eine Zähltabelle mit UPDATE und SELECT in einer Transaktion"
            .into(),
    );
    o.finish(ViewRules::default())
}
