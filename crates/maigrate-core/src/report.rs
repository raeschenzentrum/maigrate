//! Ausgabe: Ziel-SQL als Dateien, Bericht als Markdown und JSON, Mapping-Datei.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::model::{Level, ObjectKind};
use crate::pipeline::Translation;
use crate::rules::extras::Extra;
use crate::rules::table::Status;

/// Eltern-Tabelle unter ihrem Zielnamen.
fn same_parent(db: &str, t: &str) -> (String, String) {
    (db.to_owned(), t.to_owned())
}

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
        for x in t.extras.iter().filter(|x| !x.is_fk()) {
            text.push_str(&x.sql(&t.database, &t.name, &same_parent));
            text.push_str(";\n");
        }
        fs::write(&p, text).with_context(|| format!("Datei schreiben: {}", p.display()))?;
    }

    // Foreign Keys zuletzt, weil die Eltern-Tabellen bestehen müssen
    let mut fks = String::from("-- Foreign Keys (Soft-RI). Erst nach allen Tabellen einspielen.\n");
    for t in &tr.tables {
        for x in t.extras.iter().filter(|x| x.is_fk()) {
            fks.push_str(&x.sql(&t.database, &t.name, &same_parent));
            fks.push_str(";\n");
        }
    }
    fs::write(sql.join("90_foreign_keys.sql"), fks)?;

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
        let _ = writeln!(s);
    }

    // Stufe 3: Teile an den Tabellen
    let mut made: BTreeMap<String, usize> = BTreeMap::new();
    for x in tr.tables.iter().flat_map(|t| &t.extras) {
        let k = match x {
            Extra::Index { unique: true, .. } => "Unique Index (USI)",
            Extra::Index { .. } => "Nonunique Index (NUSI)",
            Extra::Unique { .. } => "Unique Constraint",
            Extra::Check { .. } => "Check Constraint",
            Extra::TableComment { .. } | Extra::ColumnComment { .. } => "Kommentar",
            Extra::ForeignKey { .. } => "Foreign Key (Soft-RI)",
        };
        *made.entry(k.into()).or_insert(0) += 1;
    }
    let mut left: BTreeMap<String, usize> = BTreeMap::new();
    for d in tr.tables.iter().flat_map(|t| &t.deferred) {
        // Grund nach dem letzten Doppelpunkt, ohne Einzelheiten
        let why = d.rsplit(": ").next().unwrap_or(d);
        let why = why.split(" (").next().unwrap_or(why);
        let kind = d.split(' ').next().unwrap_or("");
        let kind = if d.starts_with("Unique Index") {
            "Unique Index"
        } else if d.starts_with("Foreign Key") {
            "Foreign Key"
        } else if d.starts_with("Unique Constraint") {
            "Unique Constraint"
        } else {
            kind
        };
        *left.entry(format!("{kind}: {why}")).or_insert(0) += 1;
    }
    if !made.is_empty() || !left.is_empty() {
        let _ = writeln!(s, "## Indizes, Constraints, Kommentare\n");
        let _ = writeln!(s, "| Umgesetzt | Anzahl |\n|---|---|");
        for (k, v) in &made {
            let _ = writeln!(s, "| {k} | {v} |");
        }
        if !left.is_empty() {
            let _ = writeln!(s, "\n| Nicht umgesetzt | Anzahl |\n|---|---|");
            for (k, v) in &left {
                let _ = writeln!(s, "| {k} | {v} |");
            }
        }
        let _ = writeln!(s);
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
        "| Tabelle | Status | Primary Index | Teile | nicht umgesetzt |\n|---|---|---|---|---|"
    );
    for t in &tr.tables {
        let _ = writeln!(
            s,
            "| {}.{} | {} | {} | {} | {} |",
            t.database,
            t.name,
            status_label(t.status),
            t.primary_index,
            t.extras.len(),
            t.deferred.len()
        );
    }
    s
}

/// Schreibt das Ergebnis von Prüfung oder Einspielen als Markdown und JSON.
pub fn write_run(rep: &crate::deploy::RunReport, out: &Path, base: &str) -> Result<()> {
    fs::create_dir_all(out)?;
    fs::write(
        out.join(format!("{base}.json")),
        serde_json::to_string_pretty(rep)?,
    )?;
    fs::write(out.join(format!("{base}.md")), run_markdown(rep))?;
    Ok(())
}

pub fn run_markdown(rep: &crate::deploy::RunReport) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# maigrate – {}\n", rep.kind);
    if rep.dry_run {
        let _ = writeln!(s, "**Trockenlauf:** nichts an Teradata gesendet.\n");
    }
    if let Some(a) = &rep.aborted {
        let _ = writeln!(s, "## Abgebrochen\n");
        for l in a.lines() {
            let _ = writeln!(s, "- {l}");
        }
        let _ = writeln!(s);
    }
    let executed = rep.steps.iter().filter(|x| x.executed).count();
    let _ = writeln!(
        s,
        "Statements: {} geplant, {executed} gesendet, {} ok, {} mit Fehler. Nicht gesendet (manuell): {}.\n",
        rep.steps.len(),
        rep.count(true),
        rep.steps.iter().filter(|x| !x.ok).count(),
        rep.skipped.len()
    );

    // Fehler nach Teradata-Nummer
    let failed: Vec<_> = rep.steps.iter().filter(|x| !x.ok).collect();
    if !failed.is_empty() {
        let mut by: BTreeMap<String, usize> = BTreeMap::new();
        for f in &failed {
            let k = match (&f.error, f.lint.first()) {
                (Some(e), _) => match e.code {
                    Some(c) => format!("{c}: {}", e.message.chars().take(80).collect::<String>()),
                    None => e.message.chars().take(80).collect(),
                },
                (None, Some(l)) => format!("statisch: {l}"),
                _ => "unbekannt".into(),
            };
            *by.entry(k).or_insert(0) += 1;
        }
        let _ = writeln!(s, "## Fehler nach Art\n\n| Fehler | Anzahl |\n|---|---|");
        for (k, v) in &by {
            let _ = writeln!(s, "| {} | {v} |", k.replace('|', "\\|"));
        }
        let _ = writeln!(s, "\n## Fehler im Einzelnen\n");
        for f in &failed {
            let why = f
                .error
                .as_ref()
                .map(|e| e.to_string())
                .unwrap_or_else(|| f.lint.join("; "));
            let _ = writeln!(
                s,
                "### {} – {}\n\n{why}\n\n```sql\n{}\n```\n",
                f.object,
                f.action,
                f.sql.trim_end()
            );
        }
    }
    if !rep.verify.is_empty() {
        let _ = writeln!(s, "## Abgleich mit dem Katalog\n");
        for v in &rep.verify {
            let _ = writeln!(s, "- {v}");
        }
        let _ = writeln!(s);
    } else if rep.kind == "Einspielen" && !rep.dry_run && rep.aborted.is_none() {
        let _ = writeln!(
            s,
            "## Abgleich mit dem Katalog\n\nAlle angelegten Tabellen mit den erwarteten Spalten gefunden.\n"
        );
    }
    if !rep.skipped.is_empty() {
        let _ = writeln!(s, "## Nicht gesendet\n");
        for k in &rep.skipped {
            let _ = writeln!(s, "- {k}");
        }
        let _ = writeln!(s);
    }
    let _ = writeln!(
        s,
        "## Alle Statements\n\n| Objekt | Aktion | Ergebnis |\n|---|---|---|"
    );
    for x in &rep.steps {
        let r = if !x.executed && x.ok {
            "geplant"
        } else if x.ok {
            "ok"
        } else {
            "Fehler"
        };
        let _ = writeln!(s, "| {} | {} | {r} |", x.object, x.action);
    }
    s
}
