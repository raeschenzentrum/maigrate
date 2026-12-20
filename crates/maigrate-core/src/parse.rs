//! Parser für die T-SQL-DDL, die Stufe 1 braucht.
//!
//! Voll geparst werden `CREATE TABLE`, `ALTER TABLE … ADD` und `CREATE INDEX`.
//! Views, Procedures usw. werden nur erkannt und gezählt ([`Deferred`]).
//! Alles andere (`SET`, `IF EXISTS … DROP`, `PRINT`) wird übersprungen.

use std::collections::HashMap;

use crate::lexer::{Batch, TokKind, Token, lex};
use crate::model::*;
use crate::source::SourceFile;

/// Ergebnis über alle Dateien.
#[derive(Debug, Default)]
pub struct Parsed {
    pub tables: Vec<Table>,
    pub views: Vec<ViewDef>,
    pub procs: Vec<ProcDef>,
    /// Functions, Trigger, Synonyme, Sequences.
    pub modules: Vec<ModuleDef>,
    /// Batches von Skripten (DML, Aufrufe), je Datei in Reihenfolge.
    pub scripts: Vec<ScriptBatch>,
    pub deferred: Vec<Deferred>,
    pub messages: Vec<Message>,
}

/// Änderung an einer Tabelle, die erst nach dem Lesen aller Dateien angewendet wird.
#[derive(Debug)]
enum Pending {
    Alter {
        table: ObjName,
        db: Option<String>,
        elements: Vec<Element>,
        loc: Loc,
    },
    Index {
        table: ObjName,
        db: Option<String>,
        index: IndexDef,
    },
    /// `sp_addextendedproperty`, das keine Beschreibung einer Tabelle oder Spalte ist.
    /// Zählt nicht als Anweisung eines Skripts.
    Eigenschaft { text: String, loc: Loc },
    /// Beschreibung aus `sp_addextendedproperty`.
    Comment {
        table: ObjName,
        db: Option<String>,
        column: Option<String>,
        text: String,
        loc: Loc,
    },
}

#[derive(Debug, Clone)]
enum Element {
    Column(Column, Vec<Constraint>),
    Constraint(Constraint),
}

#[derive(Debug, Clone)]
enum Constraint {
    PrimaryKey(KeyDef),
    Unique(KeyDef),
    Foreign(ForeignKey),
    Check(CheckDef),
    /// `DEFAULT x FOR spalte` aus `ALTER TABLE`.
    DefaultFor {
        column: String,
        expr: String,
    },
}

/// Parst alle Dateien und wendet `ALTER TABLE` und `CREATE INDEX` auf die Tabellen an.
pub fn parse_files(files: &[SourceFile]) -> Parsed {
    let mut out = Parsed::default();
    let mut pending = Vec::new();
    for f in files {
        parse_file(f, &mut out, &mut pending);
    }
    resolve(&mut out, pending);
    // Index auf eine Tabelle des Bestands gehört zur Tabelle, nicht ins Skript
    let tables: std::collections::HashSet<String> =
        out.tables.iter().map(|t| t.name.to_uppercase()).collect();
    out.scripts
        .retain(|b| b.index_on.as_ref().is_none_or(|n| !tables.contains(n)));
    out
}

/// Batch eines Skripts: kein Objekt, sondern Anweisungen (DML, Aufrufe, Prüf-SELECT).
#[derive(Debug, Clone)]
pub struct ScriptBatch {
    pub file: String,
    /// Datenbank aus `USE` zu Beginn des Batches.
    pub database: Option<String>,
    pub tokens: Vec<Token>,
    pub loc: Loc,
    /// `IF EXISTS … DROP TABLE x`: Name der Tabelle (gross).
    pub drops: Option<String>,
    /// `CREATE INDEX … ON t`: Name der Tabelle (gross). Gehört t zum Bestand, ist der Index
    /// Teil der Tabelle und fällt aus dem Skript.
    pub index_on: Option<String>,
}

fn parse_file(f: &SourceFile, out: &mut Parsed, pending: &mut Vec<Pending>) {
    let mut db: Option<String> = None;
    let mut cand: Vec<ScriptBatch> = Vec::new();
    let mut has_dml = false;
    for batch in lex(&f.text) {
        let mut p = P {
            t: &batch.tokens,
            i: 0,
            file: &f.path,
        };
        // Objekte und Änderungen an Tabellen (ALTER, Index, Beschreibung) zählen nicht als Skript
        let before = out.tables.len()
            + out.views.len()
            + out.procs.len()
            + out.modules.len()
            + pending.len();
        let db_before = db.clone();
        let pend_before = pending.len();
        parse_batch(&mut p, &batch, &mut db, out, pending);
        let after = out.tables.len()
            + out.views.len()
            + out.procs.len()
            + out.modules.len()
            + pending.len();
        // CREATE INDEX: erst am Schluss klar, ob die Tabelle zum Bestand gehört
        let objects_after =
            out.tables.len() + out.views.len() + out.procs.len() + out.modules.len();
        let index_on = if after != before
            && objects_after + pend_before == before
            && pending.len() > pend_before
            && batch.tokens.iter().take(6).any(|x| x.is_kw("INDEX"))
            && batch
                .tokens
                .first()
                .is_some_and(|x| x.is_kw("CREATE") || x.is_kw("USE"))
        {
            batch
                .tokens
                .iter()
                .position(|x| x.is_kw("ON"))
                .and_then(|k| {
                    let mut last = None;
                    let mut i = k + 1;
                    while let Some(x) = batch.tokens.get(i) {
                        if x.is_name() {
                            last = Some(x.text.to_uppercase());
                        } else if !x.is_sym('.') {
                            break;
                        }
                        i += 1;
                    }
                    last
                })
        } else {
            None
        };
        if (after != before && index_on.is_none()) || batch.tokens.is_empty() {
            continue;
        }
        let t = &batch.tokens;
        // USE am Anfang überspringen
        let mut k = 0;
        while t.get(k).is_some_and(|x| x.is_kw("USE")) {
            k += 2;
        }
        let rest = &t[k.min(t.len())..];
        if rest.is_empty() || is_set_options(rest) {
            continue;
        }
        if is_rights(rest) {
            out.messages.push(Message::info(
                Some(Loc {
                    file: f.path.clone(),
                    line: rest[0].line,
                }),
                "Rechte, Logins und Benutzer nicht übernommen: im Ziel neu vergeben",
            ));
            continue;
        }
        let drops = if is_drop_prolog(rest) {
            match dropped_name(rest) {
                Some(n) => Some(n),
                None => continue,
            }
        } else {
            None
        };
        let mut d = 0;
        for x in rest {
            if x.is_sym('(') {
                d += 1;
            } else if x.is_sym(')') {
                d -= 1;
            } else if d == 0
                && [
                    "INSERT", "UPDATE", "DELETE", "MERGE", "TRUNCATE", "EXEC", "EXECUTE",
                ]
                .iter()
                .any(|w| x.is_kw(w))
            {
                has_dml = true;
            }
        }
        cand.push(ScriptBatch {
            file: f.path.clone(),
            database: if k > 0 { db.clone() } else { db_before },
            tokens: rest.to_vec(),
            loc: Loc {
                file: f.path.clone(),
                line: rest[0].line,
            },
            drops,
            index_on,
        });
    }
    // Nur Dateien mit Anweisungen sind Skripte; ein einzelnes Prüf-SELECT neben einer
    // Tabelle nicht. Der DROP-Prolog eines Objekts, das die Datei selbst anlegt, fällt weg.
    if has_dml {
        let own: std::collections::HashSet<String> = out
            .tables
            .iter()
            .filter(|t| t.loc.file == f.path)
            .map(|t| t.name.to_uppercase())
            .chain(
                out.views
                    .iter()
                    .filter(|v| v.loc.file == f.path)
                    .map(|v| v.name.to_uppercase()),
            )
            .chain(
                out.procs
                    .iter()
                    .filter(|v| v.loc.file == f.path)
                    .map(|v| v.name.to_uppercase()),
            )
            .collect();
        out.scripts.extend(
            cand.into_iter()
                .filter(|c| c.drops.as_ref().is_none_or(|n| !own.contains(n))),
        );
    }
}

/// Name nach `DROP TABLE` (letzter Teil, gross).
fn dropped_name(t: &[Token]) -> Option<String> {
    let k = t
        .windows(2)
        .position(|w| w[0].is_kw("DROP") && w[1].is_kw("TABLE"))?
        + 2;
    let mut last = None;
    let mut i = k;
    while let Some(x) = t.get(i) {
        if x.is_name() {
            last = Some(x.text.to_uppercase());
        } else if !x.is_sym('.') {
            break;
        }
        i += 1;
    }
    last
}

/// Batch nur aus `SET option ON|OFF`.
fn is_set_options(t: &[Token]) -> bool {
    t.chunks(3).all(|c| {
        c.len() == 3
            && c[0].is_kw("SET")
            && !c[1].text.starts_with('@')
            && (c[2].is_kw("ON") || c[2].is_kw("OFF"))
    })
}

/// Prolog der Generatoren: `IF EXISTS (…) DROP …` bzw. `IF OBJECT_ID(…) IS NOT NULL DROP …`.
fn is_drop_prolog(t: &[Token]) -> bool {
    t.first().is_some_and(|x| x.is_kw("IF"))
        && t.iter().any(|x| x.is_kw("DROP"))
        && !t.iter().any(|x| {
            ["INSERT", "UPDATE", "DELETE", "EXEC", "EXECUTE", "CREATE"]
                .iter()
                .any(|w| x.is_kw(w))
        })
}

fn parse_batch(
    p: &mut P,
    _b: &Batch,
    db: &mut Option<String>,
    out: &mut Parsed,
    pending: &mut Vec<Pending>,
) {
    while p.i < p.t.len() {
        let start = p.i;
        let loc = p.loc();
        if p.kw("USE") && p.peek(1).is_some_and(|t| t.is_name()) {
            *db = Some(p.t[p.i + 1].text.clone());
            p.i += 2;
            continue;
        }
        if p.kw("CREATE") || p.kw("ALTER") {
            let is_create = p.kw("CREATE");
            let mut j = p.i + 1;
            if is_create && p.kw_at(j, "OR") && p.kw_at(j + 1, "ALTER") {
                j += 2;
            }
            if is_create && p.kw_at(j, "TABLE") {
                p.i = j + 1;
                match parse_create_table(p, db.as_deref()) {
                    Ok(t) => out.tables.push(t),
                    Err(e) => {
                        out.messages.push(Message::error(
                            Some(loc),
                            format!("CREATE TABLE nicht lesbar: {e}"),
                        ));
                        p.i = start + 1;
                    }
                }
                continue;
            }
            if !is_create && p.kw_at(j, "TABLE") {
                p.i = j + 1;
                match parse_alter_table(p, &loc) {
                    Ok(Some((table, elements))) => pending.push(Pending::Alter {
                        table,
                        db: db.clone(),
                        elements,
                        loc,
                    }),
                    Ok(None) => {}
                    Err(e) => {
                        out.messages.push(Message::error(
                            Some(loc),
                            format!("ALTER TABLE nicht lesbar: {e}"),
                        ));
                        p.i = start + 1;
                    }
                }
                continue;
            }
            if is_create && is_index_start(p, j) {
                p.i = j;
                match parse_create_index(p, &loc) {
                    Ok((table, index)) => pending.push(Pending::Index {
                        table,
                        db: db.clone(),
                        index,
                    }),
                    Err(e) => {
                        out.messages.push(Message::error(
                            Some(loc),
                            format!("CREATE INDEX nicht lesbar: {e}"),
                        ));
                        p.i = start + 1;
                    }
                }
                continue;
            }
            if module_kind(p, j) == Some(ObjectKind::View) {
                match parse_view(p, j + 1, db.as_deref(), &loc) {
                    Ok(v) => out.views.push(v),
                    Err(e) => out.messages.push(Message::error(
                        Some(loc),
                        format!("CREATE VIEW nicht lesbar: {e}"),
                    )),
                }
                p.i = p.t.len();
                continue;
            }
            if module_kind(p, j) == Some(ObjectKind::Procedure) {
                match parse_proc(p, j + 1, db.as_deref(), &loc) {
                    Ok(v) => out.procs.push(v),
                    Err(e) => out.messages.push(Message::error(
                        Some(loc),
                        format!("CREATE PROCEDURE nicht lesbar: {e}"),
                    )),
                }
                p.i = p.t.len();
                continue;
            }
            if let Some(kind @ (ObjectKind::Function | ObjectKind::Trigger)) = module_kind(p, j) {
                // Functions und Trigger stehen allein im Batch.
                match parse_module(p, j + 1, kind, db.as_deref(), &loc, true) {
                    Ok(m) => out.modules.push(m),
                    Err(e) => out.messages.push(Message::error(
                        Some(loc),
                        format!("CREATE {} nicht lesbar: {e}", kind.label().to_uppercase()),
                    )),
                }
                p.i = p.t.len();
                continue;
            }
            if is_create
                && let Some(kind @ (ObjectKind::Synonym | ObjectKind::Sequence)) = other_kind(p, j)
            {
                match parse_module(p, j + 1, kind, db.as_deref(), &loc, false) {
                    Ok(m) => out.modules.push(m),
                    Err(e) => {
                        out.messages.push(Message::error(
                            Some(loc),
                            format!("CREATE {} nicht lesbar: {e}", kind.label().to_uppercase()),
                        ));
                        p.i = j + 1;
                    }
                }
                continue;
            }
            if let Some(kind) = module_kind(p, j) {
                // Views, Procedures, Functions, Trigger stehen allein im Batch.
                let name = parse_name_at(p, j + 1).map(|(n, _)| n);
                out.deferred.push(Deferred {
                    kind,
                    database: name
                        .as_ref()
                        .and_then(|n| n.database.clone())
                        .or_else(|| db.clone()),
                    name: name.map(|n| n.name),
                    loc,
                });
                p.i = p.t.len();
                continue;
            }
            if is_create && let Some(kind) = other_kind(p, j) {
                let name = parse_name_at(p, j + 1).map(|(n, _)| n);
                out.deferred.push(Deferred {
                    kind,
                    database: name
                        .as_ref()
                        .and_then(|n| n.database.clone())
                        .or_else(|| db.clone()),
                    name: name.map(|n| n.name),
                    loc,
                });
                p.i = j + 1;
                continue;
            }
        }
        if (p.kw("EXEC") || p.kw("EXECUTE")) && is_extended_property(p) {
            p.i += 1;
            pending.push(parse_extended_property(p, db.as_deref(), &loc));
            continue;
        }
        if ["INSERT", "UPDATE", "DELETE", "MERGE", "TRUNCATE"]
            .iter()
            .any(|k| p.kw(k))
            && !p.prev_is_sym('(')
        {
            // Ziel: INSERT [INTO], UPDATE, DELETE [FROM], MERGE [INTO], TRUNCATE TABLE, je mit TOP (n)
            let mut j = p.i + 1;
            if p.kw_at(j, "TOP") && p.t.get(j + 1).is_some_and(|t| t.is_sym('(')) {
                while j < p.t.len() && !p.t[j].is_sym(')') {
                    j += 1;
                }
                j += 1;
            }
            if p.kw_at(j, "INTO") || p.kw_at(j, "FROM") || p.kw_at(j, "TABLE") {
                j += 1;
            }
            // Datenbank aus dem Zielnamen hat Vorrang vor `USE`, wie bei Views und Procedures
            let name = parse_name_at(p, j).map(|(n, _)| n);
            out.deferred.push(Deferred {
                kind: ObjectKind::Dml,
                database: name
                    .as_ref()
                    .and_then(|n| n.database.clone())
                    .or_else(|| db.clone()),
                name: name.map(|n| n.name),
                loc,
            });
        }
        p.i += 1;
    }
}

/// Batch mit Rechten oder Benutzern: `GRANT`, `DENY`, `REVOKE`, `CREATE LOGIN|USER|ROLE`.
/// Enthält der Batch daneben andere Anweisungen, bleibt er ein Skript.
fn is_rights(t: &[Token]) -> bool {
    let recht = |x: &Token| ["GRANT", "DENY", "REVOKE"].iter().any(|k| x.is_kw(k));
    let benutzer = ["CREATE", "ALTER", "DROP"].iter().any(|k| t[0].is_kw(k))
        && t.get(1)
            .is_some_and(|x| ["LOGIN", "USER", "ROLE"].iter().any(|k| x.is_kw(k)));
    if !recht(&t[0]) && !benutzer {
        return false;
    }
    // `GRANT SELECT, INSERT ON …`: hier sind es Rechte, sonst beginnt eine Anweisung
    t.iter().enumerate().skip(1).all(|(i, x)| {
        ![
            "SELECT", "INSERT", "UPDATE", "DELETE", "MERGE", "TRUNCATE", "EXEC", "EXECUTE",
            "DECLARE", "IF",
        ]
        .iter()
        .any(|k| x.is_kw(k))
            || recht(&t[i - 1])
            || t[i - 1].is_sym(',')
            || t[i - 1].is_kw("FOR")
    })
}

fn is_index_start(p: &P, mut j: usize) -> bool {
    for kw in ["UNIQUE", "CLUSTERED", "NONCLUSTERED", "COLUMNSTORE"] {
        if p.kw_at(j, kw) {
            j += 1;
        }
    }
    // zweimal, weil `UNIQUE NONCLUSTERED` und `NONCLUSTERED COLUMNSTORE` vorkommen
    for kw in ["CLUSTERED", "NONCLUSTERED", "COLUMNSTORE"] {
        if p.kw_at(j, kw) {
            j += 1;
        }
    }
    p.kw_at(j, "INDEX")
}

fn module_kind(p: &P, j: usize) -> Option<ObjectKind> {
    if p.kw_at(j, "VIEW") {
        Some(ObjectKind::View)
    } else if p.kw_at(j, "PROCEDURE") || p.kw_at(j, "PROC") {
        Some(ObjectKind::Procedure)
    } else if p.kw_at(j, "FUNCTION") {
        Some(ObjectKind::Function)
    } else if p.kw_at(j, "TRIGGER") {
        Some(ObjectKind::Trigger)
    } else {
        None
    }
}

fn other_kind(p: &P, j: usize) -> Option<ObjectKind> {
    if p.kw_at(j, "SYNONYM") {
        Some(ObjectKind::Synonym)
    } else if p.kw_at(j, "SEQUENCE") {
        Some(ObjectKind::Sequence)
    } else if p.kw_at(j, "TYPE") {
        Some(ObjectKind::Type)
    } else if p.kw_at(j, "SCHEMA") {
        Some(ObjectKind::Schema)
    } else {
        None
    }
}

// ---------------------------------------------------------------- CREATE TABLE

fn parse_create_table(p: &mut P, db: Option<&str>) -> Result<Table, String> {
    let loc = p.loc_prev();
    let name = p.name()?;
    let database = resolve_db(&name, db)?;
    p.expect_sym('(')?;
    let elements = parse_elements(p, ')')?;
    p.expect_sym(')')?;
    skip_table_options(p);

    let mut t = Table {
        database,
        schema: name.schema.clone().unwrap_or_else(|| "dbo".into()),
        name: name.name.clone(),
        columns: Vec::new(),
        primary_key: None,
        uniques: Vec::new(),
        foreign_keys: Vec::new(),
        checks: Vec::new(),
        indexes: Vec::new(),
        comment: None,
        loc,
    };
    let mut msgs = Vec::new();
    apply_elements(&mut t, elements, &mut msgs);
    if let Some(m) = msgs.into_iter().next() {
        return Err(m);
    }
    Ok(t)
}

fn resolve_db(name: &ObjName, db: Option<&str>) -> Result<String, String> {
    name.database
        .clone()
        .or_else(|| db.map(str::to_owned))
        .ok_or_else(|| format!("Datenbank für {name} unbekannt (kein USE, kein dreiteiliger Name)"))
}

/// `ON [fg]`, `TEXTIMAGE_ON [fg]`, `WITH (...)`, `;` nach der Spaltenliste.
fn skip_table_options(p: &mut P) {
    loop {
        if (p.kw("ON") || p.kw("TEXTIMAGE_ON") || p.kw("FILESTREAM_ON"))
            && p.peek(1).is_some_and(|t| t.is_name())
        {
            p.i += 2;
            if p.sym('(') {
                p.skip_balanced();
            }
        } else if p.kw("WITH") && p.peek(1).is_some_and(|t| t.is_sym('(')) {
            p.i += 1;
            p.skip_balanced();
        } else if p.sym(';') {
            p.i += 1;
        } else {
            break;
        }
    }
}

/// Liest Spalten und Constraints, getrennt durch Komma, bis `end` auf Tiefe 0.
fn parse_elements(p: &mut P, end: char) -> Result<Vec<Element>, String> {
    let mut out = Vec::new();
    loop {
        if p.sym(end) || p.at_end() {
            break;
        }
        out.push(parse_element(p)?);
        if p.sym(',') {
            p.i += 1;
            continue;
        }
        break;
    }
    Ok(out)
}

fn starts_constraint(p: &P) -> bool {
    [
        "CONSTRAINT",
        "PRIMARY",
        "UNIQUE",
        "FOREIGN",
        "CHECK",
        "INDEX",
        "DEFAULT",
    ]
    .iter()
    .any(|k| p.kw(k))
}

fn parse_element(p: &mut P) -> Result<Element, String> {
    if starts_constraint(p) {
        if p.kw("INDEX") {
            // Inline-Index: `INDEX name [UNIQUE] [CLUSTERED] (cols)` — Stufe 3, hier nur überspringen.
            while !p.at_end() && !p.sym(',') && !p.sym(')') {
                if p.sym('(') {
                    p.skip_balanced();
                } else {
                    p.i += 1;
                }
            }
            // leere Spaltenliste: apply_constraint ignoriert den Eintrag
            return Ok(Element::Constraint(Constraint::Unique(KeyDef {
                name: None,
                columns: vec![],
                clustered: None,
            })));
        }
        return Ok(Element::Constraint(parse_table_constraint(p)?));
    }
    let (col, cons) = parse_column(p)?;
    Ok(Element::Column(col, cons))
}

fn parse_table_constraint(p: &mut P) -> Result<Constraint, String> {
    let mut name = None;
    if p.kw("CONSTRAINT") {
        p.i += 1;
        name = Some(p.ident()?);
    }
    if p.kw("PRIMARY") {
        p.i += 1;
        p.expect_kw("KEY")?;
        let clustered = p.clustered();
        let columns = p.column_list()?;
        skip_index_options(p);
        return Ok(Constraint::PrimaryKey(KeyDef {
            name,
            columns,
            clustered,
        }));
    }
    if p.kw("UNIQUE") {
        p.i += 1;
        let clustered = p.clustered();
        let columns = p.column_list()?;
        skip_index_options(p);
        return Ok(Constraint::Unique(KeyDef {
            name,
            columns,
            clustered,
        }));
    }
    if p.kw("FOREIGN") {
        p.i += 1;
        p.expect_kw("KEY")?;
        let columns = p.column_list()?;
        let (ref_table, ref_columns) = parse_references(p)?;
        return Ok(Constraint::Foreign(ForeignKey {
            name,
            columns,
            ref_table,
            ref_columns,
        }));
    }
    if p.kw("CHECK") {
        p.i += 1;
        skip_not_for_replication(p);
        let expr = p.balanced_text()?;
        return Ok(Constraint::Check(CheckDef { name, expr }));
    }
    if p.kw("DEFAULT") {
        p.i += 1;
        let expr = parse_default_expr(p)?;
        p.expect_kw("FOR")?;
        let column = p.ident()?;
        return Ok(Constraint::DefaultFor { column, expr });
    }
    Err(format!("Constraint erwartet bei «{}»", p.cur_text()))
}

fn parse_references(p: &mut P) -> Result<(ObjName, Vec<String>), String> {
    p.expect_kw("REFERENCES")?;
    let t = p.name()?;
    let cols = if p.sym('(') {
        p.column_list()?
    } else {
        Vec::new()
    };
    loop {
        if p.kw("ON") && (p.kw_at(p.i + 1, "DELETE") || p.kw_at(p.i + 1, "UPDATE")) {
            p.i += 2;
            // CASCADE | NO ACTION | SET NULL | SET DEFAULT
            if p.kw("NO") || p.kw("SET") {
                p.i += 2;
            } else {
                p.i += 1;
            }
        } else if p.kw("NOT") && p.kw_at(p.i + 1, "FOR") {
            p.i += 3;
        } else {
            break;
        }
    }
    Ok((t, cols))
}

fn skip_not_for_replication(p: &mut P) {
    if p.kw("NOT") && p.kw_at(p.i + 1, "FOR") {
        p.i += 3;
    }
}

/// `WITH (...)` und `ON [fg]` nach einem Schlüssel oder Index.
fn skip_index_options(p: &mut P) {
    loop {
        if p.kw("WITH") && p.peek(1).is_some_and(|t| t.is_sym('(')) {
            p.i += 1;
            p.skip_balanced();
        } else if p.kw("ON")
            && p.peek(1).is_some_and(|t| t.is_name())
            && !p.kw_at(p.i + 1, "DELETE")
            && !p.kw_at(p.i + 1, "UPDATE")
        {
            p.i += 2;
            if p.sym('(') {
                p.skip_balanced();
            }
        } else {
            break;
        }
    }
}

fn parse_column(p: &mut P) -> Result<(Column, Vec<Constraint>), String> {
    let name = p.ident()?;
    let mut col = Column {
        name,
        data_type: DataType {
            name: String::new(),
            args: vec![],
        },
        nullable: None,
        identity: None,
        default: None,
        collation: None,
        computed: None,
        comment: None,
    };
    let mut cons = Vec::new();
    if p.kw("AS") {
        p.i += 1;
        let mut parts = Vec::new();
        while !p.at_end() && !p.sym(',') && !p.sym(')') && !p.kw("PERSISTED") {
            if p.sym('(') {
                parts.push(p.balanced_text()?);
            } else {
                parts.push(p.t[p.i].text.clone());
                p.i += 1;
            }
        }
        col.computed = Some(parts.join(" "));
        col.data_type = DataType {
            name: "computed".into(),
            args: vec![],
        };
    } else {
        col.data_type = parse_type(p)?;
    }

    let mut cname: Option<String> = None;
    while !p.at_end() && !p.sym(',') && !p.sym(')') {
        if p.kw("COLLATE") {
            p.i += 1;
            col.collation = Some(p.ident()?);
        } else if p.kw("NOT") && p.kw_at(p.i + 1, "NULL") {
            col.nullable = Some(false);
            p.i += 2;
        } else if p.kw("NOT") && p.kw_at(p.i + 1, "FOR") {
            p.i += 3;
        } else if p.kw("NULL") {
            col.nullable = Some(true);
            p.i += 1;
        } else if p.kw("IDENTITY") {
            p.i += 1;
            let mut id = Identity {
                seed: 1,
                increment: 1,
            };
            if p.sym('(') {
                p.i += 1;
                id.seed = p.signed_int()?;
                p.expect_sym(',')?;
                id.increment = p.signed_int()?;
                p.expect_sym(')')?;
            }
            col.identity = Some(id);
        } else if p.kw("CONSTRAINT") {
            p.i += 1;
            cname = Some(p.ident()?);
            continue;
        } else if p.kw("DEFAULT") {
            p.i += 1;
            col.default = Some(parse_default_expr(p)?);
        } else if p.kw("PRIMARY") {
            p.i += 1;
            p.expect_kw("KEY")?;
            let clustered = p.clustered();
            skip_index_options(p);
            cons.push(Constraint::PrimaryKey(KeyDef {
                name: cname.take(),
                columns: vec![col.name.clone()],
                clustered,
            }));
        } else if p.kw("UNIQUE") {
            p.i += 1;
            let clustered = p.clustered();
            skip_index_options(p);
            cons.push(Constraint::Unique(KeyDef {
                name: cname.take(),
                columns: vec![col.name.clone()],
                clustered,
            }));
        } else if p.kw("CHECK") {
            p.i += 1;
            skip_not_for_replication(p);
            let expr = p.balanced_text()?;
            cons.push(Constraint::Check(CheckDef {
                name: cname.take(),
                expr,
            }));
        } else if p.kw("FOREIGN") || p.kw("REFERENCES") {
            if p.kw("FOREIGN") {
                p.i += 1;
                p.expect_kw("KEY")?;
            }
            let (ref_table, ref_columns) = parse_references(p)?;
            cons.push(Constraint::Foreign(ForeignKey {
                name: cname.take(),
                columns: vec![col.name.clone()],
                ref_table,
                ref_columns,
            }));
        } else if p.sym('(') {
            p.skip_balanced();
        } else {
            // ROWGUIDCOL, SPARSE, PERSISTED, FILESTREAM, MASKED … ohne Wirkung in Stufe 1
            p.i += 1;
        }
        cname = None;
    }
    Ok((col, cons))
}

fn parse_type(p: &mut P) -> Result<DataType, String> {
    let first = p.ident()?;
    let mut name = first.to_lowercase();
    // Benutzertyp mit Schema: [dbo].[MeinTyp]
    if p.sym('.') {
        p.i += 1;
        name = format!("{name}.{}", p.ident()?.to_lowercase());
    }
    // zweiteilige Typnamen
    if name == "double" && p.kw("PRECISION") {
        p.i += 1;
        name = "float".into();
    }
    if (name == "char" || name == "character") && p.kw("VARYING") {
        p.i += 1;
        name = "varchar".into();
    }
    let mut args = Vec::new();
    if p.sym('(') {
        p.i += 1;
        loop {
            let t = p.cur().ok_or("Typ-Argument fehlt")?;
            if t.kind == TokKind::Num {
                args.push(TypeArg::Num(
                    t.text
                        .parse()
                        .map_err(|_| format!("Typ-Argument «{}»", t.text))?,
                ));
            } else if t.is_kw("MAX") {
                args.push(TypeArg::Max);
            } else {
                return Err(format!("Typ-Argument «{}»", t.text));
            }
            p.i += 1;
            if p.sym(',') {
                p.i += 1;
                continue;
            }
            p.expect_sym(')')?;
            break;
        }
    }
    Ok(DataType { name, args })
}

/// Default: `(…)`, Literal, `-1`, Funktionsaufruf.
fn parse_default_expr(p: &mut P) -> Result<String, String> {
    if p.sym('(') {
        return p.balanced_text();
    }
    let mut s = String::new();
    if p.sym('-') || p.sym('+') {
        s.push_str(&p.t[p.i].text);
        p.i += 1;
    }
    let t = p.cur().ok_or("Default-Wert fehlt")?.clone();
    p.i += 1;
    s.push_str(&render_token(&t));
    if p.sym('(') {
        s.push_str(&p.balanced_text()?);
    }
    Ok(s)
}

// ---------------------------------------------------------------- ALTER TABLE

fn parse_alter_table(p: &mut P, _loc: &Loc) -> Result<Option<(ObjName, Vec<Element>)>, String> {
    let name = p.name()?;
    if p.kw("WITH") && (p.kw_at(p.i + 1, "CHECK") || p.kw_at(p.i + 1, "NOCHECK")) {
        p.i += 2;
    }
    if p.kw("ADD") {
        p.i += 1;
        let elements = parse_elements(p, ')')?;
        skip_table_options(p);
        return Ok(Some((name, elements)));
    }
    // CHECK CONSTRAINT, NOCHECK CONSTRAINT, DROP, ALTER COLUMN: in Stufe 1 ohne Wirkung
    Ok(None)
}

// ---------------------------------------------------------------- CREATE INDEX

fn parse_create_index(p: &mut P, loc: &Loc) -> Result<(ObjName, IndexDef), String> {
    let mut unique = false;
    let mut clustered = None;
    let mut columnstore = false;
    while !p.kw("INDEX") {
        if p.kw("UNIQUE") {
            unique = true;
        } else if p.kw("CLUSTERED") {
            clustered = Some(true);
        } else if p.kw("NONCLUSTERED") {
            clustered = Some(false);
        } else if p.kw("COLUMNSTORE") {
            columnstore = true;
        }
        p.i += 1;
    }
    p.i += 1;
    let name = p.ident()?;
    p.expect_kw("ON")?;
    let table = p.name()?;
    // CLUSTERED COLUMNSTORE: keine Spaltenliste, der Index umfasst die ganze Tabelle
    let columns = if columnstore && !p.sym('(') {
        Vec::new()
    } else {
        p.column_list()?
    };
    // Columnstore mit Sortierung: `ORDER (a, b)`
    if columnstore && p.kw("ORDER") && p.peek(1).is_some_and(|t| t.is_sym('(')) {
        p.i += 1;
        p.skip_balanced();
    }
    let mut include = Vec::new();
    let mut filter = None;
    if p.kw("INCLUDE") {
        p.i += 1;
        include = p.column_list()?;
    }
    if p.kw("WHERE") {
        p.i += 1;
        let mut parts = Vec::new();
        while !p.at_end() && !p.kw("WITH") && !p.kw("ON") && !p.sym(';') && !is_statement_start(p) {
            parts.push(render_token(&p.t[p.i]));
            p.i += 1;
        }
        filter = Some(parts.join(" "));
    }
    skip_index_options(p);
    Ok((
        table,
        IndexDef {
            name,
            unique,
            clustered,
            columnstore,
            columns,
            include,
            filter,
            loc: loc.clone(),
        },
    ))
}

fn is_statement_start(p: &P) -> bool {
    [
        "CREATE", "ALTER", "DROP", "IF", "SET", "PRINT", "USE", "EXEC", "EXECUTE", "INSERT",
        "UPDATE", "DELETE",
    ]
    .iter()
    .any(|k| p.kw(k))
}

// ---------------------------------------------------------------- CREATE VIEW

/// View: Name, optionale Spaltenliste, Tokens nach `AS` bis zum Ende des Batches.
#[derive(Debug, Clone)]
pub struct ViewDef {
    pub database: String,
    pub schema: String,
    pub name: String,
    pub columns: Vec<String>,
    pub body: Vec<Token>,
    /// Das ganze Statement als Text, ohne Kommentare (für das LLM).
    pub source_sql: String,
    pub loc: Loc,
}

fn parse_view(p: &mut P, j: usize, db: Option<&str>, loc: &Loc) -> Result<ViewDef, String> {
    let start = p.i;
    p.i = j;
    let name = p.name()?;
    let database = resolve_db(&name, db)?;
    let mut columns = Vec::new();
    if p.sym('(') {
        columns = p.column_list()?;
    }
    if p.kw("WITH") {
        // WITH SCHEMABINDING, VIEW_METADATA …
        p.i += 1;
        while !p.at_end() && !p.kw("AS") {
            p.i += 1;
        }
    }
    p.expect_kw("AS")?;
    let mut body: Vec<Token> = p.t[p.i..].to_vec();
    while body.last().is_some_and(|t| t.is_sym(';')) {
        body.pop();
    }
    if body.is_empty() {
        return Err("View ohne SELECT".into());
    }
    Ok(ViewDef {
        database,
        schema: name.schema.clone().unwrap_or_else(|| "dbo".into()),
        name: name.name,
        columns,
        body,
        source_sql: render_tokens(&p.t[start..]),
        loc: loc.clone(),
    })
}

// ---------------------------------------------------------------- CREATE PROCEDURE

/// Function, Trigger, Synonym oder Sequence: Name und die Tokens danach.
/// Die Regeln je Art lesen den Rest selbst.
#[derive(Debug, Clone)]
pub struct ModuleDef {
    pub kind: ObjectKind,
    pub database: String,
    pub schema: String,
    pub name: String,
    /// Tokens nach dem Namen bis zum Ende des Batches (Function, Trigger)
    /// oder bis `;` bzw. zum nächsten Statement (Synonym, Sequence).
    pub rest: Vec<Token>,
    pub source_sql: String,
    pub loc: Loc,
}

/// Statement-Anfang, der ein Synonym oder eine Sequence beendet.
const NEXT_STMT: &[&str] = &[
    "CREATE", "ALTER", "DROP", "IF", "EXEC", "EXECUTE", "INSERT", "UPDATE", "DELETE", "SELECT",
    "GRANT", "PRINT", "USE", "SET", "DECLARE", "BEGIN",
];

fn parse_module(
    p: &mut P,
    j: usize,
    kind: ObjectKind,
    db: Option<&str>,
    loc: &Loc,
    whole_batch: bool,
) -> Result<ModuleDef, String> {
    let start = p.i;
    p.i = j;
    let name = p.name()?;
    let database = resolve_db(&name, db)?;
    let from = p.i;
    let mut end = p.t.len();
    if !whole_batch {
        for (k, t) in p.t.iter().enumerate().skip(from) {
            if t.is_sym(';') || (k > from && NEXT_STMT.iter().any(|w| t.is_kw(w))) {
                end = k;
                break;
            }
        }
    }
    let rest = p.t[from..end].to_vec();
    let stop = if end < p.t.len() && p.t[end].is_sym(';') {
        end + 1
    } else {
        end
    };
    p.i = stop;
    Ok(ModuleDef {
        kind,
        database,
        schema: name.schema.clone().unwrap_or_else(|| "dbo".into()),
        name: name.name,
        rest,
        source_sql: render_tokens(&p.t[start..end]),
        loc: loc.clone(),
    })
}

/// Procedure: Name, Parameter-Tokens, Rumpf nach `AS` bis zum Ende des Batches.
#[derive(Debug, Clone)]
pub struct ProcDef {
    pub database: String,
    pub schema: String,
    pub name: String,
    /// Tokens zwischen Name und `AS`, ohne äussere Klammern.
    pub params: Vec<Token>,
    pub body: Vec<Token>,
    /// Das ganze Statement als Text, ohne Kommentare (für das LLM).
    pub source_sql: String,
    pub loc: Loc,
}

fn parse_proc(p: &mut P, j: usize, db: Option<&str>, loc: &Loc) -> Result<ProcDef, String> {
    let start = p.i;
    p.i = j;
    let name = p.name()?;
    let database = resolve_db(&name, db)?;
    // Parameter bis `AS` auf Tiefe 0; `WITH RECOMPILE`, `WITH EXECUTE AS …` fallen weg
    let mut params = Vec::new();
    let mut d = 0;
    while !p.at_end() {
        let t = &p.t[p.i];
        if t.is_sym('(') {
            d += 1;
        } else if t.is_sym(')') {
            d -= 1;
        } else if d == 0 && t.is_kw("AS") {
            break;
        } else if d == 0 && t.is_kw("WITH") {
            while !p.at_end() && !p.kw("AS") {
                // `EXECUTE AS OWNER`: dieses AS leitet nicht den Rumpf ein
                let execute_as = (p.kw("EXECUTE") || p.kw("EXEC")) && p.kw_at(p.i + 1, "AS");
                p.i += if execute_as { 2 } else { 1 };
            }
            break;
        }
        params.push(t.clone());
        p.i += 1;
    }
    if params.first().is_some_and(|t| t.is_sym('(')) && params.last().is_some_and(|t| t.is_sym(')'))
    {
        params.remove(0);
        params.pop();
    }
    p.expect_kw("AS")?;
    let body: Vec<Token> = p.t[p.i..].to_vec();
    if body.is_empty() {
        return Err("Procedure ohne Rumpf".into());
    }
    Ok(ProcDef {
        database,
        schema: name.schema.clone().unwrap_or_else(|| "dbo".into()),
        name: name.name,
        params,
        body,
        source_sql: render_tokens(&p.t[start..]),
        loc: loc.clone(),
    })
}

/// Gibt Tokens als lesbares SQL aus: neue Zeile, wo die Quelle eine hatte.
pub fn render_tokens(toks: &[Token]) -> String {
    let mut s = String::new();
    let mut line = toks.first().map(|t| t.line).unwrap_or(0);
    let mut prev: Option<&Token> = None;
    for t in toks {
        if t.line > line {
            s.push('\n');
            line = t.line;
        } else if let Some(pv) = prev {
            let glue = pv.is_sym('(')
                || pv.is_sym('.')
                || t.is_sym(')')
                || t.is_sym(',')
                || t.is_sym('.')
                || (t.is_sym('(') && matches!(pv.kind, TokKind::Word))
                // `<>`, `>=`, `<=`, `!=` kommen als einzelne Zeichen
                || (["<", ">", "!"].contains(&pv.text.as_str())
                    && pv.kind == TokKind::Sym
                    && (t.is_sym('>') || t.is_sym('=')));
            if !glue {
                s.push(' ');
            }
        }
        s.push_str(&render_token(t));
        prev = Some(t);
    }
    s
}

// ---------------------------------------------------------------- MS_Description

/// `EXEC [sys].[sp_addextendedproperty] …`
fn is_extended_property(p: &P) -> bool {
    let mut j = p.i + 1;
    let mut last = None;
    while let Some(t) = p.t.get(j) {
        if t.is_name() {
            last = Some(t.text.clone());
            j += 1;
            if p.t.get(j).is_some_and(|t| t.is_sym('.')) {
                j += 1;
                continue;
            }
        }
        break;
    }
    last.is_some_and(|n| n.eq_ignore_ascii_case("sp_addextendedproperty"))
}

/// Liest die Argumente, benannt (`@name = N'…'`) oder nach Position.
fn parse_extended_property(p: &mut P, db: Option<&str>, loc: &Loc) -> Pending {
    let _ = p.name();
    const ORDER: [&str; 8] = [
        "@name",
        "@value",
        "@level0type",
        "@level0name",
        "@level1type",
        "@level1name",
        "@level2type",
        "@level2name",
    ];
    let mut args: HashMap<String, String> = HashMap::new();
    let mut pos = 0;
    while !p.at_end() {
        let mut key = ORDER.get(pos).map(|s| s.to_string());
        if p.cur()
            .is_some_and(|t| t.kind == TokKind::Word && t.text.starts_with('@'))
            && p.peek(1).is_some_and(|t| t.is_sym('='))
        {
            key = Some(p.t[p.i].text.to_lowercase());
            p.i += 2;
        }
        let Some(t) = p.cur() else { break };
        if !(matches!(t.kind, TokKind::Str | TokKind::Ident | TokKind::Num)
            || t.kind == TokKind::Word)
        {
            break;
        }
        if let Some(k) = key {
            args.insert(k, t.text.clone());
        }
        p.i += 1;
        pos += 1;
        if p.sym(',') {
            p.i += 1;
            continue;
        }
        break;
    }
    let get = |k: &str| args.get(k).map(String::as_str).unwrap_or("");
    // `MS_Description` schreibt das Management Studio, `Description` ist auch üblich
    let beschreibung = ["MS_Description", "Description"]
        .iter()
        .any(|n| get("@name").eq_ignore_ascii_case(n));
    // Ebene 2: nur Spalten; die Beschreibung eines Index gehört nicht an die Tabelle
    let ebene2 = get("@level2type");
    if !beschreibung
        || !get("@level1type").eq_ignore_ascii_case("TABLE")
        || !(ebene2.is_empty()
            || ebene2.eq_ignore_ascii_case("NULL")
            || ebene2.eq_ignore_ascii_case("COLUMN"))
    {
        let ziel: Vec<&str> = ["@level0name", "@level1name", "@level2name"]
            .iter()
            .map(|k| get(k))
            .filter(|n| !n.is_empty() && !n.eq_ignore_ascii_case("NULL"))
            .collect();
        return Pending::Eigenschaft {
            text: format!(
                "Erweiterte Eigenschaft {} für {} nicht übernommen",
                get("@name"),
                if ziel.is_empty() {
                    "die Datenbank".to_owned()
                } else {
                    ziel.join(".")
                }
            ),
            loc: loc.clone(),
        };
    }
    let schema = get("@level0name");
    let column = get("@level2type")
        .eq_ignore_ascii_case("COLUMN")
        .then(|| get("@level2name").to_owned());
    Pending::Comment {
        table: ObjName {
            database: None,
            schema: (!schema.is_empty()).then(|| schema.to_owned()),
            name: get("@level1name").to_owned(),
        },
        db: db.map(str::to_owned),
        column,
        text: get("@value").to_owned(),
        loc: loc.clone(),
    }
}

// ---------------------------------------------------------------- Auflösen

fn apply_elements(t: &mut Table, elements: Vec<Element>, msgs: &mut Vec<String>) {
    for e in elements {
        match e {
            Element::Column(c, cons) => {
                if t.column(&c.name).is_some() {
                    msgs.push(format!("Spalte {} doppelt", c.name));
                }
                t.columns.push(c);
                for k in cons {
                    apply_constraint(t, k, msgs);
                }
            }
            Element::Constraint(k) => apply_constraint(t, k, msgs),
        }
    }
}

fn apply_constraint(t: &mut Table, k: Constraint, msgs: &mut Vec<String>) {
    match k {
        Constraint::PrimaryKey(pk) => {
            if t.primary_key.is_some() {
                msgs.push(format!("zweiter Primary Key auf {}", t.name));
            } else {
                t.primary_key = Some(pk);
            }
        }
        // leere Liste = übersprungener Inline-Index
        Constraint::Unique(u) if u.columns.is_empty() => {}
        Constraint::Unique(u) => t.uniques.push(u),
        Constraint::Foreign(f) => t.foreign_keys.push(f),
        Constraint::Check(c) => t.checks.push(c),
        Constraint::DefaultFor { column, expr } => match t
            .columns
            .iter_mut()
            .find(|c| c.name.eq_ignore_ascii_case(&column))
        {
            Some(c) => c.default = Some(expr),
            None => msgs.push(format!("Default für unbekannte Spalte {column}")),
        },
    }
}

fn resolve(out: &mut Parsed, pending: Vec<Pending>) {
    // Index: (db, schema, name) → Position der ersten Definition
    let mut pos: HashMap<(String, String, String), usize> = HashMap::new();
    for (i, t) in out.tables.iter().enumerate() {
        pos.entry(t.key()).or_insert(i);
    }
    for pd in pending {
        let (name, db, loc) = match &pd {
            Pending::Alter { table, db, loc, .. } => (table, db, loc.clone()),
            Pending::Index { table, db, index } => (table, db, index.loc.clone()),
            Pending::Comment { table, db, loc, .. } => (table, db, loc.clone()),
            Pending::Eigenschaft { text, loc } => {
                out.messages
                    .push(Message::info(Some(loc.clone()), text.clone()));
                continue;
            }
        };
        let Ok(database) = resolve_db(name, db.as_deref()) else {
            out.messages.push(Message::error(
                Some(loc),
                format!("Datenbank für {name} unbekannt"),
            ));
            continue;
        };
        let key = (
            database.to_uppercase(),
            name.schema
                .clone()
                .unwrap_or_else(|| "dbo".into())
                .to_uppercase(),
            name.name.to_uppercase(),
        );
        let Some(&i) = pos.get(&key) else {
            out.messages.push(Message::warn(
                Some(loc),
                format!("Tabelle {name} nicht im Bestand; Änderung ignoriert"),
            ));
            continue;
        };
        let t = &mut out.tables[i];
        match pd {
            Pending::Alter { elements, loc, .. } => {
                let mut msgs = Vec::new();
                apply_elements(t, elements, &mut msgs);
                for m in msgs {
                    out.messages.push(Message::warn(Some(loc.clone()), m));
                }
            }
            Pending::Index { index, .. } => t.indexes.push(index),
            Pending::Eigenschaft { .. } => {}
            Pending::Comment {
                column: None, text, ..
            } => t.comment = Some(text),
            Pending::Comment {
                column: Some(col),
                text,
                loc,
                ..
            } => {
                match t
                    .columns
                    .iter_mut()
                    .find(|c| c.name.eq_ignore_ascii_case(&col))
                {
                    Some(c) => c.comment = Some(text),
                    None => out.messages.push(Message::warn(
                        Some(loc),
                        format!("Beschreibung für unbekannte Spalte {col}"),
                    )),
                }
            }
        }
    }
}

// ---------------------------------------------------------------- Hilfen

fn parse_name_at(p: &P, j: usize) -> Option<(ObjName, usize)> {
    let mut q = P {
        t: p.t,
        i: j,
        file: p.file,
    };
    q.name().ok().map(|n| (n, q.i))
}

/// Gibt ein Token wieder als SQL-Text aus (Strings in `'…'`, Bezeichner in `[…]`).
pub fn render_token(t: &Token) -> String {
    match t.kind {
        TokKind::Str => format!("'{}'", t.text.replace('\'', "''")),
        TokKind::Ident => format!("[{}]", t.text),
        _ => t.text.clone(),
    }
}

struct P<'a> {
    t: &'a [Token],
    i: usize,
    file: &'a str,
}

impl P<'_> {
    fn cur(&self) -> Option<&Token> {
        self.t.get(self.i)
    }
    fn cur_text(&self) -> String {
        self.cur()
            .map(|t| t.text.clone())
            .unwrap_or_else(|| "Ende".into())
    }
    fn peek(&self, n: usize) -> Option<&Token> {
        self.t.get(self.i + n)
    }
    fn at_end(&self) -> bool {
        self.i >= self.t.len()
    }
    fn kw(&self, k: &str) -> bool {
        self.cur().is_some_and(|t| t.is_kw(k))
    }
    fn kw_at(&self, j: usize, k: &str) -> bool {
        self.t.get(j).is_some_and(|t| t.is_kw(k))
    }
    fn sym(&self, c: char) -> bool {
        self.cur().is_some_and(|t| t.is_sym(c))
    }
    fn prev_is_sym(&self, c: char) -> bool {
        self.i > 0 && self.t[self.i - 1].is_sym(c)
    }
    fn loc(&self) -> Loc {
        Loc {
            file: self.file.to_owned(),
            line: self.cur().map(|t| t.line).unwrap_or(0),
        }
    }
    fn loc_prev(&self) -> Loc {
        let line = self
            .t
            .get(self.i.saturating_sub(2))
            .map(|t| t.line)
            .unwrap_or(0);
        Loc {
            file: self.file.to_owned(),
            line,
        }
    }
    fn expect_sym(&mut self, c: char) -> Result<(), String> {
        if self.sym(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("«{c}» erwartet, gefunden «{}»", self.cur_text()))
        }
    }
    fn expect_kw(&mut self, k: &str) -> Result<(), String> {
        if self.kw(k) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("«{k}» erwartet, gefunden «{}»", self.cur_text()))
        }
    }
    fn ident(&mut self) -> Result<String, String> {
        match self.cur() {
            Some(t) if t.is_name() => {
                let s = t.text.clone();
                self.i += 1;
                Ok(s)
            }
            _ => Err(format!("Name erwartet, gefunden «{}»", self.cur_text())),
        }
    }
    /// Name mit bis zu vier Teilen; `db..obj` erlaubt.
    fn name(&mut self) -> Result<ObjName, String> {
        let mut parts: Vec<Option<String>> = vec![Some(self.ident()?)];
        while self.sym('.') {
            self.i += 1;
            if self.sym('.') {
                parts.push(None);
                continue;
            }
            parts.push(Some(self.ident()?));
        }
        let n = parts.len();
        let name = parts[n - 1].clone().ok_or("Objektname fehlt")?;
        let schema = if n >= 2 { parts[n - 2].clone() } else { None };
        let database = if n >= 3 { parts[n - 3].clone() } else { None };
        Ok(ObjName {
            database,
            schema,
            name,
        })
    }
    fn clustered(&mut self) -> Option<bool> {
        if self.kw("CLUSTERED") {
            self.i += 1;
            Some(true)
        } else if self.kw("NONCLUSTERED") {
            self.i += 1;
            Some(false)
        } else {
            None
        }
    }
    /// `(a ASC, b DESC)`
    fn column_list(&mut self) -> Result<Vec<String>, String> {
        self.expect_sym('(')?;
        let mut cols = Vec::new();
        loop {
            cols.push(self.ident()?);
            if self.kw("ASC") || self.kw("DESC") {
                self.i += 1;
            }
            if self.sym(',') {
                self.i += 1;
                continue;
            }
            self.expect_sym(')')?;
            return Ok(cols);
        }
    }
    fn signed_int(&mut self) -> Result<i64, String> {
        let neg = if self.sym('-') {
            self.i += 1;
            true
        } else {
            false
        };
        let t = self.cur().ok_or("Zahl erwartet")?;
        let v: i64 = t
            .text
            .parse()
            .map_err(|_| format!("Zahl erwartet, gefunden «{}»", t.text))?;
        self.i += 1;
        Ok(if neg { -v } else { v })
    }
    /// Überspringt `( … )` inklusive Klammern.
    fn skip_balanced(&mut self) {
        let _ = self.balanced_text();
    }
    /// Liest `( … )` und gibt den Text mit Klammern zurück.
    fn balanced_text(&mut self) -> Result<String, String> {
        if !self.sym('(') {
            return Err(format!("«(» erwartet, gefunden «{}»", self.cur_text()));
        }
        let mut depth = 0;
        let mut s = String::new();
        while let Some(t) = self.cur() {
            let t = t.clone();
            self.i += 1;
            if t.is_sym('(') {
                depth += 1;
            } else if t.is_sym(')') {
                depth -= 1;
            }
            let r = render_token(&t);
            let glue = s.is_empty()
                || s.ends_with('(')
                || t.is_sym(')')
                || t.is_sym(',')
                || (t.is_sym('(') && s.ends_with(|c: char| c.is_alphanumeric() || c == ']'));
            if !glue {
                s.push(' ');
            }
            s.push_str(&r);
            if depth == 0 {
                return Ok(s);
            }
        }
        Err("schliessende Klammer fehlt".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(sql: &str) -> Parsed {
        parse_files(&[SourceFile {
            path: "t.sql".into(),
            text: sql.into(),
            encoding: "UTF-8",
        }])
    }

    #[test]
    fn dml_datenbank_aus_zielname() {
        let p = parse(
            "INSERT INTO [Db7].[dbo].[T] SELECT * FROM [Db7].[dbo].[V]\nGO\n\
             USE Db1\nGO\nUPDATE TOP (10) dbo.U SET a = 1\nGO\nDELETE FROM Db2..W WHERE 1 = 0\nGO\nTRUNCATE TABLE X\nGO\n",
        );
        let d: Vec<(Option<String>, Option<String>)> = p
            .deferred
            .iter()
            .filter(|d| d.kind == ObjectKind::Dml)
            .map(|d| (d.database.clone(), d.name.clone()))
            .collect();
        let s = |x: &str| Some(x.to_string());
        assert_eq!(
            d,
            vec![
                (s("Db7"), s("T")),
                (s("Db1"), s("U")),
                (s("Db2"), s("W")),
                (s("Db1"), s("X")),
            ]
        );
    }

    #[test]
    fn tabelle_mit_alter_und_index() {
        let p = parse(
            "USE [Db1]\nGO\nIF exists (SELECT * FROM sysobjects) DROP TABLE [dbo].[T]\nGO\n\
             CREATE TABLE [dbo].[T](\n [A] [bigint] NOT NULL -- PK\n,[B] [varchar] (15) COLLATE Latin1_General_CI_AS NULL\n\
             ,[C] decimal(10, 2) CONSTRAINT DF_C DEFAULT ((0))\n,[D] int IDENTITY(1,1) NOT NULL\n) ON [DATAFG]\nGO\n\
             ALTER TABLE [Db1].[dbo].[T] WITH NOCHECK ADD CONSTRAINT [PK_T] PRIMARY KEY NONCLUSTERED ([A] ASC) ON [INDEXFG]\nGO\n\
             CREATE UNIQUE INDEX [UX_01] ON [dbo].[T] ([B]) WHERE [B] IS NOT NULL ON [INDEXFG]\nGO\n\
             CREATE VIEW dbo.V AS SELECT 1 AS x\nGO\n",
        );
        assert!(p.messages.is_empty(), "{:?}", p.messages);
        assert_eq!(p.tables.len(), 1);
        let t = &p.tables[0];
        assert_eq!(t.database, "Db1");
        assert_eq!(t.columns.len(), 4);
        assert_eq!(t.columns[1].data_type.to_string(), "varchar(15)");
        assert_eq!(
            t.columns[1].collation.as_deref(),
            Some("Latin1_General_CI_AS")
        );
        assert_eq!(t.columns[2].default.as_deref(), Some("((0))"));
        assert_eq!(
            t.columns[3].identity,
            Some(Identity {
                seed: 1,
                increment: 1
            })
        );
        assert_eq!(t.primary_key.as_ref().unwrap().columns, vec!["A"]);
        assert_eq!(t.indexes.len(), 1);
        assert!(t.indexes[0].unique);
        assert_eq!(t.indexes[0].filter.as_deref(), Some("[B] IS NOT NULL"));
        assert!(p.deferred.is_empty());
        assert_eq!(p.views.len(), 1);
        assert_eq!(p.views[0].name, "V");
        assert_eq!(p.views[0].body[0].text, "SELECT");
        let v =
            parse("USE D\nGO\nCREATE VIEW dbo.W AS SELECT a FROM t WHERE a <> 1 AND b >= 2\nGO\n");
        assert!(
            v.views[0].source_sql.contains("a <> 1 AND b >= 2"),
            "{}",
            v.views[0].source_sql
        );
    }

    #[test]
    fn inline_constraints() {
        let p = parse(
            "CREATE TABLE x.dbo.K (Id int NOT NULL PRIMARY KEY CLUSTERED, Code nvarchar(max) UNIQUE, \
             R int REFERENCES dbo.O(Id), CONSTRAINT CK CHECK (R > 0), F AS (Id * 2) PERSISTED)",
        );
        assert!(p.messages.is_empty(), "{:?}", p.messages);
        let t = &p.tables[0];
        assert_eq!(t.database, "x");
        assert_eq!(t.primary_key.as_ref().unwrap().clustered, Some(true));
        assert_eq!(t.uniques[0].columns, vec!["Code"]);
        assert_eq!(t.columns[1].data_type.args, vec![TypeArg::Max]);
        assert_eq!(t.foreign_keys[0].ref_table.name, "O");
        assert_eq!(t.checks[0].expr, "(R > 0)");
        assert_eq!(t.columns[3].computed.as_deref(), Some("(Id * 2)"));
    }

    #[test]
    fn ms_description() {
        let p = parse(
            "USE D\nGO\nCREATE TABLE dbo.T (A int)\nGO\n\
             EXEC sys.sp_addextendedproperty @name=N'MS_Description', @value=N'Kunden', \
             @level0type=N'SCHEMA', @level0name=N'dbo', @level1type=N'TABLE', @level1name=N'T'\nGO\n\
             EXEC sp_addextendedproperty N'MS_Description', N'Nummer', N'SCHEMA', N'dbo', N'TABLE', N'T', N'COLUMN', N'A'\nGO\n",
        );
        assert!(p.messages.is_empty(), "{:?}", p.messages);
        assert_eq!(p.tables[0].comment.as_deref(), Some("Kunden"));
        assert_eq!(p.tables[0].columns[0].comment.as_deref(), Some("Nummer"));
    }

    #[test]
    fn description_und_andere_eigenschaften() {
        let e = |name: &str, rest: &str| {
            format!(
                "EXECUTE sp_addextendedproperty @name = N'{name}', @value = 'Text', \
                 @level0type = N'SCHEMA', @level0name = N'dbo', @level1type = N'TABLE', @level1name = N'T'{rest};\nGO\n"
            )
        };
        let p = parse(&format!(
            "USE D\nGO\nCREATE TABLE dbo.T (A int)\nGO\n{}{}{}",
            e(
                "Description",
                ", @level2type = N'COLUMN', @level2name = N'A'"
            ),
            e(
                "Description",
                ", @level2type = N'INDEX', @level2name = N'IX'"
            ),
            e("Version", ""),
        ));
        assert_eq!(p.tables[0].columns[0].comment.as_deref(), Some("Text"));
        // Beschreibung eines Index ist keine der Tabelle
        assert_eq!(p.tables[0].comment, None);
        assert_eq!(p.messages.len(), 2, "{:?}", p.messages);
        assert!(p.messages.iter().all(|m| m.level == Level::Info));
        assert!(p.scripts.is_empty(), "{:?}", p.scripts);
    }

    #[test]
    fn columnstore_index() {
        let p = parse(
            "USE D\nGO\nCREATE TABLE dbo.T (A int, B int)\nGO\n\
             CREATE CLUSTERED COLUMNSTORE INDEX CCX ON dbo.T ON [PS_Date] ([A]);\nGO\n\
             CREATE CLUSTERED COLUMNSTORE INDEX CCX2 ON dbo.T;\nGO\n\
             CREATE NONCLUSTERED COLUMNSTORE INDEX NCCX ON dbo.T (A, B);\nGO\n",
        );
        assert!(p.messages.is_empty(), "{:?}", p.messages);
        let ix = &p.tables[0].indexes;
        assert_eq!(ix.len(), 3);
        assert!(ix.iter().all(|i| i.columnstore));
        assert!(ix[0].columns.is_empty());
        assert_eq!(ix[2].columns, vec!["A", "B"]);
        assert!(p.scripts.is_empty());
    }

    #[test]
    fn rechte_sind_kein_skript() {
        let p = parse(
            "USE D\nGO\nCREATE USER U FROM LOGIN U WITH DEFAULT_SCHEMA=dbo;\nGO\n\
             GRANT EXECUTE ON SCHEMA::dbo TO U;\nGO\nGRANT SELECT, INSERT ON dbo.T TO U\nGO\n\
             GRANT SELECT ON dbo.T TO U\nINSERT INTO dbo.T VALUES (1)\nGO\n",
        );
        assert_eq!(p.messages.len(), 3, "{:?}", p.messages);
        assert_eq!(p.scripts.len(), 1, "{:?}", p.scripts);
    }

    #[test]
    fn execute_as_owner() {
        let p = parse(
            "USE D\nGO\nCREATE PROCEDURE dbo.P @a int\nWITH EXECUTE AS OWNER, RECOMPILE\nAS\nBEGIN\nDELETE FROM dbo.T\nEND\nGO\n",
        );
        assert_eq!(p.procs[0].params.len(), 2);
        assert!(p.procs[0].body[0].is_kw("BEGIN"), "{:?}", p.procs[0].body);
    }

    #[test]
    fn ohne_datenbank_fehler() {
        let p = parse("CREATE TABLE T (a int)");
        assert_eq!(p.messages.len(), 1);
        assert_eq!(p.messages[0].level, Level::Fehler);
    }
}
