//! Ausgabe: Ziel-SQL als Dateien, Bericht als Markdown und JSON, Mapping-Datei.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::model::{Level, ObjectKind};
use crate::pipeline::Translation;
use crate::rules::table::Status;

/// Dateiname für einen Objektnamen: alles ausser Buchstaben, Ziffern, `_`, `-`, `$`, `#` wird `_`.
fn file_name(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '_' | '-' | '$' | '#') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Pfad der SQL-Datei einer Tabelle, relativ zum Ausgabeordner.
pub fn table_path(database: &str, table: &str) -> String {
    format!("sql/{}/{}.sql", file_name(database), file_name(table))
}

pub fn write_output(tr: &Translation, out: &Path) -> Result<()> {
    let sql = out.join("sql");
    fs::create_dir_all(&sql).with_context(|| format!("Ordner anlegen: {}", sql.display()))?;

    let mut dbs = String::from("-- Ziel-Datenbanken. Die Eltern-Datenbank muss bestehen.\n");
    for d in &tr.databases {
        dbs.push_str(&d.ddl);
    }
    fs::write(sql.join("00_datenbanken.sql"), dbs)?;

    for t in &tr.tables {
        let p = out.join(table_path(&t.database, &t.name));
        fs::create_dir_all(p.parent().unwrap())?;
        let mut text = String::new();
        if t.status == Status::Manuell {
            text.push_str("-- MANUELL: braucht Nacharbeit, siehe bericht.md\n");
        }
        text.push_str(&t.ddl);
        fs::write(&p, text).with_context(|| format!("Datei schreiben: {}", p.display()))?;
    }

    fs::write(out.join("bericht.json"), serde_json::to_string_pretty(tr)?)?;
    fs::write(
        out.join("mapping.json"),
        serde_json::to_string_pretty(&tr.renames)?,
    )?;
    fs::write(out.join("bericht.md"), markdown(tr))?;
    Ok(())
}

fn status_label(s: Status) -> &'static str {
    match s {
        Status::Ok => "ok",
        Status::Warnung => "Warnung",
        Status::Manuell => "manuell",
    }
}

/// Zählt verschobene Objekte je Datenbank und Art.
pub fn deferred_counts(tr: &Translation) -> BTreeMap<String, BTreeMap<ObjectKind, usize>> {
    let mut m: BTreeMap<String, BTreeMap<ObjectKind, usize>> = BTreeMap::new();
    for d in &tr.deferred {
        let db = d.database.clone().unwrap_or_else(|| "(unbekannt)".into());
        *m.entry(db).or_default().entry(d.kind).or_insert(0) += 1;
    }
    m
}

pub fn markdown(tr: &Translation) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# maigrate – Bericht\n");
    let _ = writeln!(s, "Quelle: {}  ", tr.source);
    let enc: Vec<String> = tr
        .encodings
        .iter()
        .map(|(k, v)| format!("{k}: {v}"))
        .collect();
    let _ = writeln!(s, "Dateien: {} ({})\n", tr.files, enc.join(", "));

    // Übersicht
    let _ = writeln!(s, "## Übersicht\n");
    let _ = writeln!(
        s,
        "| Ziel-Datenbank | Quelle | Tabellen | ok | Warnung | manuell |"
    );
    let _ = writeln!(s, "|---|---|---|---|---|---|");
    for d in &tr.databases {
        let ts: Vec<_> = tr.tables.iter().filter(|t| t.database == d.name).collect();
        let c = |st| ts.iter().filter(|t| t.status == st).count();
        let _ = writeln!(
            s,
            "| {} | {}.{} | {} | {} | {} | {} |",
            d.name,
            d.source,
            d.schema,
            ts.len(),
            c(Status::Ok),
            c(Status::Warnung),
            c(Status::Manuell)
        );
    }
    let total = |st| tr.tables.iter().filter(|t| t.status == st).count();
    let _ = writeln!(
        s,
        "| **Total** | | {} | {} | {} | {} |\n",
        tr.tables.len(),
        total(Status::Ok),
        total(Status::Warnung),
        total(Status::Manuell)
    );

    // Primary Index
    let mut pi: BTreeMap<&str, usize> = BTreeMap::new();
    for t in &tr.tables {
        let k = if t.primary_index.contains("Primary Key") {
            "UPI aus Primary Key"
        } else if t.primary_index.contains("Unique Index")
            || t.primary_index.contains("Unique Constraint")
        {
            "UPI aus Unique Index/Constraint"
        } else if t.primary_index.contains("Konfiguration") {
            "aus Konfiguration"
        } else {
            "NO PRIMARY INDEX"
        };
        *pi.entry(k).or_insert(0) += 1;
    }
    let _ = writeln!(s, "## Primary Index\n");
    let _ = writeln!(s, "| Regel | Tabellen |\n|---|---|");
    for (k, v) in &pi {
        let _ = writeln!(s, "| {k} | {v} |");
    }
    let _ = writeln!(s);

    // Noch nicht übersetzt
    let dc = deferred_counts(tr);
    if !dc.is_empty() {
        let _ = writeln!(s, "## Noch nicht übersetzt (spätere Stufen)\n");
        let _ = writeln!(s, "| Datenbank | Objektart | Anzahl |\n|---|---|---|");
        for (db, m) in &dc {
            for (k, v) in m {
                let _ = writeln!(s, "| {db} | {} | {v} |", k.label());
            }
        }
        let parts: usize = tr.tables.iter().map(|t| t.deferred.len()).sum();
        let _ = writeln!(
            s,
            "\nDazu kommen {parts} Indizes, Foreign Keys und Checks an den Tabellen (Stufe 3).\n"
        );
    }

    // Umbenennungen
    if !tr.renames.is_empty() {
        let _ = writeln!(s, "## Umbenennungen\n");
        let _ = writeln!(
            s,
            "| Art | in | Quelle | Ziel | Grund |\n|---|---|---|---|---|"
        );
        for r in &tr.renames {
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} | {} |",
                r.kind, r.scope, r.source, r.target, r.reason
            );
        }
        let _ = writeln!(s);
    }

    // Allgemeine Meldungen
    let general: Vec<_> = tr
        .messages
        .iter()
        .filter(|m| m.level >= Level::Warnung)
        .collect();
    if !general.is_empty() {
        let _ = writeln!(s, "## Meldungen beim Lesen\n");
        for m in general {
            let loc = m
                .loc
                .as_ref()
                .map(|l| format!(" ({l})"))
                .unwrap_or_default();
            let _ = writeln!(s, "- **{:?}**{loc}: {}", m.level, m.text);
        }
        let _ = writeln!(s);
    }

    // Tabellen mit Warnung oder manuell
    let todo: Vec<_> = tr
        .tables
        .iter()
        .filter(|t| t.status != Status::Ok)
        .collect();
    if !todo.is_empty() {
        let _ = writeln!(s, "## Tabellen mit Warnung oder Nacharbeit\n");
        for t in todo {
            let _ = writeln!(
                s,
                "### {}.{} – {}\n",
                t.database,
                t.name,
                status_label(t.status)
            );
            let _ = writeln!(s, "Quelle: `{}`  ", t.loc);
            let _ = writeln!(s, "Ziel: `{}`\n", table_path(&t.database, &t.name));
            for m in t.messages.iter().filter(|m| m.level >= Level::Warnung) {
                let _ = writeln!(s, "- {:?}: {}", m.level, m.text);
            }
            let _ = writeln!(s);
        }
    }

    // Alle Tabellen
    let _ = writeln!(s, "## Alle Tabellen\n");
    let _ = writeln!(
        s,
        "| Tabelle | Status | Primary Index | später |\n|---|---|---|---|"
    );
    for t in &tr.tables {
        let _ = writeln!(
            s,
            "| {}.{} | {} | {} | {} |",
            t.database,
            t.name,
            status_label(t.status),
            t.primary_index,
            t.deferred.len()
        );
    }
    s
}
