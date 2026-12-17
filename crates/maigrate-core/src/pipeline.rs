//! Ablauf Stufe 1: einlesen → parsen → regelbasiert übersetzen.

use std::collections::{BTreeMap, HashMap};

use anyhow::Result;
use serde::Serialize;

use crate::config::Config;
use crate::model::*;
use crate::parse::parse_files;
use crate::rules::table::{
    Rename, TargetDatabase, TargetTable, translate_database, translate_table,
};
use crate::source::Source;

/// Ergebnis einer Übersetzung.
#[derive(Debug, Serialize, Default)]
pub struct Translation {
    pub source: String,
    pub files: usize,
    /// Anzahl Dateien je Encoding.
    pub encodings: BTreeMap<String, usize>,
    pub databases: Vec<TargetDatabase>,
    pub tables: Vec<TargetTable>,
    pub views: Vec<crate::rules::view::TargetView>,
    pub procs: Vec<crate::rules::proc::TargetProc>,
    pub deferred: Vec<Deferred>,
    pub renames: Vec<Rename>,
    /// Meldungen ohne Bezug zu einer Tabelle (Parser, Duplikate).
    pub messages: Vec<Message>,
}

pub fn translate(source: &dyn Source, cfg: &Config) -> Result<Translation> {
    let files = source.files()?;
    let mut encodings = BTreeMap::new();
    for f in &files {
        *encodings.entry(f.encoding.to_string()).or_insert(0) += 1;
    }
    let parsed = parse_files(&files);
    let mut messages = parsed.messages;

    // Duplikate: erste Definition gilt
    let mut seen: HashMap<(String, String, String), usize> = HashMap::new();
    let mut tables: Vec<&Table> = Vec::new();
    for t in &parsed.tables {
        if let Some(&i) = seen.get(&t.key()) {
            let first: &Table = tables[i];
            let same = first.columns == t.columns;
            let text = if same {
                format!(
                    "Tabelle {}.{} doppelt definiert (gleiche Spalten), erste Definition in {} gilt",
                    t.database, t.name, first.loc
                )
            } else {
                format!(
                    "Tabelle {}.{} doppelt definiert mit abweichenden Spalten, erste Definition in {} gilt",
                    t.database, t.name, first.loc
                )
            };
            messages.push(if same {
                Message::info(Some(t.loc.clone()), text)
            } else {
                Message::warn(Some(t.loc.clone()), text)
            });
            continue;
        }
        seen.insert(t.key(), tables.len());
        tables.push(t);
    }

    // Datenbankname aus USE muss im Pfad vorkommen. Sonst weicht der Export von der Quelle ab.
    let mut db_paths: BTreeMap<String, (String, usize)> = BTreeMap::new();
    for t in &tables {
        let in_path = t
            .loc
            .file
            .split('/')
            .any(|seg| seg.eq_ignore_ascii_case(&t.database));
        if !in_path {
            let e = db_paths
                .entry(t.database.clone())
                .or_insert((t.loc.file.clone(), 0));
            e.1 += 1;
        }
    }
    for (db, (example, n)) in db_paths {
        messages.push(Message::warn(
            None,
            format!("Datenbank {db} (aus USE) steht bei {n} Tabellen nicht im Pfad, z. B. {example}; Zielname folgt USE"),
        ));
    }

    let mut renames = Vec::new();
    // Datenbanken: (db, schema), sortiert
    let mut db_keys: BTreeMap<(String, String), (String, String)> = BTreeMap::new();
    for (db, schema) in tables
        .iter()
        .map(|t| (&t.database, &t.schema))
        .chain(parsed.views.iter().map(|v| (&v.database, &v.schema)))
        .chain(parsed.procs.iter().map(|v| (&v.database, &v.schema)))
    {
        db_keys
            .entry((db.to_uppercase(), schema.to_uppercase()))
            .or_insert((db.clone(), schema.clone()));
    }
    let mut databases = Vec::new();
    let mut db_target: HashMap<(String, String), String> = HashMap::new();
    for (k, (db, schema)) in &db_keys {
        let d = translate_database(db, schema, cfg, &mut renames);
        db_target.insert(k.clone(), d.name.clone());
        databases.push(d);
    }

    let mut out_tables = Vec::new();
    for t in &tables {
        let target_db = &db_target[&(t.database.to_uppercase(), t.schema.to_uppercase())];
        out_tables.push(translate_table(t, target_db, cfg, &mut renames));
    }
    out_tables.sort_by_key(|a| (a.database.to_uppercase(), a.name.to_uppercase()));
    resolve_foreign_keys(&mut out_tables);

    // Views: Katalog aller Zielobjekte, dann Regeln
    use crate::rules::view::{Catalog, Target, TargetView, translate_view};
    let mut cat = Catalog::default();
    // Spalten mit Text-Typ je Quelltabelle (erste Definition), für `+` in Views
    let mut text_cols: HashMap<(String, String, String), std::collections::HashSet<String>> =
        HashMap::new();
    for t in &parsed.tables {
        text_cols.entry(t.key()).or_insert_with(|| {
            t.columns
                .iter()
                .filter(|c| is_text_type(&c.data_type.name))
                .map(|c| c.name.to_uppercase())
                .collect()
        });
    }
    for t in &out_tables {
        let key = (
            t.source_database.to_uppercase(),
            t.source_schema.to_uppercase(),
            t.source_name.to_uppercase(),
        );
        cat.insert(
            &t.source_database,
            &t.source_schema,
            &t.source_name,
            Target {
                database: t.database.clone(),
                name: t.name.clone(),
                is_view: false,
                text_cols: text_cols.get(&key).cloned().unwrap_or_default(),
            },
        );
    }
    let mut seen_views: HashMap<(String, String, String), Loc> = HashMap::new();
    let mut views_src = Vec::new();
    for v in &parsed.views {
        let k = (
            v.database.to_uppercase(),
            v.schema.to_uppercase(),
            v.name.to_uppercase(),
        );
        if let Some(first) = seen_views.get(&k) {
            messages.push(Message::info(
                Some(v.loc.clone()),
                format!(
                    "View {}.{} doppelt definiert, erste Definition in {first} gilt",
                    v.database, v.name
                ),
            ));
            continue;
        }
        seen_views.insert(k, v.loc.clone());
        let db = db_target[&(v.database.to_uppercase(), v.schema.to_uppercase())].clone();
        let (name, why) = crate::rules::names::target_name(&v.name);
        if let Some(r) = why {
            renames.push(Rename {
                kind: "View",
                scope: format!("{}.{}", v.database, v.schema),
                source: v.name.clone(),
                target: name.clone(),
                reason: r,
            });
        }
        if cat.get(&v.database, &v.schema, &v.name).is_some() {
            messages.push(Message::error(
                Some(v.loc.clone()),
                format!(
                    "View {}.{} heisst gleich wie eine Tabelle",
                    v.database, v.name
                ),
            ));
            continue;
        }
        cat.insert(
            &v.database,
            &v.schema,
            &v.name,
            Target {
                database: db.clone(),
                name: name.clone(),
                is_view: true,
                ..Default::default()
            },
        );
        views_src.push((v, db, name));
    }
    // Textspalten der Views, bis sich nichts mehr ändert (Views auf Views)
    for _ in 0..10 {
        let mut changed = false;
        for (v, _, _) in &views_src {
            let cols = crate::rules::view::view_text_cols(v, &cat, cfg);
            changed |= cat.set_text_cols(&v.database, &v.schema, &v.name, cols);
        }
        if !changed {
            break;
        }
    }
    let mut out_views: Vec<TargetView> = Vec::new();
    for (v, db, name) in views_src {
        let r = translate_view(v, &db, &name, &cat, cfg);
        let status = if !r.missing.is_empty() {
            crate::rules::table::Status::Manuell
        } else if !r.llm.is_empty() {
            crate::rules::table::Status::Warnung
        } else {
            crate::rules::table::Status::Ok
        };
        out_views.push(TargetView {
            source_database: v.database.clone(),
            source_schema: v.schema.clone(),
            source_name: v.name.clone(),
            database: db,
            name,
            loc: v.loc.clone(),
            status,
            sql: r.sql,
            source_sql: v.source_sql.clone(),
            llm_reasons: r.llm,
            missing: r.missing,
            view_refs: r.view_refs,
            table_refs: r.table_refs,
        });
    }
    out_views.sort_by_key(|v| (v.database.to_uppercase(), v.name.to_uppercase()));

    // Procedures: zuerst alle Namen, damit Aufrufe aufgelöst werden können
    use crate::rules::proc::{ProcCatalog, TargetProc, proc_target_name, translate_proc};
    let mut pcat = ProcCatalog::default();
    let mut procs_src = Vec::new();
    let mut seen_procs: HashMap<(String, String, String), Loc> = HashMap::new();
    for p in &parsed.procs {
        let k = (
            p.database.to_uppercase(),
            p.schema.to_uppercase(),
            p.name.to_uppercase(),
        );
        if let Some(first) = seen_procs.get(&k) {
            messages.push(Message::info(
                Some(p.loc.clone()),
                format!(
                    "Procedure {}.{} doppelt definiert, erste Definition in {first} gilt",
                    p.database, p.name
                ),
            ));
            continue;
        }
        seen_procs.insert(k, p.loc.clone());
        let db = db_target[&(p.database.to_uppercase(), p.schema.to_uppercase())].clone();
        let name = proc_target_name(&p.name);
        if name != p.name {
            renames.push(Rename {
                kind: "Procedure",
                scope: format!("{}.{}", p.database, p.schema),
                source: p.name.clone(),
                target: name.clone(),
                reason: format!("{} ist in Teradata reserviert", p.name.to_uppercase()),
            });
        }
        pcat.insert(&p.database, &p.schema, &p.name, (db.clone(), name.clone()));
        procs_src.push((p, db, name));
    }
    let mut out_procs: Vec<TargetProc> = Vec::new();
    for (p, db, name) in procs_src {
        let r = translate_proc(p, &db, &name, &cat, &pcat, cfg);
        let status = if !r.missing.is_empty() {
            crate::rules::table::Status::Manuell
        } else if !r.llm.is_empty() {
            crate::rules::table::Status::Warnung
        } else {
            crate::rules::table::Status::Ok
        };
        out_procs.push(TargetProc {
            source_database: p.database.clone(),
            source_schema: p.schema.clone(),
            source_name: p.name.clone(),
            database: db,
            name,
            loc: p.loc.clone(),
            status,
            sql: r.sql,
            source_sql: p.source_sql.clone(),
            llm_reasons: r.llm,
            missing: r.missing,
            view_refs: r.view_refs,
            table_refs: r.table_refs,
            proc_refs: r.proc_refs,
            notes: r.notes,
        });
    }
    out_procs.sort_by_key(|v| (v.database.to_uppercase(), v.name.to_uppercase()));

    Ok(Translation {
        source: source.describe(),
        files: files.len(),
        encodings,
        databases,
        tables: out_tables,
        views: out_views,
        procs: out_procs,
        deferred: parsed.deferred,
        renames,
        messages,
    })
}

/// Macht aus den Foreign Keys der Quelle Soft-RI-Constraints im Ziel.
/// Die Eltern-Tabelle muss im Bestand sein und darf nicht `manuell` sein.
fn resolve_foreign_keys(tables: &mut [TargetTable]) {
    let key = |db: &str, schema: &str, name: &str| {
        (
            db.to_uppercase(),
            schema.to_uppercase(),
            name.to_uppercase(),
        )
    };
    let pos: HashMap<(String, String, String), usize> = tables
        .iter()
        .enumerate()
        .map(|(i, t)| (key(&t.source_database, &t.source_schema, &t.source_name), i))
        .collect();

    for i in 0..tables.len() {
        let fks = std::mem::take(&mut tables[i].source_fks);
        for (n, fk) in fks.iter().enumerate() {
            let child = &tables[i];
            let pdb = fk
                .ref_table
                .database
                .clone()
                .unwrap_or_else(|| child.source_database.clone());
            let psch = fk.ref_table.schema.clone().unwrap_or_else(|| "dbo".into());
            let label = fk.name.clone().unwrap_or_else(|| "(ohne Name)".into());
            let Some(&j) = pos.get(&key(&pdb, &psch, &fk.ref_table.name)) else {
                tables[i].deferred.push(format!(
                    "Foreign Key {label}: Eltern-Tabelle nicht im Bestand ({})",
                    fk.ref_table
                ));
                continue;
            };
            let parent = &tables[j];
            if parent.status == crate::rules::table::Status::Manuell {
                tables[i].deferred.push(format!(
                    "Foreign Key {label}: Eltern-Tabelle braucht Nacharbeit"
                ));
                continue;
            }
            let parent_cols_src = if fk.ref_columns.is_empty() {
                parent.source_pk.clone()
            } else {
                fk.ref_columns.clone()
            };
            let map = |m: &std::collections::BTreeMap<String, String>,
                       cols: &[String]|
             -> Option<Vec<String>> {
                cols.iter()
                    .map(|c| m.get(&c.to_uppercase()).cloned())
                    .collect()
            };
            let (Some(columns), Some(parent_columns)) = (
                map(&child.column_map, &fk.columns),
                map(&parent.column_map, &parent_cols_src),
            ) else {
                tables[i]
                    .deferred
                    .push(format!("Foreign Key {label}: Spalte fehlt"));
                continue;
            };
            if columns.len() != parent_columns.len() || columns.is_empty() {
                tables[i]
                    .deferred
                    .push(format!("Foreign Key {label}: Spaltenzahl passt nicht"));
                continue;
            }
            let name = crate::rules::extras::object_name(
                &fk.name
                    .clone()
                    .unwrap_or_else(|| format!("FK_{}_{}", child.name, n + 1)),
            );
            let extra = crate::rules::extras::Extra::ForeignKey {
                name,
                columns,
                parent_database: parent.database.clone(),
                parent_table: parent.name.clone(),
                parent_columns,
            };
            tables[i].extras.push(extra);
        }
    }
}

/// Text-Typ in MS SQL (Name in Kleinbuchstaben).
fn is_text_type(name: &str) -> bool {
    matches!(
        name,
        "char" | "varchar" | "nchar" | "nvarchar" | "text" | "ntext" | "sysname"
    )
}
