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
    /// Objekte im Bestand, die es in Teradata so nicht gibt (Table-Functions mit Parametern).
    /// Sie fehlen nicht; der Aufrufer braucht eine andere Lösung.
    ohne_ziel: std::collections::HashSet<(String, String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct Target {
    pub database: String,
    pub name: String,
    pub is_view: bool,
    /// Skalare Function (SQL-UDF); Aufrufe brauchen `EXECUTE FUNCTION`.
    pub is_function: bool,
    /// Spalten mit Text-Typ (Quellname, gross). Bei Views leer: Typen unbekannt.
    pub text_cols: std::collections::HashSet<String>,
    /// Spalten mit Typ DECIMAL, NUMERIC oder MONEY (Quellname, gross), für `/` (U29).
    pub dec_cols: std::collections::HashSet<String>,
}

impl Catalog {
    pub fn insert_ohne_ziel(&mut self, db: &str, schema: &str, name: &str) {
        self.ohne_ziel.insert((
            db.to_uppercase(),
            schema.to_uppercase(),
            name.to_uppercase(),
        ));
    }
    fn ist_ohne_ziel(&self, db: &str, schema: &str, name: &str) -> bool {
        self.ohne_ziel.contains(&(
            db.to_uppercase(),
            schema.to_uppercase(),
            name.to_uppercase(),
        ))
    }
    /// Gibt es im Bestand Objekte aus dieser Datenbank?
    fn kennt_db(&self, db: &str) -> bool {
        self.map.keys().any(|k| k.0.eq_ignore_ascii_case(db))
    }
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
    /// Textspalten eines Objekts setzen; `true`, wenn sich etwas geändert hat.
    pub fn set_text_cols(
        &mut self,
        db: &str,
        schema: &str,
        name: &str,
        cols: std::collections::HashSet<String>,
    ) -> bool {
        let k = (
            db.to_uppercase(),
            schema.to_uppercase(),
            name.to_uppercase(),
        );
        match self.map.get_mut(&k) {
            Some(t) if t.text_cols != cols => {
                t.text_cols = cols;
                true
            }
            _ => false,
        }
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
    /// Aufgerufene Functions im Ziel (Datenbank, Name).
    #[serde(default)]
    pub func_refs: Vec<(String, String)>,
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
    /// Functions im Ziel, die aufgerufen werden (Datenbank, Name).
    pub func_refs: Vec<(String, String)>,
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
    /// Aliase und Tabellen der View (gross) → Objekte, für Spaltentypen bei `+`.
    pub(super) aliases: HashMap<String, Vec<Target>>,
    /// Namen ohne Katalog-Eintrag (gross): CTEs, `inserted`/`deleted` in Triggern.
    pub(super) local: std::collections::HashSet<String>,
    /// Variablen und Parameter mit Typ DECIMAL, NUMERIC oder MONEY (`@NAME` gross), für `/`.
    pub(super) dec_vars: std::collections::HashSet<String>,
}

/// Namen der CTEs: `WITH a [(…)] AS (…), b AS (…)`.
pub(super) fn cte_names(t: &[Token]) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    let mut i = 0;
    while i < t.len() {
        if !(t[i].is_kw("WITH") && t.get(i + 1).is_some_and(|x| x.is_name())) {
            i += 1;
            continue;
        }
        let mut k = i + 1;
        while let Some(n) = t.get(k).filter(|x| x.is_name()) {
            let mut m = k + 1;
            if t.get(m).is_some_and(|x| x.is_sym('(')) {
                m = matching(t, m) + 1;
            }
            if !(t.get(m).is_some_and(|x| x.is_kw("AS"))
                && t.get(m + 1).is_some_and(|x| x.is_sym('(')))
            {
                break;
            }
            out.insert(n.text.to_uppercase());
            let close = matching(t, m + 1);
            if t.get(close + 1).is_some_and(|x| x.is_sym(',')) {
                k = close + 2;
                continue;
            }
            break;
        }
        i = k.max(i + 1);
    }
    out
}

/// Spalten einer View mit Text-Typ (gross), aus der Select-Liste der äusseren Abfrage.
/// Grundlage sind die Textspalten im Katalog; mehrfach aufrufen, bis sich nichts
/// mehr ändert, damit Views auf Views stimmen.
pub fn view_text_cols(
    v: &ViewDef,
    cat: &Catalog,
    cfg: &Config,
) -> std::collections::HashSet<String> {
    let mut ctx = Ctx {
        db: &v.database,
        cat,
        cfg,
        r: ViewRules::default(),
        dec_vars: Default::default(),
        vars: HashMap::new(),
        aliases: HashMap::new(),
        local: Default::default(),
    };
    let toks = strip_hints(&v.body);
    ctx.aliases = aliases(&toks, &ctx);
    ctx.local = cte_names(&toks);
    let toks = alias_eq(toks);
    let mut out = std::collections::HashSet::new();
    // äusseres SELECT (Tiefe 0; CTEs stehen in Klammern)
    let mut d = 0;
    let mut sel = None;
    for (i, x) in toks.iter().enumerate() {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        } else if d == 0 && x.is_kw("SELECT") {
            sel = Some(i);
            break;
        }
    }
    let Some(s) = sel else {
        return out;
    };
    let mut d = 0;
    let mut end = toks.len();
    for (i, x) in toks.iter().enumerate().skip(s + 1) {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        } else if d == 0 && (x.is_kw("FROM") || x.is_kw("UNION") || x.is_kw("INTO")) {
            end = i;
            break;
        }
    }
    let mut list = &toks[s + 1..end];
    if list
        .first()
        .is_some_and(|x| x.is_kw("DISTINCT") || x.is_kw("ALL"))
    {
        list = &list[1..];
    }
    if list.first().is_some_and(|x| x.is_kw("TOP")) {
        // TOP n [PERCENT] oder TOP (n)
        let mut k = 2;
        if list.get(1).is_some_and(|x| x.is_sym('(')) {
            k = matching(list, 1) + 1;
        }
        if list.get(k).is_some_and(|x| x.is_kw("PERCENT")) {
            k += 1;
        }
        list = &list[k.min(list.len())..];
    }
    for (pos, item) in split_args(list).into_iter().enumerate() {
        if item.is_empty() {
            continue;
        }
        let n = item.len();
        // `*` und `a.*`: alle Textspalten der Quelle(n)
        if item[n - 1].is_sym('*') {
            let ts: Vec<&Target> = if n >= 3 {
                ctx.aliases
                    .get(&item[n - 3].text.to_uppercase())
                    .map(|v| v.iter().collect())
                    .unwrap_or_default()
            } else {
                ctx.aliases.values().flatten().collect()
            };
            for t in ts {
                out.extend(t.text_cols.iter().cloned());
            }
            continue;
        }
        // Name: `… AS x`, `… x` oder letzter Teil von `a.x`
        let (name, expr) = if n >= 2 && item[n - 2].is_kw("AS") {
            (item[n - 1].text.clone(), &item[..n - 2])
        } else if n >= 2
            && item[n - 1].is_name()
            && !item[n - 2].is_sym('.')
            && !is_plain_keyword(&item[n - 1])
        {
            (item[n - 1].text.clone(), &item[..n - 1])
        } else {
            (item[n - 1].text.clone(), item)
        };
        let name = v.columns.get(pos).cloned().unwrap_or(name);
        if expr_is_text(expr, &ctx) {
            out.insert(name.to_uppercase());
        }
    }
    out
}

/// Ausdruck liefert Text: ein Operand der obersten Ebene ist Text, oder CASE mit Text.
fn expr_is_text(e: &[Token], ctx: &Ctx) -> bool {
    if e.is_empty() {
        return false;
    }
    right_is_text(e, 0, ctx)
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
        dec_vars: Default::default(),
        vars: HashMap::new(),
        aliases: HashMap::new(),
        local: Default::default(),
    };
    let toks = strip_hints(&v.body);
    ctx.aliases = aliases(&toks, &ctx);
    ctx.local = cte_names(&toks);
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
    ctx.r.func_refs.sort();
    ctx.r.func_refs.dedup();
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
        // NEXT VALUE FOR sequence: Teradata kennt keine Sequences
        if x.is_kw("NEXT")
            && t.get(i + 1).is_some_and(|n| n.is_kw("VALUE"))
            && t.get(i + 2).is_some_and(|n| n.is_kw("FOR"))
        {
            ctx.r.llm.push("NEXT VALUE FOR (Sequence)".into());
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
            // U9: fehlende Function mit Ersatz-Ausdruck (`[missing.…] sql`)
            if let Some(tpl) = missing_sql(&parts, ctx)
                && t.get(j + 1).is_some_and(|x| x.is_sym('('))
            {
                let close = matching(t, j + 1);
                let inner = &t[j + 2..close.max(j + 2)];
                let args = if inner.is_empty() {
                    vec![]
                } else {
                    split_args(inner)
                };
                let mut s = tpl;
                for (k, a) in args.iter().enumerate().rev() {
                    let v = render(&rw(a, ctx));
                    s = s.replace(&format!("{{{}}}", k + 1), &format!("({v})"));
                }
                out.push(o(&s, line));
                i = close + 1;
                continue;
            }
            out.extend(name_parts(&parts, after_from, line, ctx));
            i = j + 1;
            // `FROM dbo.f()`: Table-Function ohne Parameter, im Ziel eine View
            if after_from
                && t.get(i).is_some_and(|x| x.is_sym('('))
                && t.get(i + 1).is_some_and(|x| x.is_sym(')'))
            {
                i += 2;
            }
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
                // Beide Seiten sicher Text: `||`. Nur eine Seite Text: MS SQL wandelt den
                // Text je nach Typ der anderen Seite in eine Zahl um ('5' + 3 = 8); das LLM.
                let l = i > 0 && left_is_text(t, i - 1, ctx);
                let r = right_is_text(t, i + 1, ctx);
                if l && r {
                    out.push(o("||", line));
                } else {
                    if l || r {
                        ctx.r.llm.push("String-Verkettung mit +".into());
                    }
                    out.push(o("+", line));
                }
            }
            TokKind::Sym if x.text == "/" => {
                // U29: MS SQL rechnet bei DECIMAL mit mindestens 6 Nachkommastellen,
                // Teradata nur mit denen der Operanden (7.7 / 100 = 0.1). Der Dividend
                // bekommt darum `* 1.000000`; das ändert den Wert nicht, nur die Stellen.
                let l = i > 0 && left_is_dec(t, i - 1, ctx);
                let r = right_is_dec(t, i + 1, ctx);
                if l || r {
                    out.push(o("* 1.000000", line));
                }
                out.push(o("/", line));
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

/// Aliase der View: `FROM`/`JOIN` name [AS] alias, auch `FROM a x, b y`.
/// Jeder Alias und jeder Objektname zeigt auf die Objekte, die er meinen kann.
fn aliases(t: &[Token], ctx: &Ctx) -> HashMap<String, Vec<Target>> {
    let mut m: HashMap<String, Vec<Target>> = HashMap::new();
    let mut i = 0;
    while i < t.len() {
        if !(t[i].is_kw("FROM") || t[i].is_kw("JOIN")) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        loop {
            // Name: Teile, getrennt durch Punkte (`a..b` = leeres Schema)
            let mut parts: Vec<String> = Vec::new();
            loop {
                match t.get(j) {
                    Some(x) if x.is_name() => {
                        parts.push(x.text.clone());
                        j += 1;
                    }
                    // `a..b`: leeres Schema
                    Some(x) if x.is_sym('.') && !parts.is_empty() => parts.push(String::new()),
                    _ => break,
                }
                if t.get(j).is_some_and(|d| d.is_sym('.')) {
                    j += 1;
                    continue;
                }
                break;
            }
            if parts.is_empty() {
                break;
            }
            let n = parts.len();
            let or = |s: &str, d: &str| {
                if s.is_empty() {
                    d.to_owned()
                } else {
                    s.to_owned()
                }
            };
            let (db, sch, obj) = match n {
                1 => (ctx.db.to_owned(), "dbo".to_owned(), parts[0].clone()),
                2 => (ctx.db.to_owned(), or(&parts[0], "dbo"), parts[1].clone()),
                _ => (
                    or(&parts[n - 3], ctx.db),
                    or(&parts[n - 2], "dbo"),
                    parts[n - 1].clone(),
                ),
            };
            let target = ctx.cat.get(&db, &sch, &obj).cloned();
            if t.get(j).is_some_and(|x| x.is_kw("AS")) {
                j += 1;
            }
            let alias = t
                .get(j)
                .filter(|x| x.is_name() && !(x.kind == TokKind::Word && is_plain_keyword(x)))
                .filter(|x| !is_join_word(x));
            if let Some(tg) = target {
                m.entry(obj.to_uppercase()).or_default().push(tg.clone());
                if let Some(a) = alias {
                    m.entry(a.text.to_uppercase()).or_default().push(tg);
                }
            }
            if alias.is_some() {
                j += 1;
            }
            // `FROM a x, b y`
            if t.get(j).is_some_and(|x| x.is_sym(',')) && t.get(j + 1).is_some_and(|x| x.is_name())
            {
                j += 1;
                continue;
            }
            break;
        }
        i = j.max(i + 1);
    }
    m
}

/// Wörter nach einem Tabellennamen, die kein Alias sind.
fn is_join_word(x: &Token) -> bool {
    [
        "LEFT",
        "RIGHT",
        "INNER",
        "OUTER",
        "FULL",
        "CROSS",
        "JOIN",
        "WITH",
        "GROUP",
        "ORDER",
        "UNION",
        "HAVING",
        "OPTION",
        "PIVOT",
        "UNPIVOT",
        "EXCEPT",
        "INTERSECT",
    ]
    .iter()
    .any(|k| x.is_kw(k))
}

/// Spalte (ein- oder mehrteilig, letzter Teil = Spalte) hat Text-Typ.
/// Ohne Alias: in irgendeiner Tabelle der View. Unbekannt heisst: kein Text.
fn column_is_text(parts: &[&Token], ctx: &Ctx) -> bool {
    let Some(c) = parts.last() else {
        return false;
    };
    let c = c.text.to_uppercase();
    if parts.len() >= 2 {
        let a = parts[parts.len() - 2].text.to_uppercase();
        return ctx
            .aliases
            .get(&a)
            .is_some_and(|ts| ts.iter().any(|t| t.text_cols.contains(&c)));
    }
    ctx.aliases
        .values()
        .flatten()
        .any(|t| t.text_cols.contains(&c))
}

/// Funktion liefert Text.
fn function_is_text(f: &Token, inner: &[Token], ctx: &Ctx) -> bool {
    const TEXT: [&str; 22] = [
        "LTRIM",
        "RTRIM",
        "TRIM",
        "UPPER",
        "LOWER",
        "SUBSTRING",
        "LEFT",
        "RIGHT",
        "REPLACE",
        "STR",
        "CHAR",
        "NCHAR",
        "SPACE",
        "REPLICATE",
        "CONCAT",
        "FORMAT",
        "QUOTENAME",
        "STUFF",
        "REVERSE",
        "DATENAME",
        "CONCAT_WS",
        "STRING_AGG",
    ];
    const TEXT_TYPES: [&str; 6] = ["CHAR", "VARCHAR", "NCHAR", "NVARCHAR", "TEXT", "NTEXT"];
    let u = f.text.to_uppercase();
    if TEXT.contains(&u.as_str()) {
        return true;
    }
    let is_text_type = |x: Option<&Token>| x.is_some_and(|x| TEXT_TYPES.iter().any(|k| x.is_kw(k)));
    match u.as_str() {
        "CAST" | "TRY_CAST" => {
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
            as_pos.is_some_and(|k| is_text_type(inner.get(k + 1)))
        }
        "CONVERT" | "TRY_CONVERT" => is_text_type(inner.first()),
        "ISNULL" | "COALESCE" | "NULLIF" | "IIF" => {
            let a = split_args(inner);
            let a = if u == "IIF" {
                &a[1.min(a.len())..]
            } else {
                &a[..]
            };
            a.iter().any(|x| !x.is_empty() && right_is_text(x, 0, ctx))
        }
        _ => false,
    }
}

/// Operand rechts von `+` (ab Position k) ist Text.
fn right_is_text(t: &[Token], k: usize, ctx: &Ctx) -> bool {
    let Some(x) = t.get(k) else {
        return false;
    };
    if x.kind == TokKind::Str {
        return true;
    }
    if x.is_kw("CASE") {
        // bis zum passenden END: ein THEN- oder ELSE-Zweig ist Text
        let mut d = 0;
        for j in k..t.len() {
            if t[j].is_kw("CASE") {
                d += 1;
            } else if t[j].is_kw("END") {
                d -= 1;
                if d == 0 {
                    break;
                }
            } else if d == 1
                && (t[j].is_kw("THEN") || t[j].is_kw("ELSE"))
                && right_is_text(t, j + 1, ctx)
            {
                return true;
            }
        }
        return false;
    }
    if x.is_sym('(') {
        let close = matching(t, k);
        let inner = &t[k + 1..close.max(k + 1)];
        return !inner.is_empty() && right_is_text(inner, 0, ctx);
    }
    if x.kind == TokKind::Word && t.get(k + 1).is_some_and(|n| n.is_sym('(')) {
        let close = matching(t, k + 1);
        return function_is_text(x, &t[k + 2..close.max(k + 2)], ctx);
    }
    if x.is_name() {
        let mut parts = vec![x];
        let mut j = k;
        while t.get(j + 1).is_some_and(|d| d.is_sym('.'))
            && t.get(j + 2).is_some_and(|n| n.is_name())
        {
            parts.push(&t[j + 2]);
            j += 2;
        }
        return column_is_text(&parts, ctx);
    }
    false
}

/// Operand links von `+` (endet an Position k) ist Text.
fn left_is_text(t: &[Token], k: usize, ctx: &Ctx) -> bool {
    let x = &t[k];
    if x.kind == TokKind::Str {
        return true;
    }
    if x.is_kw("END") {
        // passendes CASE rückwärts suchen, dann wie rechts
        let mut d = 0;
        for j in (0..=k).rev() {
            if t[j].is_kw("END") {
                d += 1;
            } else if t[j].is_kw("CASE") {
                d -= 1;
                if d == 0 {
                    return right_is_text(t, j, ctx);
                }
            }
        }
        return false;
    }
    if x.is_sym(')') {
        // passende Klammer rückwärts suchen
        let mut d = 0;
        let mut open = None;
        for j in (0..=k).rev() {
            if t[j].is_sym(')') {
                d += 1;
            } else if t[j].is_sym('(') {
                d -= 1;
                if d == 0 {
                    open = Some(j);
                    break;
                }
            }
        }
        let Some(o) = open else {
            return false;
        };
        let inner = &t[o + 1..k];
        if o > 0 && t[o - 1].kind == TokKind::Word && !is_keyword_paren(&t[o - 1]) {
            return function_is_text(&t[o - 1], inner, ctx);
        }
        return !inner.is_empty() && right_is_text(inner, 0, ctx);
    }
    if x.is_name() {
        let mut parts = vec![x];
        let mut j = k;
        while j >= 2 && t[j - 1].is_sym('.') && t[j - 2].is_name() {
            parts.insert(0, &t[j - 2]);
            j -= 2;
        }
        return column_is_text(&parts, ctx);
    }
    false
}

/// Typname ist DECIMAL, NUMERIC oder MONEY (MS SQL).
pub fn is_dec_type(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "decimal" | "numeric" | "dec" | "money" | "smallmoney"
    )
}

/// Spalte (letzter Teil) hat Typ DECIMAL; wie `column_is_text`.
fn column_is_dec(parts: &[&Token], ctx: &Ctx) -> bool {
    let Some(c) = parts.last() else {
        return false;
    };
    if parts.len() == 1 && ctx.dec_vars.contains(&c.text.to_uppercase()) {
        return true;
    }
    let c = c.text.to_uppercase();
    if parts.len() >= 2 {
        let a = parts[parts.len() - 2].text.to_uppercase();
        return ctx
            .aliases
            .get(&a)
            .is_some_and(|ts| ts.iter().any(|t| t.dec_cols.contains(&c)));
    }
    ctx.aliases
        .values()
        .flatten()
        .any(|t| t.dec_cols.contains(&c))
}

/// Ausdruck (ganz) hat Typ DECIMAL: ein Operand auf oberster Ebene ist DECIMAL.
/// Ganzzahl mit DECIMAL ergibt in MS SQL DECIMAL.
fn expr_is_dec(e: &[Token], ctx: &Ctx) -> bool {
    let mut d = 0;
    let mut case = 0;
    for (k, x) in e.iter().enumerate() {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        } else if x.is_kw("CASE") {
            case += 1;
        } else if x.is_kw("END") {
            case -= 1;
        }
        let start = k == 0
            || (d == 0
                && case == 0
                && e[k - 1].kind == TokKind::Sym
                && matches!(e[k - 1].text.as_str(), "+" | "-" | "*" | "/" | "%"));
        if start && right_is_dec(e, k, ctx) {
            return true;
        }
    }
    false
}

/// Funktion liefert DECIMAL.
fn function_is_dec(f: &Token, inner: &[Token], ctx: &Ctx) -> bool {
    let u = f.text.to_uppercase();
    let is_dec = |x: Option<&Token>| x.is_some_and(|x| is_dec_type(&x.text));
    let a = split_args(inner);
    match u.as_str() {
        "CAST" | "TRY_CAST" => {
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
            as_pos.is_some_and(|k| is_dec(inner.get(k + 1)))
        }
        "CONVERT" | "TRY_CONVERT" => is_dec(inner.first()),
        // Typ des (ersten) Arguments
        "ROUND" | "ABS" | "FLOOR" | "CEILING" | "SUM" | "MIN" | "MAX" | "SIGN" => a
            .first()
            .is_some_and(|x| !x.is_empty() && expr_is_dec(x, ctx)),
        "ISNULL" | "COALESCE" | "NULLIF" => a.iter().any(|x| !x.is_empty() && expr_is_dec(x, ctx)),
        "IIF" => a
            .iter()
            .skip(1)
            .any(|x| !x.is_empty() && expr_is_dec(x, ctx)),
        _ => false,
    }
}

/// Operand rechts von `/` (ab Position k) hat Typ DECIMAL.
fn right_is_dec(t: &[Token], k: usize, ctx: &Ctx) -> bool {
    let Some(x) = t.get(k) else {
        return false;
    };
    // Vorzeichen überspringen
    if x.is_sym('-') || x.is_sym('+') {
        return right_is_dec(t, k + 1, ctx);
    }
    if x.kind == TokKind::Num {
        return x.text.contains('.') && !x.text.to_ascii_lowercase().contains('e');
    }
    if x.is_kw("CASE") {
        let mut d = 0;
        for j in k..t.len() {
            if t[j].is_kw("CASE") {
                d += 1;
            } else if t[j].is_kw("END") {
                d -= 1;
                if d == 0 {
                    break;
                }
            } else if d == 1 && (t[j].is_kw("THEN") || t[j].is_kw("ELSE")) {
                // Zweig bis zum nächsten WHEN/ELSE/END derselben Tiefe
                let mut e = j + 1;
                let mut dd = 0;
                while e < t.len() {
                    if t[e].is_kw("CASE") {
                        dd += 1;
                    } else if t[e].is_kw("END") {
                        if dd == 0 {
                            break;
                        }
                        dd -= 1;
                    } else if dd == 0 && (t[e].is_kw("WHEN") || t[e].is_kw("ELSE")) {
                        break;
                    }
                    e += 1;
                }
                if expr_is_dec(&t[j + 1..e], ctx) {
                    return true;
                }
            }
        }
        return false;
    }
    if x.is_sym('(') {
        let close = matching(t, k);
        let inner = &t[k + 1..close.max(k + 1)];
        return !inner.is_empty() && expr_is_dec(inner, ctx);
    }
    if x.kind == TokKind::Word && t.get(k + 1).is_some_and(|n| n.is_sym('(')) {
        let close = matching(t, k + 1);
        return function_is_dec(x, &t[k + 2..close.max(k + 2)], ctx);
    }
    if x.is_name() || x.text.starts_with('@') {
        let mut parts = vec![x];
        let mut j = k;
        while t.get(j + 1).is_some_and(|d| d.is_sym('.'))
            && t.get(j + 2).is_some_and(|n| n.is_name())
        {
            parts.push(&t[j + 2]);
            j += 2;
        }
        return column_is_dec(&parts, ctx);
    }
    false
}

/// Operand links von `/` (endet an Position k) hat Typ DECIMAL.
fn left_is_dec(t: &[Token], k: usize, ctx: &Ctx) -> bool {
    let x = &t[k];
    if x.kind == TokKind::Num {
        return right_is_dec(t, k, ctx);
    }
    if x.is_kw("END") {
        let mut d = 0;
        for j in (0..=k).rev() {
            if t[j].is_kw("END") {
                d += 1;
            } else if t[j].is_kw("CASE") {
                d -= 1;
                if d == 0 {
                    return right_is_dec(t, j, ctx);
                }
            }
        }
        return false;
    }
    if x.is_sym(')') {
        let mut d = 0;
        let mut open = None;
        for j in (0..=k).rev() {
            if t[j].is_sym(')') {
                d += 1;
            } else if t[j].is_sym('(') {
                d -= 1;
                if d == 0 {
                    open = Some(j);
                    break;
                }
            }
        }
        let Some(o) = open else {
            return false;
        };
        let inner = &t[o + 1..k];
        if o > 0 && t[o - 1].kind == TokKind::Word && !is_keyword_paren(&t[o - 1]) {
            return function_is_dec(&t[o - 1], inner, ctx);
        }
        return !inner.is_empty() && expr_is_dec(inner, ctx);
    }
    if x.is_name() || x.text.starts_with('@') {
        let mut parts = vec![x];
        let mut j = k;
        while j >= 2 && t[j - 1].is_sym('.') && t[j - 2].is_name() {
            parts.insert(0, &t[j - 2]);
            j -= 2;
        }
        return column_is_dec(&parts, ctx);
    }
    false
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

/// Ersatz-Ausdruck für eine fehlende Function, falls das Objekt nicht im Katalog ist.
fn missing_sql(parts: &[Option<&Token>], ctx: &Ctx) -> Option<String> {
    let txt = |p: &Option<&Token>| p.map(name_of);
    let n = parts.len();
    let (db, sch, obj) = match n {
        0 => return None,
        1 => (ctx.db.to_owned(), "dbo".to_owned(), txt(&parts[0])?),
        2 => (ctx.db.to_owned(), txt(&parts[0])?, txt(&parts[1])?),
        _ => (
            txt(&parts[n - 3]).unwrap_or_else(|| ctx.db.to_owned()),
            txt(&parts[n - 2]).unwrap_or_else(|| "dbo".into()),
            txt(&parts[n - 1])?,
        ),
    };
    if ctx.cat.get(&db, &sch, &obj).is_some() {
        return None;
    }
    super::book::active()
        .missing_rule(&db, &sch, &obj)?
        .sql
        .clone()
}

/// Methoden von `geography`, `geometry`, `xml` und `hierarchyid`: `alias.spalte.Methode`.
const METHODEN: [&str; 24] = [
    "Lat",
    "Long",
    "STX",
    "STY",
    "STAsText",
    "STAsBinary",
    "STArea",
    "STBuffer",
    "STDistance",
    "STGeometryType",
    "STIntersects",
    "STContains",
    "STLength",
    "STSrid",
    "ToString",
    "value",
    "query",
    "nodes",
    "exist",
    "modify",
    "GetLevel",
    "GetAncestor",
    "IsDescendantOf",
    "GetDescendant",
];

/// Ist das der Name einer Methode eines CLR- oder XML-Typs?
pub(crate) fn ist_methode(name: &str) -> bool {
    METHODEN.iter().any(|m| name.eq_ignore_ascii_case(m))
}

/// Ein Name an der Stelle eines Objekts, der nicht im Katalog steht: fehlt das Objekt im
/// Export, oder kann man es gar nicht nachliefern? Dann ist es ein Fall fürs LLM.
fn nicht_gefunden(db: &str, schema: &str, obj: &str, ctx: &mut Ctx) {
    let grund = if obj.starts_with('#') {
        format!("{obj} (Variable oder temporäre Tabelle)")
    } else if schema.eq_ignore_ascii_case("sys")
        || schema.eq_ignore_ascii_case("INFORMATION_SCHEMA")
    {
        format!("Systemtabelle {schema}.{obj} (in Teradata: Views in DBC)")
    } else if ctx.cat.ist_ohne_ziel(db, schema, obj) {
        format!(
            "Table-Function {schema}.{obj} mit Parametern: Teradata kennt keine, Abfrage hier einsetzen"
        )
    } else {
        ctx.r.missing.push(format!("{db}.{schema}.{obj}"));
        return;
    };
    ctx.r.llm.push(grund);
}

fn name_parts(parts: &[Option<&Token>], after_from: bool, line: u32, ctx: &mut Ctx) -> Vec<O> {
    let txt = |p: &Option<&Token>| p.map(name_of);
    let n = parts.len();
    let object = |db: &str, schema: &str, obj: &str, ctx: &mut Ctx| -> Option<String> {
        let t = match ctx.cat.get(db, schema, obj) {
            Some(t) => t.clone(),
            // U9: Ersatz aus den Regeln (`[missing.…] target`)
            None => {
                let r = super::book::active().missing_rule(db, schema, obj)?;
                let tg: Vec<&str> = r.target.as_deref()?.split('.').collect();
                let (d, s, o) = match tg.as_slice() {
                    [d, s, o] => (*d, *s, *o),
                    [s, o] => (db, *s, *o),
                    _ => return None,
                };
                ctx.cat.get(d, s, o)?.clone()
            }
        };
        if t.is_view {
            ctx.r.view_refs.push((t.database.clone(), t.name.clone()));
        } else if t.is_function {
            ctx.r.func_refs.push((t.database.clone(), t.name.clone()));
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
        if !after_from && n == 3 {
            // schema.tabelle.spalte
            if let (Some(a), Some(b)) = (txt(&parts[0]), txt(&parts[1]))
                && let Some(s) = object(ctx.db, &a, &b, ctx)
            {
                return vec![o(
                    &format!("{s}.{}", parts[2].map(col).unwrap_or_default()),
                    line,
                )];
            }
            // alias.spalte.Methode
            if ist_methode(&obj) && !ctx.cat.kennt_db(&db) {
                ctx.r
                    .llm
                    .push(format!("Methode .{obj} (geography, geometry oder xml)"));
                return vec![o(&joined(parts), line)];
            }
        }
        nicht_gefunden(&db, &sch, &obj, ctx);
        return vec![o(&joined(parts), line)];
    }
    if n == 2 {
        let a = txt(&parts[0]).unwrap_or_default();
        let b = txt(&parts[1]).unwrap_or_default();
        if let Some(s) = object(ctx.db, &a, &b, ctx) {
            return vec![o(&s, line)];
        }
        if after_from || a.eq_ignore_ascii_case("dbo") {
            nicht_gefunden(ctx.db, &a, &b, ctx);
        }
        return vec![o(&joined(parts), line)];
    }
    let a = txt(&parts[0]).unwrap_or_default();
    if ctx.local.contains(&a.to_uppercase()) {
        return vec![o(&joined(parts), line)];
    }
    if after_from {
        if let Some(s) = object(ctx.db, "dbo", &a, ctx) {
            return vec![o(&s, line)];
        }
        nicht_gefunden(ctx.db, "dbo", &a, ctx);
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
                is_function: false,
                text_cols: ["S", "X"].iter().map(|x| x.to_string()).collect(),
                dec_cols: ["N"].iter().map(|x| x.to_string()).collect(),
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
                ..Default::default()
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
    fn dezimal_division() {
        // U29: DECIMAL-Literal, DECIMAL-Spalte, CAST nach DECIMAL; Ganzzahlen bleiben
        let r = run(
            "USE Db1\nGO\nCREATE VIEW dbo.V AS SELECT ROUND(10.77 / (1 + 7.7 / 100), 2) AS a, \
             t.N / 3 AS b, CAST(t.K AS decimal(10,0)) / 2 AS c, t.K / 2 AS d, t.S / t.K AS e, \
             (CASE WHEN t.K = 1 THEN 0.5 ELSE 1 END) / t.K AS f FROM dbo.T t\nGO\n",
        );
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert_eq!(
            r.sql,
            "REPLACE VIEW MG_Db1.V AS SELECT ROUND(10.77 * 1.000000 / (1 + 7.7 * 1.000000 / 100), 2) AS a, \
             t.N * 1.000000 / 3 AS b, CAST(t.K AS DECIMAL(10,0)) * 1.000000 / 2 AS c, t.K / 2 AS d, t.S / t.K AS e, \
             (CASE WHEN t.K = 1 THEN 0.5 ELSE 1 END) * 1.000000 / t.K AS f FROM MG_Db1.T t"
        );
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
    fn plus_mit_textspalten() {
        let llm = |sel: &str| {
            let r = run(&format!("USE Db1\nGO\nCREATE VIEW dbo.V AS {sel}\nGO\n"));
            r.llm.iter().any(|x| x.contains("String-Verkettung"))
        };
        // Text: Spalte über Alias, ohne Alias, Funktion, CAST, ISNULL, Klammer
        assert!(llm("SELECT r.S + r.N AS k FROM dbo.T AS r"));
        assert!(llm("SELECT N + S AS k FROM dbo.T"));
        assert!(llm("SELECT [r].[N] + [r].[X] AS k FROM [dbo].[T] [r]"));
        assert!(llm("SELECT RTRIM(r.N) + r.N AS k FROM dbo.T r"));
        assert!(llm(
            "SELECT r.N + CAST(r.N AS varchar(5)) AS k FROM dbo.T r"
        ));
        assert!(llm("SELECT ISNULL(r.S, r.N) + r.N AS k FROM dbo.T r"));
        assert!(llm("SELECT (r.S) + r.N AS k FROM dbo.T r"));
        assert!(llm("SELECT '5' + 3 AS k FROM dbo.T r"));
        assert!(llm("SELECT a.N + b.S AS k FROM dbo.T a, dbo.T b"));
        // Kein Text: Zahlen, Datum, unbekannte Typen einer View
        assert!(!llm("SELECT r.N + r.M + 1 AS k FROM dbo.T r"));
        assert!(!llm("SELECT CAST(r.S AS int) + 1 AS k FROM dbo.T r"));
        assert!(!llm("SELECT v.S + v.N AS k FROM Db2.dbo.V2 v"));
        assert!(llm(
            "SELECT CASE WHEN r.N = 1 THEN r.S END + r.N AS k FROM dbo.T r"
        ));
        // Beide Seiten Text: Regel mit ||
        let r = run(
            "USE Db1\nGO\nCREATE VIEW dbo.V AS SELECT 'a' + char(39) + r.S + CAST(r.N AS varchar(5)) AS k FROM dbo.T r\nGO\n",
        );
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert!(
            r.sql.contains(
                "'a' || TRANSLATE(CHR(39) USING LATIN_TO_UNICODE) || r.S || CAST(r.N AS VARCHAR(5) CHARACTER SET UNICODE) AS k"
            ),
            "{}",
            r.sql
        );
    }

    #[test]
    fn textspalten_einer_view() {
        let v = view(
            "USE Db1\nGO\nCREATE VIEW dbo.W AS SELECT TOP 10 r.S, r.N AS Zahl, Name = LTRIM(r.N), \
             CASE WHEN r.N = 1 THEN r.X ELSE NULL END AS Fall, r.N + 1 AS Plus, q.* FROM dbo.T r JOIN dbo.T q ON 1 = 1\nGO\n",
        );
        let mut c: Vec<String> = view_text_cols(&v, &cat(), &Config::default())
            .into_iter()
            .collect();
        c.sort();
        assert_eq!(c, vec!["FALL", "NAME", "S", "X"]);
    }

    #[test]
    fn str_isnumeric_isdate() {
        let r = run(
            "USE Db1\nGO\nCREATE VIEW dbo.V AS SELECT RIGHT(STR(t.N), 2) AS j, ISNUMERIC(t.S) AS n, ISDATE(t.S) AS d FROM dbo.T t\nGO\n",
        );
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert!(r.sql.contains("RIGHT(LPAD(TRIM(CAST(CAST(ROUND(t.N, 0) AS DECIMAL(38,0) FORMAT '-(37)9') AS VARCHAR(40))), 10), 2) AS j"), "{}", r.sql);
        assert!(r.sql.contains("CASE WHEN TRIM(t.S) <> '' AND TRYCAST(t.S AS FLOAT) IS NOT NULL THEN 1 ELSE 0 END AS n"), "{}", r.sql);
        assert!(
            r.sql
                .contains("WHEN CHARACTER_LENGTH(TRIM(t.S)) = 8 THEN SUBSTR(TRIM(t.S), 1, 4)"),
            "{}",
            r.sql
        );
        let r = run(
            "USE Db1\nGO\nCREATE VIEW dbo.V AS SELECT DATEFROMPARTS(2000 + YEAR(t.D), MONTH(t.D), 1) AS d FROM dbo.T t\nGO\n",
        );
        assert!(r.llm.is_empty(), "{:?}", r.llm);
        assert!(r.sql.contains("CAST(((2000 + EXTRACT(YEAR FROM t.D)) - 1900) * 10000 + (EXTRACT(MONTH FROM t.D)) * 100 + (1) AS DATE) AS d"), "{}", r.sql);
        // STR mit Länge: LLM
        let r = run("USE Db1\nGO\nCREATE VIEW dbo.V AS SELECT STR(t.N, 5) AS j FROM dbo.T t\nGO\n");
        assert!(r.llm.iter().any(|x| x.contains("STR")), "{:?}", r.llm);
    }

    #[test]
    fn markiert_fuer_llm_und_fehlende_objekte() {
        let r = run(
            "USE Db1\nGO\nCREATE VIEW dbo.V AS SELECT TOP 5 CONVERT(varchar(30), d, 109) AS j, d + 'x' AS k FROM Db9.dbo.X ORDER BY k\nGO\n",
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
