//! Stufe 4: Views regelbasiert vorübersetzen.
//!
//! Die Regeln erledigen alles, was eindeutig ist: Namen (mit Präfix und Umbenennung),
//! Tabellen-Hints, `alias = ausdruck`, häufige Funktionen, `CAST` mit Typ-Mapping.
//! Was übrig bleibt, wird mit Grund markiert und geht ans LLM.

use std::collections::HashMap;

use super::names::{ident, target_name};
use super::types::map_type;
use crate::config::Config;
use crate::lexer::{TokKind, Token};
use crate::model::{DataType, TypeArg};
use crate::parse::ViewDef;

/// Alle Objekte im Ziel: (Datenbank, Schema, Name) der Quelle, gross → Ziel.
#[derive(Debug, Default)]
pub struct Catalog {
    map: HashMap<(String, String, String), Target>,
}

#[derive(Debug, Clone)]
pub struct Target {
    pub database: String,
    pub name: String,
    pub is_view: bool,
}

impl Catalog {
    pub fn insert(&mut self, db: &str, schema: &str, name: &str, t: Target) {
        self.map.insert(
            (
                db.to_uppercase(),
                schema.to_uppercase(),
                name.to_uppercase(),
            ),
            t,
        );
    }
    pub fn get(&self, db: &str, schema: &str, name: &str) -> Option<&Target> {
        self.map.get(&(
            db.to_uppercase(),
            schema.to_uppercase(),
            name.to_uppercase(),
        ))
    }
}

/// View im Ziel, nach den Regeln.
#[derive(Debug, Clone, serde::Serialize)]
pub struct TargetView {
    pub source_database: String,
    pub source_schema: String,
    pub source_name: String,
    pub database: String,
    pub name: String,
    pub loc: crate::model::Loc,
    pub status: super::table::Status,
    /// `REPLACE VIEW` nach den Regeln, ohne `;`.
    pub sql: String,
    /// Quelle als Text, für das LLM.
    pub source_sql: String,
    /// Gründe für das LLM; leer heisst: Regeln reichen.
    pub llm_reasons: Vec<String>,
    /// Objekte, die im Bestand fehlen; dann wird die View nicht gesendet.
    pub missing: Vec<String>,
    pub view_refs: Vec<(String, String)>,
    pub table_refs: Vec<(String, String)>,
}

/// Ergebnis der Regeln für eine View.
#[derive(Debug, Clone, Default)]
pub struct ViewRules {
    /// `REPLACE VIEW …` ohne `;`.
    pub sql: String,
    /// Views im Ziel, auf die diese View verweist (Datenbank, Name).
    pub view_refs: Vec<(String, String)>,
    /// Tabellen im Ziel, auf die diese View verweist (Datenbank, Name).
    pub table_refs: Vec<(String, String)>,
    /// Objekte, die im Bestand fehlen.
    pub missing: Vec<String>,
    /// Gründe, warum das LLM übersetzen muss.
    pub llm: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) struct O {
    pub(super) text: String,
    pub(super) line: u32,
    /// Funktionsname: kein Leerzeichen vor `(`.
    pub(super) func: bool,
}

pub(super) struct Ctx<'a> {
    pub(super) db: &'a str,
    pub(super) cat: &'a Catalog,
    pub(super) cfg: &'a Config,
    pub(super) r: ViewRules,
    /// Variablen einer Procedure: `@NAME` (gross) → Text im Ziel. Leer bei Views.
    pub(super) vars: HashMap<String, String>,
}

pub fn translate_view(
    v: &ViewDef,
    target_db: &str,
    target_name_: &str,
    cat: &Catalog,
    cfg: &Config,
) -> ViewRules {
    let mut ctx = Ctx {
        db: &v.database,
        cat,
        cfg,
        r: ViewRules::default(),
        vars: HashMap::new(),
    };
    let toks = strip_hints(&v.body);
    let toks = top_and_order(toks, &mut ctx);
    let toks = alias_eq(toks);
    let out = rw(&toks, &mut ctx);
    let line = v.body.first().map(|t| t.line).unwrap_or(0);
    let mut head = vec![
        o("REPLACE VIEW", line),
        o(
            &format!("{}.{}", ident(target_db), ident(target_name_)),
            line,
        ),
    ];
    if !v.columns.is_empty() {
        let cols: Vec<String> = v.columns.iter().map(|c| ident(&target_name(c).0)).collect();
        head.push(o(&format!("({})", cols.join(", ")), line));
    }
    head.push(o("AS", line));
    head.extend(out);
    ctx.r.sql = render(&head);
    ctx.r.missing.sort();
    ctx.r.missing.dedup();
    ctx.r.llm.sort();
    ctx.r.llm.dedup();
    ctx.r.view_refs.sort();
    ctx.r.view_refs.dedup();
    ctx.r.table_refs.sort();
    ctx.r.table_refs.dedup();
    ctx.r
}

pub(super) fn o(text: &str, line: u32) -> O {
    O {
        text: text.to_owned(),
        line,
        func: false,
    }
}

pub(super) fn render(out: &[O]) -> String {
    let mut s = String::new();
    let mut line = out.first().map(|t| t.line).unwrap_or(0);
    let mut prev: Option<&O> = None;
    for t in out {
        if t.line > line {
            s.push('\n');
            line = t.line;
        } else if let Some(p) = prev {
            let glue = p.text == "("
                || p.text == "."
                || t.text == ")"
                || t.text == ","
                || t.text == "."
                || (t.text == "(" && p.func);
            if !glue {
                s.push(' ');
            }
        }
        s.push_str(&t.text);
        prev = Some(t);
    }
    s
}

/// Index der schliessenden Klammer zur öffnenden bei `open`.
pub(super) fn matching(t: &[Token], open: usize) -> usize {
    let mut d = 0;
    for (i, x) in t.iter().enumerate().skip(open) {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
            if d == 0 {
                return i;
            }
        }
    }
    t.len().saturating_sub(1)
}

/// Teilt Argumente an Kommas auf Tiefe 0.
pub(super) fn split_args(t: &[Token]) -> Vec<&[Token]> {
    let mut out = Vec::new();
    let mut d = 0;
    let mut start = 0;
    for (i, x) in t.iter().enumerate() {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        } else if x.is_sym(',') && d == 0 {
            out.push(&t[start..i]);
            start = i + 1;
        }
    }
    if start < t.len() || !t.is_empty() {
        out.push(&t[start..]);
    }
    out
}

/// Entfernt `WITH (NOLOCK)` und `(NOLOCK)`.
pub(super) fn strip_hints(t: &[Token]) -> Vec<Token> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < t.len() {
        let with = t[i].is_kw("WITH") && t.get(i + 1).is_some_and(|x| x.is_sym('('));
        let open = if with { i + 1 } else { i };
        if t[open].is_sym('(') {
            let close = matching(t, open);
            let inner = &t[open + 1..close];
            let only_hints = !inner.is_empty()
                && inner.iter().all(|x| {
                    x.is_sym(',')
                        || (x.kind == TokKind::Word
                            && super::book::active()
                                .file
                                .view
                                .table_hints
                                .iter()
                                .any(|h| x.is_kw(h)))
                });
            if only_hints {
                i = close + 1;
                continue;
            }
        }
        out.push(t[i].clone());
        i += 1;
    }
    out
}

/// `TOP 100 PERCENT … ORDER BY` auf oberster Ebene: beides weglassen.
/// Andere `TOP` oder ein `ORDER BY` ohne `TOP` gehen ans LLM.
fn top_and_order(t: Vec<Token>, ctx: &mut Ctx) -> Vec<Token> {
    let mut out = Vec::new();
    let mut d = 0;
    let mut drop_order = false;
    let mut i = 0;
    while i < t.len() {
        let x = &t[i];
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        }
        if d == 0 && x.is_kw("TOP") {
            let hundred = t.get(i + 1).is_some_and(|n| n.text == "100")
                && t.get(i + 2).is_some_and(|p| p.is_kw("PERCENT"));
            if hundred && super::book::active().file.view.drop_top_100_percent {
                drop_order = true;
                i += 3;
                continue;
            }
            ctx.r.llm.push("TOP n".into());
        }
        if d == 0 && x.is_kw("ORDER") && t.get(i + 1).is_some_and(|b| b.is_kw("BY")) {
            if drop_order {
                // bis zum Ende oder zum nächsten UNION auf Tiefe 0
                let mut j = i;
                let mut dd = 0;
                while j < t.len() {
                    if t[j].is_sym('(') {
                        dd += 1;
                    } else if t[j].is_sym(')') {
                        dd -= 1;
                    } else if dd == 0
                        && (t[j].is_kw("UNION") || t[j].is_kw("EXCEPT") || t[j].is_kw("INTERSECT"))
                    {
                        break;
                    }
                    j += 1;
                }
                i = j;
                continue;
            }
            ctx.r.llm.push("ORDER BY in der View".into());
        }
        out.push(x.clone());
        i += 1;
    }
    out
}

const SELECT_END: &[&str] = &[
    "FROM",
    "WHERE",
    "GROUP",
    "HAVING",
    "ORDER",
    "UNION",
    "EXCEPT",
    "INTERSECT",
    "INTO",
];

/// `SELECT [alias] = ausdruck` → `SELECT ausdruck AS alias`.
pub(super) fn alias_eq(t: Vec<Token>) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::new();
    let mut d: i32 = 0;
    let mut selects: Vec<i32> = Vec::new();
    let mut item_start = false;
    let mut i = 0;
    while i < t.len() {
        let x = &t[i];
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
            while selects.last().is_some_and(|&s| s > d) {
                selects.pop();
            }
        }
        let in_select = selects.last() == Some(&d);
        if x.is_kw("SELECT") {
            selects.push(d);
            out.push(x.clone());
            i += 1;
            while i < t.len() && (t[i].is_kw("DISTINCT") || t[i].is_kw("ALL")) {
                out.push(t[i].clone());
                i += 1;
            }
            item_start = true;
            continue;
        }
        if in_select && SELECT_END.iter().any(|k| x.is_kw(k)) {
            selects.pop();
            item_start = false;
        } else if in_select && x.is_sym(',') {
            out.push(x.clone());
            item_start = true;
            i += 1;
            continue;
        } else if in_select && item_start {
            item_start = false;
            let is_alias = matches!(x.kind, TokKind::Word | TokKind::Ident | TokKind::Str)
                && t.get(i + 1).is_some_and(|e| e.is_sym('='))
                && !t
                    .get(i + 2)
                    .is_some_and(|e| e.is_sym('=') || e.is_sym('>') || e.is_sym('<'));
            if is_alias {
                // Ausdruck bis Komma oder Ende der Select-Liste
                let mut j = i + 2;
                let mut dd = 0;
                while j < t.len() {
                    let y = &t[j];
                    if y.is_sym('(') {
                        dd += 1;
                    } else if y.is_sym(')') {
                        if dd == 0 {
                            break;
                        }
                        dd -= 1;
                    } else if dd == 0 && (y.is_sym(',') || SELECT_END.iter().any(|k| y.is_kw(k))) {
                        break;
                    }
                    j += 1;
                }
                // Ausdruck selbst kann weitere Selects enthalten: rekursiv
                out.extend(alias_eq(t[i + 2..j].to_vec()));
                let line = t[j - 1].line;
                out.push(Token {
                    kind: TokKind::Word,
                    text: "AS".into(),
                    line,
                });
                let mut a = x.clone();
                a.kind = TokKind::Ident;
                a.line = line;
                out.push(a);
                i = j;
                continue;
            }
        }
        out.push(x.clone());
        i += 1;
    }
    out
}

/// Liest einen Typ wie `varchar(10)` aus Tokens.
pub(super) fn parse_type(t: &[Token]) -> Option<DataType> {
    let name = t.first()?.text.to_lowercase();
    let mut args = Vec::new();
    if t.get(1).is_some_and(|x| x.is_sym('(')) {
        for x in &t[2..] {
            if x.is_sym(')') {
                break;
            }
            if x.kind == TokKind::Num {
                args.push(TypeArg::Num(x.text.parse().ok()?));
            } else if x.is_kw("MAX") {
                args.push(TypeArg::Max);
            }
        }
    }
    Some(DataType { name, args })
}

fn name_of(t: &Token) -> String {
    t.text.clone()
}

/// Spalten- oder Aliasname im Ziel.
fn col(t: &Token) -> String {
    if t.kind == TokKind::Ident {
        ident(&target_name(&t.text).0)
    } else {
        t.text.clone()
    }
}

/// Regeln auf eine Token-Folge anwenden.
pub(super) fn rw(t: &[Token], ctx: &mut Ctx) -> Vec<O> {
    let mut out: Vec<O> = Vec::new();
    let mut i = 0;
    while i < t.len() {
        let x = &t[i];
        let line = x.line;
        // Variable einer Procedure
        if x.kind == TokKind::Word
            && let Some(v) = ctx.vars.get(&x.text.to_uppercase())
        {
            out.push(o(v, line));
            i += 1;
            continue;
        }
        // BINARY_CHECKSUM(a) <> BINARY_CHECKSUM(b): Vergleich statt Prüfsumme
        if let Some((text, next)) = checksum_compare(t, i, ctx) {
            out.push(o(&text, line));
            i = next;
            continue;
        }
        // Funktionsaufruf
        if x.kind == TokKind::Word
            && t.get(i + 1).is_some_and(|n| n.is_sym('('))
            && !is_keyword_paren(x)
        {
            let close = matching(t, i + 1);
            let inner = &t[i + 2..close.max(i + 2)];
            let f = x.text.to_uppercase();
            let args = split_args(inner);
            let emit_fn = |out: &mut Vec<O>, name: &str, body: Vec<O>| {
                out.push(O {
                    text: name.into(),
                    line,
                    func: true,
                });
                out.push(o("(", line));
                out.extend(body);
                out.push(o(")", line));
            };
            let n_args = if inner.is_empty() { 0 } else { args.len() };
            match f.as_str() {
                "CAST" => {
                    // CAST(ausdruck AS typ): letztes AS auf Tiefe 0
                    let mut d = 0;
                    let mut as_pos = None;
                    for (k, y) in inner.iter().enumerate() {
                        if y.is_sym('(') {
                            d += 1;
                        } else if y.is_sym(')') {
                            d -= 1;
                        } else if d == 0 && y.is_kw("AS") {
                            as_pos = Some(k);
                        }
                    }
                    match as_pos.and_then(|k| parse_type(&inner[k + 1..]).map(|dt| (k, dt))) {
                        Some((k, dt)) => {
                            let ty = map_type(&dt, ctx.cfg);
                            if let Some(m) = ty.manual {
                                ctx.r.llm.push(m);
                            }
                            let mut b = rw(&inner[..k], ctx);
                            b.push(o("AS", line));
                            b.push(o(&ty.sql, line));
                            emit_fn(&mut out, "CAST", b);
                        }
                        None => {
                            let b = rw(inner, ctx);
                            emit_fn(&mut out, "CAST", b);
                        }
                    }
                }
                _ => match apply_function_rule(&f, &args, n_args, line, ctx) {
                    Some(Applied::Template(text)) => out.push(o(&text, line)),
                    Some(Applied::Rename(name)) => {
                        let b = rw(inner, ctx);
                        emit_fn(&mut out, &name, b);
                    }
                    None => {
                        let b = rw(inner, ctx);
                        let n = x.text.clone();
                        emit_fn(&mut out, &n, b);
                    }
                },
            }
            i = close + 1;
            continue;
        }
        // Name, ein- oder mehrteilig
        if x.is_name() && !(x.kind == TokKind::Word && is_plain_keyword(x)) {
            let mut parts: Vec<Option<&Token>> = vec![Some(x)];
            let mut j = i;
            while t.get(j + 1).is_some_and(|d| d.is_sym('.')) {
                if t.get(j + 2).is_some_and(|d| d.is_sym('.')) {
                    parts.push(None);
                    j += 1;
                    continue;
                }
                match t.get(j + 2) {
                    Some(n) if n.is_name() || n.is_sym('*') => {
                        parts.push(Some(n));
                        j += 2;
                    }
                    _ => break,
                }
            }
            let after_from = out.last().is_some_and(|p| {
                let u = p.text.to_uppercase();
                u == "FROM" || u == "JOIN" || u == "APPLY"
            });
            out.extend(name_parts(&parts, after_from, line, ctx));
            i = j + 1;
            continue;
        }
        match x.kind {
            TokKind::Str => out.push(o(&format!("'{}'", x.text.replace('\'', "''")), line)),
            TokKind::Word if x.text.starts_with('#') || x.text.starts_with('@') => {
                ctx.r
                    .llm
                    .push(format!("{} (Variable oder temporäre Tabelle)", x.text));
                out.push(o(&x.text, line));
            }
            TokKind::Sym if x.text == "+" => {
                let near_str = i > 0 && t[i - 1].kind == TokKind::Str
                    || t.get(i + 1).is_some_and(|n| n.kind == TokKind::Str);
                if near_str {
                    ctx.r.llm.push("String-Verkettung mit +".into());
                }
                out.push(o("+", line));
            }
            TokKind::Sym if matches!(x.text.as_str(), "<" | ">" | "!" | "=") => {
                // `<>`, `>=`, `!=` wieder zusammenfügen
                if let Some(p) = out.last_mut()
                    && matches!(p.text.as_str(), "<" | ">" | "!")
                    && x.text != "!"
                    && p.line == line
                {
                    p.text.push_str(&x.text);
                    if p.text == "!=" {
                        p.text = "<>".into();
                    }
                    i += 1;
                    continue;
                }
                out.push(o(&x.text, line));
            }
            _ => out.push(o(&x.text, line)),
        }
        i += 1;
    }
    out
}

/// `BINARY_CHECKSUM(a) <> BINARY_CHECKSUM(b)` (auch `!=`, `=`) mit je einem Argument.
/// In MS SQL heisst das: Wert hat sich geändert, Gross/klein zählt, NULL gegen Wert ist
/// eine Änderung. Teradata hat keine solche Prüfsumme; der Vergleich der Werte ist genauer.
/// `CASESPECIFIC` geht nur für Text, darum der Umweg über `VARCHAR`; so passt die Regel
/// für jeden Typ. Gibt den Text und die Position nach dem Ausdruck zurück.
fn checksum_compare(t: &[Token], i: usize, ctx: &mut Ctx) -> Option<(String, usize)> {
    let is_cs = |k: usize| {
        t.get(k)
            .is_some_and(|x| x.kind == TokKind::Word && x.is_kw("BINARY_CHECKSUM"))
            && t.get(k + 1).is_some_and(|n| n.is_sym('('))
    };
    if !is_cs(i) {
        return None;
    }
    let c1 = matching(t, i + 1);
    // Operator: `<` `>`, `!` `=` oder `=`
    let (ne, j) = match (t.get(c1 + 1), t.get(c1 + 2)) {
        (Some(a), Some(b)) if a.is_sym('<') && b.is_sym('>') => (true, c1 + 3),
        (Some(a), Some(b)) if a.is_sym('!') && b.is_sym('=') => (true, c1 + 3),
        (Some(a), _) if a.is_sym('=') => (false, c1 + 2),
        _ => return None,
    };
    if !is_cs(j) {
        return None;
    }
    let c2 = matching(t, j + 1);
    let a = &t[i + 2..c1];
    let b = &t[j + 2..c2];
    let single = |x: &[Token]| !x.is_empty() && split_args(x).len() == 1 && !x[0].is_sym('*');
    if !single(a) || !single(b) {
        return None;
    }
    let a = render(&rw(a, ctx));
    let b = render(&rw(b, ctx));
    let cs = |v: &str| format!("CAST({v} AS VARCHAR(32000) CASESPECIFIC)");
    let text = if ne {
        format!(
            "({} <> {} OR ({a} IS NULL AND {b} IS NOT NULL) OR ({a} IS NOT NULL AND {b} IS NULL))",
            cs(&a),
            cs(&b)
        )
    } else {
        format!("({} = {} OR ({a} IS NULL AND {b} IS NULL))", cs(&a), cs(&b))
    };
    Some((text, c2 + 1))
}

enum Applied {
    Template(String),
    Rename(String),
}

/// Funktionsregel aus dem Regelwerk. `None`: Funktion bleibt, wie sie ist
/// (mit LLM-Grund, falls die Regel das verlangt oder keine Form passt).
fn apply_function_rule(
    f: &str,
    args: &[&[Token]],
    n_args: usize,
    line: u32,
    ctx: &mut Ctx,
) -> Option<Applied> {
    let rule = super::book::active().function(f)?.clone();
    let render_arg = |k: usize, ctx: &mut Ctx| -> String {
        args.get(k.wrapping_sub(1))
            .map(|a| render(&rw(a, ctx)))
            .unwrap_or_default()
    };
    let fill = |tpl: &str, ctx: &mut Ctx| -> String {
        let mut s = tpl.to_owned();
        for k in (1..=n_args).rev() {
            let key = format!("{{{k}}}");
            if s.contains(&key) {
                let v = render_arg(k, ctx);
                s = s.replace(&key, &v);
            }
        }
        s
    };
    // Erstes Token des Arguments k (ab 1) passt auf einen der Werte
    let hit = |k: usize, values: &[String]| {
        let v = args
            .get(k.wrapping_sub(1))
            .and_then(|a| a.first())
            .map(|t| t.text.as_str())
            .unwrap_or_default();
        values.iter().any(|x| x.eq_ignore_ascii_case(v))
    };
    for c in &rule.cases {
        if hit(c.arg, &c.values) && c.and.iter().all(|w| hit(w.arg, &w.values)) {
            return Some(Applied::Template(fill(&c.template, ctx)));
        }
    }
    if let Some(tpl) = &rule.template
        && rule.args.is_none_or(|n| n == n_args)
    {
        return Some(Applied::Template(fill(tpl, ctx)));
    }
    if let Some(r) = &rule.rename {
        return Some(Applied::Rename(r.clone()));
    }
    // llm = true, oder keine Form passt
    let _ = line;
    ctx.r.llm.push(format!("Funktion {f}"));
    None
}

/// Schlüsselwörter vor `(`, die keine Funktionen sind.
fn is_keyword_paren(x: &Token) -> bool {
    [
        "IN", "AS", "AND", "OR", "NOT", "EXISTS", "OVER", "FROM", "JOIN", "ON", "WHERE", "SELECT",
        "VALUES", "WHEN", "THEN", "ELSE", "BY",
    ]
    .iter()
    .any(|k| x.is_kw(k))
}

/// Wörter, die nie Namen sind.
fn is_plain_keyword(x: &Token) -> bool {
    [
        "SELECT",
        "FROM",
        "WHERE",
        "AND",
        "OR",
        "NOT",
        "NULL",
        "IS",
        "IN",
        "AS",
        "ON",
        "JOIN",
        "LEFT",
        "RIGHT",
        "INNER",
        "OUTER",
        "FULL",
        "CROSS",
        "UNION",
        "ALL",
        "DISTINCT",
        "CASE",
        "WHEN",
        "THEN",
        "ELSE",
        "END",
        "GROUP",
        "BY",
        "ORDER",
        "HAVING",
        "OVER",
        "PARTITION",
        "ASC",
        "DESC",
        "LIKE",
        "BETWEEN",
        "EXISTS",
        "WITH",
        "ROWS",
        "RANGE",
        "UNBOUNDED",
        "PRECEDING",
        "FOLLOWING",
        "CURRENT",
        "ROW",
        "EXCEPT",
        "INTERSECT",
        "TOP",
        "PERCENT",
        "APPLY",
        "ESCAPE",
    ]
    .iter()
    .any(|k| x.is_kw(k))
}

fn name_parts(parts: &[Option<&Token>], after_from: bool, line: u32, ctx: &mut Ctx) -> Vec<O> {
    let txt = |p: &Option<&Token>| p.map(name_of);
    let n = parts.len();
    let object = |db: &str, schema: &str, obj: &str, ctx: &mut Ctx| -> Option<String> {
        let t = ctx.cat.get(db, schema, obj)?.clone();
        if t.is_view {
            ctx.r.view_refs.push((t.database.clone(), t.name.clone()));
        } else {
            ctx.r.table_refs.push((t.database.clone(), t.name.clone()));
        }
        Some(format!("{}.{}", ident(&t.database), ident(&t.name)))
    };
    let joined = |ps: &[Option<&Token>]| -> String {
        ps.iter()
            .map(|p| p.map(col).unwrap_or_default())
            .collect::<Vec<_>>()
            .join(".")
    };
    if n >= 3 {
        let db = txt(&parts[n - 3]).unwrap_or_else(|| ctx.db.to_owned());
        let sch = txt(&parts[n - 2]).unwrap_or_else(|| "dbo".into());
        let obj = txt(&parts[n - 1]).unwrap_or_default();
        if let Some(s) = object(&db, &sch, &obj, ctx) {
            return vec![o(&s, line)];
        }
        // db.schema.tabelle.spalte
        if n == 4 {
            let db = txt(&parts[0]).unwrap_or_else(|| ctx.db.to_owned());
            let sch = txt(&parts[1]).unwrap_or_else(|| "dbo".into());
            let obj = txt(&parts[2]).unwrap_or_default();
            if let Some(s) = object(&db, &sch, &obj, ctx) {
                return vec![o(
                    &format!("{s}.{}", parts[3].map(col).unwrap_or_default()),
                    line,
                )];
            }
        }
        ctx.r.missing.push(format!("{db}.{sch}.{obj}"));
        return vec![o(&joined(parts), line)];
    }
    if n == 2 {
        let a = txt(&parts[0]).unwrap_or_default();
        let b = txt(&parts[1]).unwrap_or_default();
        if let Some(s) = object(ctx.db, &a, &b, ctx) {
            return vec![o(&s, line)];
        }
        if after_from || a.eq_ignore_ascii_case("dbo") {
            ctx.r.missing.push(format!("{}.{a}.{b}", ctx.db));
        }
        return vec![o(&joined(parts), line)];
    }
    let a = txt(&parts[0]).unwrap_or_default();
    if after_from {
        if let Some(s) = object(ctx.db, "dbo", &a, ctx) {
            return vec![o(&s, line)];
        }
        ctx.r.missing.push(format!("{}.dbo.{a}", ctx.db));
    }
    vec![o(&joined(parts), line)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Loc;
    use crate::parse::{ViewDef, parse_files};
    use crate::source::SourceFile;

    fn view(sql: &str) -> ViewDef {
        let p = parse_files(&[SourceFile {
            path: "v.sql".into(),
            text: sql.into(),
            encoding: "UTF-8",
        }]);
        assert!(p.messages.is_empty(), "{:?}", p.messages);
        p.views[0].clone()
    }

    fn cat() -> Catalog {
        let mut c = Catalog::default();
        c.insert(
            "Db1",
            "dbo",
            "T",
            Target {
                database: "MG_Db1".into(),
                name: "T".into(),
                is_view: false,
            },
        );
        c.insert(
            "Db2",
            "dbo",
            "V2",
            Target {
                database: "MG_Db2".into(),
                name: "V2".into(),
                is_view: true,
            },
        );
        c
    }

    fn run(sql: &str) -> ViewRules {
        let v = view(sql);
        translate_view(&v, "MG_Db1", &v.name, &cat(), &Config::default())
    }

    #[test]
    fn namen_hints_alias() {
        let r = run(
            "USE Db1\nGO\nCREATE OR ALTER VIEW [dbo].[V] AS SELECT [X] = [r].[A], [r].[Date], ISNULL([r].[B], 0) AS B \
             FROM [Db1].[dbo].[T] AS [r] WITH (NOLOCK) JOIN [Db2].[dbo].[V2] v ON v.A = r.A WHERE r.C <> 1\nGO\n",
        );
        assert!(r.missing.is_empty(), "{:?}", r.missing);
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert_eq!(
            r.sql,
            "REPLACE VIEW MG_Db1.V AS SELECT r.A AS X, r.Date_, COALESCE(r.B, 0) AS B FROM MG_Db1.T AS r JOIN MG_Db2.V2 v ON v.A = r.A WHERE r.C <> 1"
        );
        assert_eq!(r.view_refs, vec![("MG_Db2".to_string(), "V2".to_string())]);
    }

    #[test]
    fn funktionen() {
        let r = run(
            "USE Db1\nGO\nCREATE VIEW dbo.V AS SELECT TOP 100 PERCENT IIF(a > 1, 'x', IIF(b = 2, 'y', 'z')) AS k, \
             YEAR(d) AS j, LEN(s) AS l, CAST(c AS varchar(10)) AS c, DATEDIFF(day, d, e) AS t FROM dbo.T ORDER BY k\nGO\n",
        );
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert_eq!(
            r.sql,
            "REPLACE VIEW MG_Db1.V AS SELECT CASE WHEN a > 1 THEN 'x' ELSE CASE WHEN b = 2 THEN 'y' ELSE 'z' END END AS k, \
             EXTRACT(YEAR FROM d) AS j, CHARACTER_LENGTH(TRIM(TRAILING FROM s)) AS l, \
             CAST(c AS VARCHAR(10) CHARACTER SET UNICODE) AS c, (CAST(e AS DATE) - CAST(d AS DATE)) AS t FROM MG_Db1.T"
        );
    }

    #[test]
    fn dateadd_und_convert() {
        let r = run(
            "USE Db1\nGO\nCREATE VIEW dbo.V AS SELECT DATEADD(YEAR, YEAR(b) - YEAR(a), a) AS j, \
             DATEADD(day, -1, [d].[X]) AS t, DATEADD(mm, 2, d.X) AS m, CONVERT(date, [d].[VON], 112) AS v, \
             CONVERT(varchar(10), d.X, 104) AS s, LEFT(d.X, CHARINDEX(',', d.X) - 1) AS l, RIGHT([d].[X], 2) AS r FROM dbo.T d\nGO\n",
        );
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert_eq!(
            r.sql,
            "REPLACE VIEW MG_Db1.V AS SELECT ADD_MONTHS(a, 12 * (EXTRACT(YEAR FROM b) - EXTRACT(YEAR FROM a))) AS j, \
             (d.X + CAST(- 1 AS INTERVAL DAY(4))) AS t, ADD_MONTHS(d.X, 2) AS m, \
             CAST(d.VON AS DATE FORMAT 'YYYYMMDD') AS v, TO_CHAR(d.X, 'DD.MM.YYYY') AS s, LEFT(d.X, POSITION(',' IN d.X) - 1) AS l, RIGHT(d.X, 2) AS r FROM MG_Db1.T d"
        );
        // Stil passt, Typ nicht: LLM
        let r = run(
            "USE Db1\nGO\nCREATE VIEW dbo.V AS SELECT CONVERT(datetime, a, 112) AS v FROM dbo.T\nGO\n",
        );
        assert!(r.llm.iter().any(|x| x.contains("CONVERT")), "{:?}", r.llm);
    }

    #[test]
    fn binary_checksum_als_vergleich() {
        let r = run(
            "USE Db1\nGO\nCREATE VIEW dbo.V AS SELECT a.K FROM dbo.T a JOIN dbo.T n ON n.K = a.K \
             WHERE (BINARY_CHECKSUM([a].[X]) <> \n BINARY_CHECKSUM([n].[X])) OR BINARY_CHECKSUM(a.Y) = BINARY_CHECKSUM(n.Y)\nGO\n",
        );
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert_eq!(
            r.sql,
            "REPLACE VIEW MG_Db1.V AS SELECT a.K FROM MG_Db1.T a JOIN MG_Db1.T n ON n.K = a.K WHERE \
             ((CAST(a.X AS VARCHAR(32000) CASESPECIFIC) <> CAST(n.X AS VARCHAR(32000) CASESPECIFIC) \
             OR (a.X IS NULL AND n.X IS NOT NULL) OR (a.X IS NOT NULL AND n.X IS NULL))\n) \
             OR (CAST(a.Y AS VARCHAR(32000) CASESPECIFIC) = CAST(n.Y AS VARCHAR(32000) CASESPECIFIC) \
             OR (a.Y IS NULL AND n.Y IS NULL))"
        );
        // Mehrere Argumente oder ohne Vergleich: LLM
        let r = run(
            "USE Db1\nGO\nCREATE VIEW dbo.V AS SELECT BINARY_CHECKSUM(a, b) AS c FROM dbo.T\nGO\n",
        );
        assert!(
            r.llm.iter().any(|x| x.contains("BINARY_CHECKSUM")),
            "{:?}",
            r.llm
        );
    }

    #[test]
    fn markiert_fuer_llm_und_fehlende_objekte() {
        let r = run(
            "USE Db1\nGO\nCREATE VIEW dbo.V AS SELECT TOP 5 CONVERT(varchar(30), d, 109) + 'x' AS k FROM Db9.dbo.X ORDER BY k\nGO\n",
        );
        assert!(r.llm.iter().any(|x| x.contains("CONVERT")));
        assert!(r.llm.iter().any(|x| x.contains("TOP")));
        assert!(r.llm.iter().any(|x| x.contains("String")));
        assert_eq!(r.missing, vec!["Db9.dbo.X"]);
        let _ = Loc {
            file: String::new(),
            line: 0,
        };
    }
}
