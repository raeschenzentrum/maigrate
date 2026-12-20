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
    /// Functions (SQL-UDF), Trigger, Sequences, Synonyme ohne eigene View.
    pub objects: Vec<crate::rules::objects::TargetObject>,
    /// Skripte (Updates, Ladeprozesse), je Datei.
    pub scripts: Vec<crate::rules::script::TargetScript>,
    pub deferred: Vec<Deferred>,
    pub renames: Vec<Rename>,
    /// Meldungen ohne Bezug zu einer Tabelle (Parser, Duplikate).
    pub messages: Vec<Message>,
    /// Datenbanken in Lineage-Reihenfolge (Quelle vor Ziel), siehe `lineage`.
    pub db_order: Vec<String>,
}

impl Translation {
    /// Quell-Datenbank zu einer Ziel-Datenbank.
    pub fn source_db(&self, target: &str) -> String {
        self.databases
            .iter()
            .find(|d| d.name.eq_ignore_ascii_case(target))
            .map_or_else(|| target.to_owned(), |d| d.source.clone())
    }

    /// Objekte je Quell-Datenbank und Art: `(Datenbank, Art, Anzahl)`, sortiert.
    pub fn inhalt(&self) -> Vec<(String, String, usize)> {
        let mut m: BTreeMap<(String, String), usize> = BTreeMap::new();
        let mut add =
            |db: &str, art: &str| *m.entry((db.to_owned(), art.to_owned())).or_default() += 1;
        for t in &self.tables {
            add(&t.source_database, "Tabelle");
        }
        for v in &self.views {
            add(&v.source_database, "View");
        }
        for p in &self.procs {
            add(&p.source_database, "Procedure");
        }
        for o in &self.objects {
            add(&o.source_database, o.kind.label());
        }
        for s in &self.scripts {
            add(&self.source_db(&s.database), "Skript");
        }
        m.into_iter().map(|((d, a), n)| (d, a, n)).collect()
    }

    /// Nur die gewählten Datenbanken und Arten behalten (siehe [`crate::config::Auswahl`]).
    pub fn auswahl(&mut self, a: &crate::config::Auswahl) {
        let db_ok = |db: &str| {
            a.datenbanken.is_empty() || a.datenbanken.iter().any(|x| x.eq_ignore_ascii_case(db))
        };
        let art_ok =
            |art: &str| a.arten.is_empty() || a.arten.iter().any(|x| x.eq_ignore_ascii_case(art));
        if a.datenbanken.is_empty() && a.arten.is_empty() {
            return;
        }
        let script_dbs: Vec<String> = self
            .scripts
            .iter()
            .map(|s| self.source_db(&s.database))
            .collect();
        let mut i = 0;
        self.scripts.retain(|_| {
            let ok = art_ok("Skript") && db_ok(&script_dbs[i]);
            i += 1;
            ok
        });
        self.tables
            .retain(|t| art_ok("Tabelle") && db_ok(&t.source_database));
        self.views
            .retain(|v| art_ok("View") && db_ok(&v.source_database));
        self.procs
            .retain(|p| art_ok("Procedure") && db_ok(&p.source_database));
        self.objects
            .retain(|o| art_ok(o.kind.label()) && db_ok(&o.source_database));
        self.databases.retain(|d| db_ok(&d.source));
        let keep: Vec<String> = self
            .databases
            .iter()
            .map(|d| d.name.to_uppercase())
            .collect();
        self.db_order.retain(|d| keep.contains(&d.to_uppercase()));
    }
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
        .chain(parsed.modules.iter().map(|v| (&v.database, &v.schema)))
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

    // Quelltext je Datei, für die Gegenüberstellung MS SQL / Teradata bei Tabellen
    let text_of: HashMap<&str, &str> = files
        .iter()
        .map(|f| (f.path.as_str(), f.text.as_str()))
        .collect();
    let mut out_tables = Vec::new();
    for t in &tables {
        let target_db = &db_target[&(t.database.to_uppercase(), t.schema.to_uppercase())];
        let mut tt = translate_table(t, target_db, cfg, &mut renames);
        if let Some(full) = text_of.get(t.loc.file.as_str()) {
            // Ab der Zeile mit CREATE TABLE; der Prolog (SET, USE, DROP) davor gehört nicht dazu
            let start: usize = full
                .split_inclusive('\n')
                .take(t.loc.line.saturating_sub(1) as usize)
                .map(str::len)
                .sum();
            let src = &full[start.min(full.len())..];
            // Sehr grosse Dateien (Sammelskripte) nicht ganz übernehmen
            tt.source_sql = if src.len() > 200_000 {
                format!(
                    "{}\n-- … gekürzt, ganze Datei: {}",
                    &src[..src.floor_char_boundary(200_000)],
                    t.loc.file
                )
            } else {
                (*src).to_owned()
            };
        }
        out_tables.push(tt);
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
    // Spalten mit Typ DECIMAL je Quelltabelle, für `/` (U29)
    let mut dec_cols: HashMap<(String, String, String), std::collections::HashSet<String>> =
        HashMap::new();
    for t in &parsed.tables {
        dec_cols.entry(t.key()).or_insert_with(|| {
            t.columns
                .iter()
                .filter(|c| crate::rules::view::is_dec_type(&c.data_type.name))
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
                is_function: false,
                text_cols: text_cols.get(&key).cloned().unwrap_or_default(),
                dec_cols: dec_cols.get(&key).cloned().unwrap_or_default(),
            },
        );
    }
    // Functions, Synonyme, Trigger, Sequences: Functions und Synonyme brauchen Katalog-
    // Einträge, bevor Views übersetzt werden; Table-Functions ohne Parameter und Synonyme
    // auf Tabellen oder Views werden selbst Views.
    use crate::parse::ModuleDef;
    use crate::rules::objects::{self as objs, FunctionShape};
    let key3 = |d: &str, s: &str, n: &str| (d.to_uppercase(), s.to_uppercase(), n.to_uppercase());
    let mut extra_views: Vec<crate::parse::ViewDef> = Vec::new();
    let mut scalar_funcs: Vec<(&ModuleDef, String, String, objs::ScalarParts)> = Vec::new();
    let mut out_objects: Vec<objs::TargetObject> = Vec::new();
    let mut proc_synonyms: Vec<(&ModuleDef, (String, String, String))> = Vec::new();
    let view_keys: std::collections::HashSet<(String, String, String)> = parsed
        .views
        .iter()
        .map(|v| key3(&v.database, &v.schema, &v.name))
        .collect();
    let proc_keys: std::collections::HashSet<(String, String, String)> = parsed
        .procs
        .iter()
        .map(|v| key3(&v.database, &v.schema, &v.name))
        .collect();
    let mut func_target: HashMap<(String, String, String), Target> = HashMap::new();
    let mut seen_modules: std::collections::HashSet<(ObjectKind, String, String, String)> =
        Default::default();
    for m in &parsed.modules {
        if !seen_modules.insert((
            m.kind,
            m.database.to_uppercase(),
            m.schema.to_uppercase(),
            m.name.to_uppercase(),
        )) {
            messages.push(Message::info(
                Some(m.loc.clone()),
                format!(
                    "{} {}.{} doppelt definiert, erste Definition gilt",
                    m.kind.label(),
                    m.database,
                    m.name
                ),
            ));
            continue;
        }
        let db = db_target[&(m.database.to_uppercase(), m.schema.to_uppercase())].clone();
        let (name, why) = crate::rules::names::target_name(&m.name);
        if let Some(r) = why {
            renames.push(Rename {
                kind: m.kind.label(),
                scope: format!("{}.{}", m.database, m.schema),
                source: m.name.clone(),
                target: name.clone(),
                reason: r,
            });
        }
        if m.kind != ObjectKind::Function {
            continue;
        }
        match objs::function_shape(&m.rest) {
            Some(FunctionShape::Scalar(parts)) => {
                let t = Target {
                    database: db.clone(),
                    name: name.clone(),
                    is_function: true,
                    ..Default::default()
                };
                cat.insert(&m.database, &m.schema, &m.name, t.clone());
                func_target.insert(key3(&m.database, &m.schema, &m.name), t);
                scalar_funcs.push((m, db, name, parts));
            }
            Some(FunctionShape::InlineTable { params, select }) if params.is_empty() => {
                extra_views.push(objs::inline_table_view(m, &select));
            }
            Some(FunctionShape::InlineTable { .. }) => {
                cat.insert_ohne_ziel(&m.database, &m.schema, &m.name);
                out_objects.push(objs::manual_function(
                m,
                &db,
                &name,
                "Table-Function mit Parametern: Teradata kennt keine (Ersatz: View, Filter beim Aufrufer)",
            ));
            }
            Some(FunctionShape::MultiTable) => {
                cat.insert_ohne_ziel(&m.database, &m.schema, &m.name);
                out_objects.push(objs::manual_function(
                m,
                &db,
                &name,
                "Table-Function mit mehreren Statements (RETURNS @t TABLE): Teradata kennt keine",
            ));
            }
            None => out_objects.push(objs::manual_function(
                m,
                &db,
                &name,
                "Kopf der Function nicht lesbar",
            )),
        }
    }
    for m in parsed
        .modules
        .iter()
        .filter(|m| m.kind == ObjectKind::Synonym)
    {
        let db = db_target[&(m.database.to_uppercase(), m.schema.to_uppercase())].clone();
        match objs::synonym_target(m) {
            Err(e) => out_objects.push(objs::synonym_object(m, &db, None, Some(e))),
            Ok(tg) => {
                let k = key3(&tg.0, &tg.1, &tg.2);
                let is_rel = cat.get(&tg.0, &tg.1, &tg.2).is_some_and(|t| !t.is_function)
                    || view_keys.contains(&k)
                    || extra_views
                        .iter()
                        .any(|v| key3(&v.database, &v.schema, &v.name) == k);
                if is_rel {
                    extra_views.push(objs::synonym_view(m, &tg));
                } else if let Some(t) = func_target.get(&k).cloned() {
                    let note = format!(
                        "zeigt auf Function {}.{}; Aufrufe gehen direkt dorthin",
                        t.database, t.name
                    );
                    cat.insert(&m.database, &m.schema, &m.name, t);
                    out_objects.push(objs::synonym_object(m, &db, Some(note), None));
                } else if proc_keys.contains(&k) {
                    proc_synonyms.push((m, tg));
                } else {
                    out_objects.push(objs::synonym_object(
                        m,
                        &db,
                        None,
                        Some(format!("Ziel fehlt im Bestand: {}.{}.{}", tg.0, tg.1, tg.2)),
                    ));
                }
            }
        }
    }
    let mut seen_views: HashMap<(String, String, String), Loc> = HashMap::new();
    let mut views_src = Vec::new();
    for v in parsed.views.iter().chain(extra_views.iter()) {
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
            func_refs: r.func_refs,
        });
    }
    out_views.sort_by_key(|v| (v.database.to_uppercase(), v.name.to_uppercase()));

    // Skalare Functions, Trigger, Sequences: jetzt ist der Katalog vollständig
    for (m, db, name, parts) in &scalar_funcs {
        out_objects.push(objs::translate_scalar_function(
            m, db, name, parts, &cat, cfg,
        ));
    }
    for m in &parsed.modules {
        let db = db_target[&(m.database.to_uppercase(), m.schema.to_uppercase())].clone();
        let name = crate::rules::names::target_name(&m.name).0;
        match m.kind {
            ObjectKind::Trigger => {
                out_objects.push(objs::translate_trigger(m, &db, &name, &cat, cfg))
            }
            ObjectKind::Sequence => out_objects.push(objs::translate_sequence(m, &db, &name)),
            _ => {}
        }
    }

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
    // Synonyme auf Procedures: Aufrufe gehen direkt auf das Ziel
    for (m, tg) in &proc_synonyms {
        let db = db_target[&(m.database.to_uppercase(), m.schema.to_uppercase())].clone();
        if let Some(t) = pcat.get(&tg.0, &tg.1, &tg.2).cloned() {
            let note = format!(
                "zeigt auf Procedure {}.{}; Aufrufe gehen direkt dorthin",
                t.0, t.1
            );
            pcat.insert(&m.database, &m.schema, &m.name, t);
            out_objects.push(objs::synonym_object(m, &db, Some(note), None));
        }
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
            func_refs: r.func_refs,
            notes: r.notes,
        });
    }
    out_procs.sort_by_key(|v| (v.database.to_uppercase(), v.name.to_uppercase()));

    // Skripte: Batches je Datei, in Reihenfolge
    let mut by_file: BTreeMap<&str, Vec<&crate::parse::ScriptBatch>> = BTreeMap::new();
    for b in &parsed.scripts {
        by_file.entry(b.file.as_str()).or_default().push(b);
    }
    let target_db = |src: &str| {
        db_target
            .get(&(src.to_uppercase(), "DBO".to_owned()))
            .cloned()
    };
    // Tabellen aus SELECT … INTO vorab in den Katalog
    for b in &parsed.scripts {
        for (d, sch, n) in crate::rules::script::select_into_targets(b) {
            if cat.get(&d, &sch, &n).is_none() {
                let tdb = target_db(&d).unwrap_or_else(|| d.clone());
                cat.insert(
                    &d,
                    &sch,
                    &n,
                    Target {
                        database: tdb,
                        name: crate::rules::names::target_name(&n).0,
                        ..Default::default()
                    },
                );
            }
        }
    }
    let out_scripts: Vec<crate::rules::script::TargetScript> = by_file
        .iter()
        .map(|(f, bs)| crate::rules::script::translate_script(f, bs, &target_db, &cat, &pcat, cfg))
        .collect();
    // DML in Skript-Dateien ist übersetzt, nicht mehr offen
    let script_files: std::collections::HashSet<&str> = by_file.keys().copied().collect();
    let deferred: Vec<Deferred> = parsed
        .deferred
        .into_iter()
        .filter(|d| !(d.kind == ObjectKind::Dml && script_files.contains(d.loc.file.as_str())))
        .collect();

    let mut tr = Translation {
        source: source.describe(),
        files: files.len(),
        encodings,
        databases,
        tables: out_tables,
        views: out_views,
        procs: out_procs,
        objects: {
            out_objects.sort_by_key(|o| (o.database.to_uppercase(), o.name.to_uppercase()));
            out_objects
        },
        scripts: out_scripts,
        deferred,
        renames,
        messages,
        db_order: Vec::new(),
    };
    // Lineage: jeder Abschnitt beim Einspielen läuft von der ersten bis zur letzten Datenbank
    tr.db_order = crate::lineage::sort(&mut tr);
    Ok(tr)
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
