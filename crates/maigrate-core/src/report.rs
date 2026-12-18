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

    // Views nach den Regeln; deploy überschreibt sie mit der eingespielten Fassung
    for v in &tr.views {
        write_view(out, v, &v.sql, "regel", None)?;
    }
    for p in &tr.procs {
        write_proc(out, p, &p.sql, "regel", None)?;
    }
    for o in &tr.objects {
        write_object(out, o)?;
    }
    for s in &tr.scripts {
        write_script(out, s)?;
    }

    fs::write(out.join("bericht.json"), serde_json::to_string_pretty(tr)?)?;
    fs::write(
        out.join("mapping.json"),
        serde_json::to_string_pretty(&tr.renames)?,
    )?;
    fs::write(out.join("bericht.md"), markdown(tr))?;
    // U9/U16: fehlende Objekte nach Wirkung
    let miss = crate::missing::analyse(tr);
    fs::write(
        out.join("fehlende_objekte.md"),
        crate::missing::markdown(&miss),
    )?;
    fs::write(
        out.join("fehlende_objekte.json"),
        serde_json::to_string_pretty(&miss)?,
    )?;
    // Aufrufstellen fehlender oder weggelassener Procedures, für die Rückfragen im Chat
    let rb = crate::rules::book::active();
    let procs: std::collections::BTreeSet<String> = miss
        .iter()
        .filter(|m| m.art == "Procedure")
        .map(|m| m.name.rsplit('.').next().unwrap_or(&m.name).to_uppercase())
        .chain(rb.file.procedure.calls.keys().map(|k| k.to_uppercase()))
        .collect();
    let calls = crate::missing::aufrufe(tr, &|n| procs.contains(n));
    fs::write(
        out.join("aufrufe.json"),
        serde_json::to_string_pretty(&calls)?,
    )?;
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

/// Pfad der SQL-Datei einer View, relativ zum Ausgabeordner.
pub fn view_path(database: &str, view: &str) -> String {
    format!("sql/{}/views/{}.sql", file_name(database), file_name(view))
}

/// Schreibt eine View mit Kopf: Quelle, Herkunft, offene Punkte.
pub fn write_view(
    out: &Path,
    v: &crate::rules::view::TargetView,
    sql: &str,
    origin: &str,
    note: Option<&str>,
) -> Result<()> {
    let p = out.join(view_path(&v.database, &v.name));
    fs::create_dir_all(p.parent().unwrap())?;
    let mut text = format!(
        "-- Quelle: {}.{}.{} ({})\n-- Herkunft: {origin}\n",
        v.source_database, v.source_schema, v.source_name, v.loc
    );
    if !v.missing.is_empty() {
        text.push_str(&format!(
            "-- MANUELL: Objekt fehlt im Bestand: {}\n",
            v.missing.join(", ")
        ));
    }
    if origin == "regel" && !v.llm_reasons.is_empty() {
        text.push_str(&format!("-- OFFEN (LLM): {}\n", v.llm_reasons.join("; ")));
    }
    if let Some(n) = note {
        text.push_str(&format!("-- {n}\n"));
    }
    text.push_str(sql);
    text.push_str(";\n");
    fs::write(&p, text).with_context(|| format!("Datei schreiben: {}", p.display()))?;
    Ok(())
}

/// Pfad der SQL-Datei einer Procedure, relativ zum Ausgabeordner.
pub fn proc_path(database: &str, name: &str) -> String {
    format!(
        "sql/{}/procedures/{}.sql",
        file_name(database),
        file_name(name)
    )
}

/// Schreibt eine Procedure mit Kopf: Quelle, Herkunft, offene Punkte, Hinweise.
pub fn write_proc(
    out: &Path,
    v: &crate::rules::proc::TargetProc,
    sql: &str,
    origin: &str,
    note: Option<&str>,
) -> Result<()> {
    let p = out.join(proc_path(&v.database, &v.name));
    fs::create_dir_all(p.parent().unwrap())?;
    let mut text = format!(
        "-- Quelle: {}.{}.{} ({})\n-- Herkunft: {origin}\n",
        v.source_database, v.source_schema, v.source_name, v.loc
    );
    if !v.missing.is_empty() {
        text.push_str(&format!(
            "-- MANUELL: Objekt fehlt im Bestand: {}\n",
            v.missing.join(", ")
        ));
    }
    if origin == "regel" && !v.llm_reasons.is_empty() {
        text.push_str(&format!("-- OFFEN (LLM): {}\n", v.llm_reasons.join("; ")));
    }
    for n in &v.notes {
        text.push_str(&format!("-- Hinweis: {n}\n"));
    }
    if let Some(n) = note {
        text.push_str(&format!("-- {n}\n"));
    }
    text.push_str(sql.trim_end());
    if !sql.trim_end().ends_with(';') {
        text.push(';');
    }
    text.push('\n');
    fs::write(&p, text).with_context(|| format!("Datei schreiben: {}", p.display()))?;
    Ok(())
}

/// Ordner je Objektart.
fn object_dir(k: ObjectKind) -> &'static str {
    match k {
        ObjectKind::Function => "functions",
        ObjectKind::Trigger => "triggers",
        ObjectKind::Synonym => "synonyms",
        ObjectKind::Sequence => "sequences",
        _ => "other",
    }
}

/// Pfad der SQL-Datei einer Function, eines Triggers usw., relativ zum Ausgabeordner.
pub fn object_path(o: &crate::rules::objects::TargetObject) -> String {
    format!(
        "sql/{}/{}/{}.sql",
        file_name(&o.database),
        object_dir(o.kind),
        file_name(&o.name)
    )
}

/// Schreibt Function, Trigger, Synonym oder Sequence mit Kopf; ohne SQL nur der Kopf
/// und die Quelle als Kommentar.
pub fn write_object(out: &Path, o: &crate::rules::objects::TargetObject) -> Result<()> {
    let p = out.join(object_path(o));
    fs::create_dir_all(p.parent().unwrap())?;
    let mut text = format!(
        "-- Quelle: {}.{}.{} ({})\n-- {}\n",
        o.source_database,
        o.source_schema,
        o.source_name,
        o.loc,
        o.kind.label()
    );
    for m in &o.manual {
        text.push_str(&format!("-- MANUELL: {m}\n"));
    }
    if !o.missing.is_empty() {
        text.push_str(&format!(
            "-- MANUELL: Objekt fehlt im Bestand: {}\n",
            o.missing.join(", ")
        ));
    }
    if !o.llm_reasons.is_empty() {
        text.push_str(&format!("-- OFFEN: {}\n", o.llm_reasons.join("; ")));
    }
    for n in &o.notes {
        text.push_str(&format!("-- Hinweis: {n}\n"));
    }
    if o.sql.is_empty() {
        text.push_str("-- Quelle:\n");
        for l in o.source_sql.lines() {
            text.push_str(&format!("--   {l}\n"));
        }
    }
    for s in &o.sql {
        text.push_str(s.trim_end());
        text.push_str(";\n");
    }
    fs::write(&p, text).with_context(|| format!("Datei schreiben: {}", p.display()))?;
    Ok(())
}

/// Pfad eines Skripts: `sql/<db>/skripte/<datei>.sql`.
pub fn script_path(s: &crate::rules::script::TargetScript) -> String {
    let name = s.file.rsplit('/').next().unwrap_or(&s.file);
    let stem = name
        .strip_suffix(".sql")
        .or_else(|| name.strip_suffix(".SQL"))
        .unwrap_or(name);
    format!(
        "sql/{}/skripte/{}.sql",
        file_name(if s.database.is_empty() {
            "ohne_datenbank"
        } else {
            &s.database
        }),
        file_name(stem)
    )
}

/// Schreibt ein Skript: je Batch Kopf mit Zeile, Art, offenen Punkten, dann die Statements.
pub fn write_script(out: &Path, s: &crate::rules::script::TargetScript) -> Result<()> {
    let p = out.join(script_path(s));
    fs::create_dir_all(p.parent().unwrap())?;
    let mut text = format!(
        "-- Quelle: {}\n-- Skript, Stand nach den Regeln: {}. mAIgrate führt Skripte nicht aus.\n",
        s.file,
        status_label(s.status)
    );
    for b in &s.batches {
        text.push_str(&format!("\n-- Batch ab Zeile {}", b.loc.line));
        if b.mode == "procedure" {
            text.push_str(" (temporäre Procedure)");
        }
        text.push('\n');
        if !b.missing.is_empty() {
            text.push_str(&format!(
                "-- MANUELL: Objekt fehlt: {}\n",
                b.missing.join(", ")
            ));
        }
        if !b.llm_reasons.is_empty() {
            text.push_str(&format!("-- OFFEN: {}\n", b.llm_reasons.join("; ")));
        }
        for n in &b.notes {
            text.push_str(&format!("-- Hinweis: {n}\n"));
        }
        for q in &b.sql {
            text.push_str(q.trim_end());
            text.push('\n');
        }
    }
    fs::write(&p, text).with_context(|| format!("Datei schreiben: {}", p.display()))?;
    Ok(())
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
    if tr.db_order.len() > 1 {
        let _ = writeln!(
            s,
            "Reihenfolge der Datenbanken (Lineage, Quelle vor Ziel): {}\n",
            tr.db_order.join(" → ")
        );
    }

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

    // Views
    if !tr.views.is_empty() {
        let c = |st| tr.views.iter().filter(|v| v.status == st).count();
        let _ = writeln!(s, "## Views\n");
        let _ = writeln!(s, "| Stand nach den Regeln | Views |\n|---|---|");
        let _ = writeln!(s, "| fertig über Regeln | {} |", c(Status::Ok));
        let _ = writeln!(s, "| braucht LLM | {} |", c(Status::Warnung));
        let _ = writeln!(s, "| Objekt fehlt im Bestand | {} |", c(Status::Manuell));
        let mut why: BTreeMap<String, usize> = BTreeMap::new();
        for r in tr.views.iter().flat_map(|v| &v.llm_reasons) {
            *why.entry(r.clone()).or_insert(0) += 1;
        }
        if !why.is_empty() {
            let _ = writeln!(s, "\n| Grund für LLM | Views |\n|---|---|");
            for (k, v) in &why {
                let _ = writeln!(s, "| {k} | {v} |");
            }
        }
        let mut miss: BTreeMap<String, usize> = BTreeMap::new();
        for m in tr.views.iter().flat_map(|v| &v.missing) {
            *miss.entry(m.clone()).or_insert(0) += 1;
        }
        if !miss.is_empty() {
            let _ = writeln!(s, "\n| Fehlendes Objekt | Views |\n|---|---|");
            for (k, v) in &miss {
                let _ = writeln!(s, "| {k} | {v} |");
            }
        }
        let _ = writeln!(s);
    }

    // Skripte
    if !tr.scripts.is_empty() {
        let batches: Vec<&crate::rules::script::TargetBatch> =
            tr.scripts.iter().flat_map(|s| &s.batches).collect();
        let ok = batches
            .iter()
            .filter(|b| b.llm_reasons.is_empty() && b.missing.is_empty())
            .count();
        let _ = writeln!(s, "## Skripte\n");
        let _ = writeln!(
            s,
            "| | Anzahl |\n|---|---|\n| Skripte | {} |\n| Batches | {} |\n| davon über Regeln | {} |\n| davon temporäre Procedure | {} |\n",
            tr.scripts.len(),
            batches.len(),
            ok,
            batches.iter().filter(|b| b.mode == "procedure").count()
        );
        let mut m: BTreeMap<String, usize> = BTreeMap::new();
        for b in &batches {
            for r in b.llm_reasons.iter().chain(&b.missing) {
                *m.entry(r.clone()).or_insert(0) += 1;
            }
        }
        if !m.is_empty() {
            let _ = writeln!(s, "| Offen | Batches |\n|---|---|");
            for (k, v) in &m {
                let _ = writeln!(s, "| {} | {v} |", k.replace('|', "\\|"));
            }
            let _ = writeln!(s);
        }
    }

    // Functions, Trigger, Synonyme, Sequences
    if !tr.objects.is_empty() {
        let _ = writeln!(s, "## Functions, Trigger, Synonyme, Sequences\n");
        let _ = writeln!(s, "| Objekt | Art | Stand | Grund |\n|---|---|---|---|");
        for o in &tr.objects {
            let why: Vec<String> = o
                .manual
                .iter()
                .cloned()
                .chain(o.missing.iter().map(|m| format!("fehlt: {m}")))
                .chain(o.llm_reasons.iter().map(|m| format!("offen: {m}")))
                .chain(o.notes.iter().cloned())
                .collect();
            let _ = writeln!(
                s,
                "| {}.{} | {} | {} | {} |",
                o.database,
                o.name,
                o.kind.label(),
                status_label(o.status),
                why.join("; ").replace('|', "\\|")
            );
        }
        let _ = writeln!(s);
    }

    // Procedures
    if !tr.procs.is_empty() {
        let c = |st| tr.procs.iter().filter(|v| v.status == st).count();
        let _ = writeln!(s, "## Procedures\n");
        let _ = writeln!(s, "| Stand nach den Regeln | Procedures |\n|---|---|");
        let _ = writeln!(s, "| fertig über Regeln | {} |", c(Status::Ok));
        let _ = writeln!(s, "| braucht LLM | {} |", c(Status::Warnung));
        let _ = writeln!(s, "| Objekt fehlt im Bestand | {} |", c(Status::Manuell));
        let count = |it: &mut dyn Iterator<Item = &String>| {
            let mut m: BTreeMap<String, usize> = BTreeMap::new();
            for r in it {
                *m.entry(r.clone()).or_insert(0) += 1;
            }
            m
        };
        for (title, m) in [
            (
                "Grund für LLM",
                count(&mut tr.procs.iter().flat_map(|v| &v.llm_reasons)),
            ),
            (
                "Fehlendes Objekt",
                count(&mut tr.procs.iter().flat_map(|v| &v.missing)),
            ),
            (
                "Hinweis",
                count(&mut tr.procs.iter().flat_map(|v| &v.notes)),
            ),
        ] {
            if !m.is_empty() {
                let _ = writeln!(s, "\n| {title} | Procedures |\n|---|---|");
                for (k, v) in &m {
                    let _ = writeln!(s, "| {k} | {v} |");
                }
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
    if !rep.views.is_empty() {
        let ok = rep.views.iter().filter(|v| v.ok).count();
        let llm = rep
            .views
            .iter()
            .filter(|v| v.ok && v.origin == "llm")
            .count();
        let _ = writeln!(s, "## Views\n");
        let _ = writeln!(s, "| Ergebnis | Views |\n|---|---|");
        let _ = writeln!(s, "| eingespielt über Regeln | {} |", ok - llm);
        let _ = writeln!(s, "| eingespielt über LLM | {llm} |");
        let _ = writeln!(
            s,
            "| Fehler | {} |",
            rep.views
                .iter()
                .filter(|v| v.note.is_none() && !v.ok)
                .count()
        );
        let mut why: BTreeMap<String, usize> = BTreeMap::new();
        for v in rep.views.iter().filter_map(|v| v.note.as_ref()) {
            let k = v.split(':').next().unwrap_or(v).to_owned();
            *why.entry(format!("nicht gesendet: {k}")).or_insert(0) += 1;
        }
        for (k, v) in &why {
            let _ = writeln!(s, "| {k} | {v} |");
        }
        let _ = writeln!(s, "\nLLM-Aufrufe (ohne Cache): {}\n", rep.llm_calls);
        let repaired: Vec<_> = rep
            .views
            .iter()
            .filter(|v| v.ok && v.attempts > 1)
            .collect();
        if !repaired.is_empty() {
            let _ = writeln!(
                s,
                "Nach Reparatur eingespielt: {}\n",
                repaired
                    .iter()
                    .map(|v| format!("{} ({} Versuche)", v.object, v.attempts))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
    if !rep.procs.is_empty() {
        let ok = rep.procs.iter().filter(|v| v.ok).count();
        let llm = rep
            .procs
            .iter()
            .filter(|v| v.ok && v.origin == "llm")
            .count();
        let _ = writeln!(s, "## Procedures\n");
        let _ = writeln!(s, "| Ergebnis | Procedures |\n|---|---|");
        let _ = writeln!(s, "| eingespielt über Regeln | {} |", ok - llm);
        let _ = writeln!(s, "| eingespielt über LLM | {llm} |");
        let _ = writeln!(
            s,
            "| Fehler | {} |",
            rep.procs
                .iter()
                .filter(|v| v.note.is_none() && !v.ok)
                .count()
        );
        let mut why: BTreeMap<String, usize> = BTreeMap::new();
        for v in rep.procs.iter().filter_map(|v| v.note.as_ref()) {
            let k = v.split(':').next().unwrap_or(v).to_owned();
            *why.entry(format!("nicht gesendet: {k}")).or_insert(0) += 1;
        }
        for (k, v) in &why {
            let _ = writeln!(s, "| {k} | {v} |");
        }
        let secs: f64 = rep.procs.iter().map(|v| v.llm_secs).sum();
        let _ = writeln!(s, "\nLLM-Zeit für Procedures: {secs:.0} s\n");
    }
    // U14: fachliche Prüfung der LLM-Fassungen
    let reviewed: Vec<_> = rep
        .views
        .iter()
        .chain(&rep.procs)
        .filter(|v| v.review.is_some())
        .collect();
    if !reviewed.is_empty() {
        let open: Vec<_> = reviewed
            .iter()
            .filter(|v| v.review.as_ref().is_some_and(|b| !b.is_empty()))
            .collect();
        let _ = writeln!(
            s,
            "## Fachliche Prüfung der LLM-Fassungen\n\nTeradata prüft nur Syntax und Namen. \
             mAIgrate vergleicht jede LLM-Fassung mit der Regel-Fassung (Spalten, Objekte, \
             Literale, Joins, Filter, UNION) und fragt das LLM ein zweites Mal. \
             Geprüft: {}, ohne Befund: {}, fachlich prüfen: {}.\n",
            reviewed.len(),
            reviewed.len() - open.len(),
            open.len()
        );
        for v in open {
            let _ = writeln!(s, "- **{}**", v.object);
            for b in v.review.as_ref().unwrap() {
                let _ = writeln!(s, "  - {b}");
            }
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
