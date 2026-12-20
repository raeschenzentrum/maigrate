//! Übersetzung von Datenbanken und Tabellen nach Teradata (regelbasiert).

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use super::extras::{Extra, comment_text, object_name, translate_check};
use super::names::{check_length, ident, target_name};
use super::types::{TdType, map_type};
use crate::config::Config;
use crate::model::*;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Ok,
    Warnung,
    /// Braucht einen Menschen, wird nicht eingespielt.
    Manuell,
}

#[derive(Debug, Clone, Serialize)]
pub struct Rename {
    pub kind: &'static str,
    /// Tabelle bzw. Datenbank, zu der der Name gehört (Quellname).
    pub scope: String,
    pub source: String,
    pub target: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TargetDatabase {
    pub source: String,
    pub schema: String,
    pub name: String,
    pub ddl: String,
    pub messages: Vec<Message>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TargetTable {
    pub source_database: String,
    pub source_schema: String,
    pub source_name: String,
    pub database: String,
    pub name: String,
    pub loc: Loc,
    /// Herkunft des Ziel-SQL: in Stufe 1 immer `regel`.
    pub origin: &'static str,
    pub status: Status,
    /// Beschreibung des gewählten Primary Index.
    pub primary_index: String,
    /// Vollständige DDL für die Datei, mit Kommentar zur Quelle.
    pub ddl: String,
    /// DDL ab der Spaltenliste, für [`TargetTable::create_sql`].
    pub body: String,
    /// Quelltext der MS-SQL-Datei mit dem `CREATE TABLE` (für die Gegenüberstellung).
    pub source_sql: String,
    /// Spalten in der Zieltabelle (Zielnamen).
    pub columns: Vec<String>,
    /// Quellspalte (gross) → Zielspalte.
    pub column_map: BTreeMap<String, String>,
    /// Indizes, Constraints, Kommentare und Foreign Keys nach dem `CREATE TABLE`.
    pub extras: Vec<Extra>,
    pub messages: Vec<Message>,
    /// Teile der Quelltabelle, die nicht umgesetzt sind, mit Grund.
    pub deferred: Vec<String>,
    /// Foreign Keys der Quelle; die Pipeline löst sie auf, wenn alle Tabellen bekannt sind.
    #[serde(skip)]
    pub source_fks: Vec<ForeignKey>,
    /// Spalten des Primary Keys der Quelle.
    #[serde(skip)]
    pub source_pk: Vec<String>,
}

impl TargetTable {
    /// `CREATE TABLE` ohne Kommentar, für eine beliebige Datenbank und einen beliebigen Namen.
    pub fn create_sql(&self, database: &str, name: &str) -> String {
        format!(
            "CREATE MULTISET TABLE {}.{}\n{}",
            ident(database),
            ident(name),
            self.body
        )
    }
}

/// Name der Ziel-Datenbank vor den Namensregeln: `dbo` fällt weg, sonst `{db}_{schema}`.
pub fn database_base_name(db: &str, schema: &str) -> String {
    if schema.eq_ignore_ascii_case("dbo") {
        db.to_owned()
    } else {
        format!("{db}_{schema}")
    }
}

pub fn translate_database(
    db: &str,
    schema: &str,
    cfg: &Config,
    renames: &mut Vec<Rename>,
) -> TargetDatabase {
    let base = format!(
        "{}{}",
        cfg.target.database_prefix,
        database_base_name(db, schema)
    );
    let (name, why) = target_name(&base);
    let mut messages = Vec::new();
    if let Some(r) = why {
        renames.push(Rename {
            kind: "Datenbank",
            scope: String::new(),
            source: base.clone(),
            target: name.clone(),
            reason: r,
        });
    }
    if let Some(e) = check_length(&name) {
        messages.push(Message::error(None, e));
    }
    let ddl = format!(
        "CREATE DATABASE {} FROM {} AS PERM = {};\n",
        ident(&name),
        ident(&cfg.target.parent_database),
        cfg.target.perm_space
    );
    TargetDatabase {
        source: db.to_owned(),
        schema: schema.to_owned(),
        name,
        ddl,
        messages,
    }
}

pub fn translate_table(
    t: &Table,
    target_db: &str,
    cfg: &Config,
    renames: &mut Vec<Rename>,
) -> TargetTable {
    let mut msgs: Vec<Message> = Vec::new();
    let loc = Some(t.loc.clone());
    let scope = format!("{}.{}.{}", t.database, t.schema, t.name);

    let (tname, why) = target_name(&t.name);
    if let Some(r) = why {
        renames.push(Rename {
            kind: "Tabelle",
            scope: format!("{}.{}", t.database, t.schema),
            source: t.name.clone(),
            target: tname.clone(),
            reason: r.clone(),
        });
        msgs.push(Message::warn(
            loc.clone(),
            format!("Tabelle {} → {tname}: {r}", t.name),
        ));
    }
    if let Some(e) = check_length(&tname) {
        msgs.push(Message::error(loc.clone(), e));
    }

    // Spaltennamen
    let mut col_names: HashMap<String, String> = HashMap::new();
    for c in &t.columns {
        let (n, why) = target_name(&c.name);
        if let Some(r) = why {
            renames.push(Rename {
                kind: "Spalte",
                scope: scope.clone(),
                source: c.name.clone(),
                target: n.clone(),
                reason: r.clone(),
            });
            msgs.push(Message::warn(
                loc.clone(),
                format!("Spalte {} → {n}: {r}", c.name),
            ));
        }
        if let Some(e) = check_length(&n) {
            msgs.push(Message::error(loc.clone(), e));
        }
        col_names.insert(c.name.to_uppercase(), n);
    }
    {
        let mut seen = HashMap::new();
        for n in col_names.values() {
            if let Some(prev) = seen.insert(n.to_uppercase(), n.clone()) {
                msgs.push(Message::error(
                    loc.clone(),
                    format!("Spaltenname {prev} nach Umbenennung doppelt"),
                ));
            }
        }
    }
    let cname = |s: &str| {
        col_names
            .get(&s.to_uppercase())
            .cloned()
            .unwrap_or_else(|| s.to_owned())
    };

    // Typen
    let types: Vec<TdType> = t
        .columns
        .iter()
        .map(|c| map_type(&c.data_type, cfg))
        .collect();

    // Primary Index
    let pi = choose_pi(t, &types, cfg, &mut msgs);
    let pk_cols: Vec<String> = t
        .primary_key
        .as_ref()
        .map(|k| k.columns.clone())
        .unwrap_or_default();
    let pk_is_pi =
        matches!(&pi, PiChoice::Unique(cols, PiSource::PrimaryKey) if same_cols(cols, &pk_cols));

    // Spalten
    let mut lines = Vec::new();
    let mut columns = Vec::new();
    for (c, ty) in t.columns.iter().zip(&types) {
        let n = cname(&c.name);
        if let Some(f) = &c.computed {
            msgs.push(Message::warn(
                loc.clone(),
                format!(
                    "Berechnete Spalte {} weggelassen (Formel {f}); später als View",
                    c.name
                ),
            ));
            continue;
        }
        for note in &ty.notes {
            msgs.push(Message::info(
                loc.clone(),
                format!("Spalte {}: {note}", c.name),
            ));
        }
        for w in &ty.warnings {
            msgs.push(Message::warn(
                loc.clone(),
                format!("Spalte {}: {w}", c.name),
            ));
        }
        if let Some(m) = &ty.manual {
            msgs.push(Message::error(
                loc.clone(),
                format!("Spalte {}: {m}", c.name),
            ));
        }
        columns.push(n.clone());
        let mut parts = vec![ident(&n), ty.sql.clone()];
        if ty.character {
            parts.push(case_spec(c.collation.as_deref(), cfg).into());
        }
        if let Some(id) = &c.identity {
            parts.push(format!(
                "GENERATED BY DEFAULT AS IDENTITY (START WITH {} INCREMENT BY {} NO CYCLE)",
                id.seed, id.increment
            ));
        }
        if let Some(d) = &c.default {
            match translate_default(d, ty) {
                Ok(Some(v)) => parts.push(format!("DEFAULT {v}")),
                Ok(None) => {}
                Err(e) => msgs.push(Message::warn(
                    loc.clone(),
                    format!("Spalte {}: Default {d} weggelassen: {e}", c.name),
                )),
            }
        }
        let in_pk = pk_cols.iter().any(|p| p.eq_ignore_ascii_case(&c.name));
        if c.nullable == Some(false) || c.identity.is_some() || in_pk {
            parts.push("NOT NULL".into());
        }
        if ty.bit {
            parts.push(format!("CHECK ({} IN (0, 1))", ident(&n)));
        }
        lines.push(format!("    {}", parts.join(" ")));
    }

    // Primary Key, falls nicht schon als UPI umgesetzt
    if let Some(pk) = &t.primary_key {
        if pk_is_pi {
            msgs.push(Message::info(
                loc.clone(),
                format!(
                    "Primary Key {} als UNIQUE PRIMARY INDEX umgesetzt",
                    pk.name.as_deref().unwrap_or("(ohne Name)")
                ),
            ));
        } else {
            let cols: Vec<String> = pk.columns.iter().map(|c| ident(&cname(c))).collect();
            let name = pk
                .name
                .as_ref()
                .map(|n| format!("CONSTRAINT {} ", ident(&target_name(n).0)))
                .unwrap_or_default();
            lines.push(format!("    {name}PRIMARY KEY ({})", cols.join(", ")));
        }
    }

    let pi_sql = match &pi {
        PiChoice::Unique(cols, _) => format!(
            "UNIQUE PRIMARY INDEX ({})",
            cols.iter()
                .map(|c| ident(&cname(c)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        PiChoice::NonUnique(cols) => format!(
            "PRIMARY INDEX ({})",
            cols.iter()
                .map(|c| ident(&cname(c)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        PiChoice::None => "NO PRIMARY INDEX".into(),
    };

    let body = format!("(\n{}\n)\n{pi_sql};\n", lines.join(",\n"));
    let ddl = format!(
        "-- Quelle: {} ({})\nCREATE MULTISET TABLE {}.{}\n{body}",
        scope,
        t.loc,
        ident(target_db),
        ident(&tname)
    );

    // Stufe 3: Indizes, Constraints, Kommentare
    let mut extras: Vec<Extra> = Vec::new();
    let mut deferred = Vec::new();
    let exists = |c: &str| t.column(c).is_some_and(|x| x.computed.is_none());
    // Spaltenmengen mit eindeutigem Index: PI, PK (wenn nicht PI) und bereits angelegte
    let set = |c: &[String]| -> Vec<String> {
        let mut v: Vec<String> = c.iter().map(|x| x.to_uppercase()).collect();
        v.sort();
        v
    };
    let mut indexed: Vec<Vec<String>> = Vec::new();
    match &pi {
        PiChoice::Unique(c, _) | PiChoice::NonUnique(c) => indexed.push(set(c)),
        PiChoice::None => {}
    }
    if !pk_is_pi && !pk_cols.is_empty() {
        indexed.push(set(&pk_cols));
    }
    for u in &t.uniques {
        if matches!(&pi, PiChoice::Unique(cols, PiSource::Unique(n)) if same_cols(cols, &u.columns) && n == &label(&u.name))
        {
            continue;
        }
        if indexed.contains(&set(&u.columns)) {
            deferred.push(format!(
                "Unique Constraint {} ({}): gleiche Spalten wie PI oder anderer Index, weggelassen",
                label(&u.name),
                u.columns.join(", ")
            ));
            continue;
        }
        if !u.columns.iter().all(|c| exists(c)) {
            deferred.push(format!(
                "Unique Constraint {}: Spalte fehlt",
                label(&u.name)
            ));
            continue;
        }
        indexed.push(set(&u.columns));
        let name = u
            .name
            .clone()
            .unwrap_or_else(|| format!("UQ_{}_{}", tname, extras.len() + 1));
        extras.push(Extra::Unique {
            name: object_name(&name),
            columns: u.columns.iter().map(|c| cname(c)).collect(),
        });
    }
    for i in &t.indexes {
        if matches!(&pi, PiChoice::Unique(_, PiSource::Index(n)) if n == &i.name) {
            continue;
        }
        if i.columnstore {
            deferred.push(format!(
                "Columnstore-Index {}: gibt es in Teradata nicht, weggelassen",
                i.name
            ));
            msgs.push(Message::info(
                loc.clone(),
                format!(
                    "Columnstore-Index {} weggelassen. Ersatz bei Bedarf: spaltenpartitionierte Tabelle (PARTITION BY COLUMN)",
                    i.name
                ),
            ));
            continue;
        }
        let what = format!(
            "{}Index {} ({})",
            if i.unique { "Unique " } else { "" },
            i.name,
            i.columns.join(", ")
        );
        if let Some(f) = &i.filter {
            deferred.push(format!(
                "{what} WHERE {f}: Filtered Index gibt es in Teradata nicht, weggelassen"
            ));
            msgs.push(Message::warn(
                loc.clone(),
                format!("Filtered Index {} weggelassen", i.name),
            ));
            continue;
        }
        if !i.unique && !cfg.target.create_nusi {
            deferred.push(format!("{what}: NUSI weggelassen ([target] create_nusi)"));
            continue;
        }
        if indexed.contains(&set(&i.columns)) {
            deferred.push(format!(
                "{what}: gleiche Spalten wie PI oder anderer Index, weggelassen"
            ));
            continue;
        }
        if !i.columns.iter().all(|c| exists(c)) {
            deferred.push(format!("{what}: Spalte fehlt"));
            continue;
        }
        if !i.include.is_empty() {
            msgs.push(Message::info(
                loc.clone(),
                format!(
                    "Index {}: INCLUDE ({}) gibt es in Teradata nicht, weggelassen",
                    i.name,
                    i.include.join(", ")
                ),
            ));
        }
        indexed.push(set(&i.columns));
        extras.push(Extra::Index {
            name: object_name(&i.name),
            unique: i.unique,
            columns: i.columns.iter().map(|c| cname(c)).collect(),
        });
    }
    let colmap = |c: &str| exists(c).then(|| cname(c));
    for c in &t.checks {
        match translate_check(&c.expr, &colmap) {
            Ok(expr) => extras.push(Extra::Check {
                name: c.name.as_deref().map(object_name),
                expr,
            }),
            Err(e) => deferred.push(format!(
                "Check {} {}: {e} (Stufe 4)",
                label(&c.name),
                c.expr
            )),
        }
    }
    if let Some(text) = &t.comment {
        let (text, cut) = comment_text(text);
        if cut {
            msgs.push(Message::info(
                loc.clone(),
                "Kommentar der Tabelle auf 255 Zeichen gekürzt",
            ));
        }
        extras.push(Extra::TableComment { text });
    }
    for c in t.columns.iter().filter(|c| c.computed.is_none()) {
        if let Some(text) = &c.comment {
            let (text, cut) = comment_text(text);
            if cut {
                msgs.push(Message::info(
                    loc.clone(),
                    format!("Kommentar der Spalte {} auf 255 Zeichen gekürzt", c.name),
                ));
            }
            extras.push(Extra::ColumnComment {
                column: cname(&c.name),
                text,
            });
        }
    }

    let status = if msgs.iter().any(|m| m.level == Level::Fehler) {
        Status::Manuell
    } else if msgs.iter().any(|m| m.level == Level::Warnung) {
        Status::Warnung
    } else {
        Status::Ok
    };

    TargetTable {
        source_sql: String::new(),
        source_database: t.database.clone(),
        source_schema: t.schema.clone(),
        source_name: t.name.clone(),
        database: target_db.to_owned(),
        name: tname,
        loc: t.loc.clone(),
        origin: "regel",
        status,
        primary_index: pi.describe(),
        ddl,
        body,
        columns,
        column_map: t
            .columns
            .iter()
            .map(|c| (c.name.to_uppercase(), cname(&c.name)))
            .collect(),
        extras,
        messages: msgs,
        deferred,
        source_fks: t.foreign_keys.clone(),
        source_pk: pk_cols.clone(),
    }
}

fn label(n: &Option<String>) -> String {
    n.clone().unwrap_or_else(|| "(ohne Name)".into())
}

fn same_cols(a: &[String], b: &[String]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.eq_ignore_ascii_case(y))
}

fn case_spec(collation: Option<&str>, _cfg: &Config) -> &'static str {
    let r = &super::book::active().file.collation;
    let has = |c: &str, list: &[String]| list.iter().any(|m| c.contains(&m.to_uppercase()));
    match collation.map(str::to_uppercase) {
        Some(c) if has(&c, &r.case_specific) => "CASESPECIFIC",
        Some(c) if has(&c, &r.not_case_specific) => "NOT CASESPECIFIC",
        _ if r.default_case_insensitive => "NOT CASESPECIFIC",
        _ => "CASESPECIFIC",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PiSource {
    Override,
    PrimaryKey,
    /// Unique Constraint mit Name
    Unique(String),
    /// Unique Index mit Name
    Index(String),
}

#[derive(Debug, Clone)]
enum PiChoice {
    Unique(Vec<String>, PiSource),
    NonUnique(Vec<String>),
    None,
}

impl PiChoice {
    fn describe(&self) -> String {
        match self {
            PiChoice::Unique(c, s) => {
                let src = match s {
                    PiSource::Override => "Konfiguration".to_string(),
                    PiSource::PrimaryKey => "Primary Key".to_string(),
                    PiSource::Unique(n) => format!("Unique Constraint {n}"),
                    PiSource::Index(n) => format!("Unique Index {n}"),
                };
                format!("UPI ({}) aus {src}", c.join(", "))
            }
            PiChoice::NonUnique(c) => format!("NUPI ({}) aus Konfiguration", c.join(", ")),
            PiChoice::None => "NO PRIMARY INDEX".into(),
        }
    }
}

/// Regel: Override → Primary Key → erster Unique Constraint/Index → NOPI.
fn choose_pi(t: &Table, types: &[TdType], cfg: &Config, msgs: &mut Vec<Message>) -> PiChoice {
    let loc = Some(t.loc.clone());
    let usable = |cols: &[String]| -> Result<(), String> {
        for c in cols {
            let Some(i) = t
                .columns
                .iter()
                .position(|x| x.name.eq_ignore_ascii_case(c))
            else {
                return Err(format!("Spalte {c} fehlt"));
            };
            if types[i].lob {
                return Err(format!("Spalte {c} ist ein LOB"));
            }
            if t.columns[i].computed.is_some() {
                return Err(format!("Spalte {c} ist berechnet"));
            }
        }
        Ok(())
    };

    if let Some(cols) = cfg.pi_override(&t.database, &t.name) {
        if cols.is_empty() {
            return PiChoice::None;
        }
        match usable(cols) {
            Ok(()) => {
                // UPI nur, wenn die Spalten eindeutig sind (PK oder Unique)
                let unique = t
                    .primary_key
                    .iter()
                    .map(|k| &k.columns)
                    .chain(t.uniques.iter().map(|u| &u.columns))
                    .chain(
                        t.indexes
                            .iter()
                            .filter(|i| i.unique && i.filter.is_none())
                            .map(|i| &i.columns),
                    )
                    .any(|k| same_cols(k, cols));
                return if unique {
                    PiChoice::Unique(cols.clone(), PiSource::Override)
                } else {
                    PiChoice::NonUnique(cols.clone())
                };
            }
            Err(e) => msgs.push(Message::error(
                loc.clone(),
                format!("PI aus Konfiguration nicht möglich: {e}"),
            )),
        }
    }
    for rule in &super::book::active().file.primary_index.order {
        match rule {
            super::book::PiRule::PrimaryKey => {
                if let Some(pk) = &t.primary_key {
                    match usable(&pk.columns) {
                        Ok(()) => {
                            return PiChoice::Unique(pk.columns.clone(), PiSource::PrimaryKey);
                        }
                        Err(e) => msgs.push(Message::warn(
                            loc.clone(),
                            format!("Primary Key nicht als PI möglich: {e}"),
                        )),
                    }
                }
            }
            super::book::PiRule::UniqueConstraint => {
                for u in &t.uniques {
                    if usable(&u.columns).is_ok() {
                        msgs.push(Message::info(
                            loc.clone(),
                            format!(
                                "Kein Primary Key: Unique Constraint {} wird UNIQUE PRIMARY INDEX",
                                label(&u.name)
                            ),
                        ));
                        return PiChoice::Unique(
                            u.columns.clone(),
                            PiSource::Unique(label(&u.name)),
                        );
                    }
                }
            }
            super::book::PiRule::UniqueIndex => {
                for i in t.indexes.iter().filter(|i| i.unique && i.filter.is_none()) {
                    if usable(&i.columns).is_ok() {
                        msgs.push(Message::info(
                            loc.clone(),
                            format!(
                                "Kein Primary Key: Unique Index {} wird UNIQUE PRIMARY INDEX",
                                i.name
                            ),
                        ));
                        return PiChoice::Unique(
                            i.columns.clone(),
                            PiSource::Index(i.name.clone()),
                        );
                    }
                }
            }
        }
    }
    msgs.push(Message::warn(
        loc,
        "Kein Primary Key und kein Unique Index: NO PRIMARY INDEX",
    ));
    PiChoice::None
}

/// Default-Ausdruck nach Teradata. `Ok(None)` heisst: kein Default nötig.
fn translate_default(expr: &str, ty: &TdType) -> Result<Option<String>, String> {
    let mut e = expr.trim();
    while e.starts_with('(') && e.ends_with(')') && balanced_inner(e) {
        e = e[1..e.len() - 1].trim();
    }
    let lower: String = e
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if lower == "null" {
        return Ok(None);
    }
    if e.parse::<f64>().is_ok() || (e.starts_with('-') && e[1..].trim().parse::<f64>().is_ok()) {
        return Ok(Some(e.replace(' ', "")));
    }
    if e.starts_with('\'') && e.ends_with('\'') && e.len() >= 2 {
        return Ok(Some(e.to_owned()));
    }
    let current = &super::book::active().file.defaults.current_time;
    if current
        .iter()
        .any(|f| f.to_lowercase().replace(' ', "") == lower)
    {
        if ty.date {
            return Ok(Some("CURRENT_DATE".into()));
        }
        return match ty.timestamp_precision {
            Some(p) => Ok(Some(format!("CURRENT_TIMESTAMP({p})"))),
            None => Err("Zeitfunktion auf einer Spalte ohne Zeitstempel".into()),
        };
    }
    Err("Ausdruck nicht regelbasiert übersetzbar".into())
}

/// Umschliesst die äussere Klammer den ganzen Ausdruck?
fn balanced_inner(e: &str) -> bool {
    let mut depth = 0;
    for (i, c) in e.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 && i != e.len() - 1 {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let ts = TdType {
            timestamp_precision: Some(3),
            ..Default::default()
        };
        assert_eq!(translate_default("((0))", &ts).unwrap(), Some("0".into()));
        assert_eq!(translate_default("(-1)", &ts).unwrap(), Some("-1".into()));
        assert_eq!(translate_default("('x')", &ts).unwrap(), Some("'x'".into()));
        assert_eq!(
            translate_default("(getdate())", &ts).unwrap(),
            Some("CURRENT_TIMESTAMP(3)".into())
        );
        assert!(translate_default("(newid())", &ts).is_err());
        assert!(!balanced_inner("(a)+(b)"));
    }
}
