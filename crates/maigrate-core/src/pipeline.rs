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
#[derive(Debug, Serialize)]
pub struct Translation {
    pub source: String,
    pub files: usize,
    /// Anzahl Dateien je Encoding.
    pub encodings: BTreeMap<String, usize>,
    pub databases: Vec<TargetDatabase>,
    pub tables: Vec<TargetTable>,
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
    for t in &tables {
        db_keys
            .entry((t.database.to_uppercase(), t.schema.to_uppercase()))
            .or_insert((t.database.clone(), t.schema.clone()));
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

    Ok(Translation {
        source: source.describe(),
        files: files.len(),
        encodings,
        databases,
        tables: out_tables,
        deferred: parsed.deferred,
        renames,
        messages,
    })
}
