//! Stufe 2: Ziel-SQL auf Teradata prüfen und einspielen.
//!
//! - [`check`] legt jede Tabelle in einer Prüf-Datenbank an und löscht sie gleich wieder.
//! - [`deploy`] legt die Ziel-Datenbanken und Tabellen an. Bestehende Objekte führen zum
//!   Abbruch, ausser mit `replace`. Datenbanken, die nicht unter der Eltern-Datenbank
//!   liegen, fasst maigrate nie an.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use anyhow::Result;
use serde::Serialize;

use crate::config::Config;
use crate::lint::{lint, strip_comments};
use crate::pipeline::Translation;
use crate::rules::extras::Extra;
use crate::rules::names::{MAX_NAME_LEN, ident};
use crate::rules::table::{Status, TargetTable};
use crate::td::{Executor, TdError, lit};

#[derive(Debug, Clone, Serialize)]
pub struct Step {
    /// Objekt, z. B. `MG_DB.TABELLE`.
    pub object: String,
    /// Was getan wurde: `CREATE DATABASE`, `CREATE TABLE`, `DROP TABLE` …
    pub action: String,
    pub sql: String,
    /// `false` bei `--dry-run` oder wenn die statische Prüfung das Senden verhindert hat.
    pub executed: bool,
    pub ok: bool,
    pub error: Option<TdError>,
    /// Befunde der statischen Prüfung.
    pub lint: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct RunReport {
    /// `Prüfung` oder `Einspielen`.
    pub kind: String,
    pub dry_run: bool,
    pub replace: bool,
    /// Grund für einen Abbruch vor jeder Änderung.
    pub aborted: Option<String>,
    pub steps: Vec<Step>,
    /// Tabellen, die nicht gesendet wurden (Status manuell).
    pub skipped: Vec<String>,
    /// Abweichungen beim Abgleich nach dem Einspielen.
    pub verify: Vec<String>,
}

impl RunReport {
    pub fn count(&self, ok: bool) -> usize {
        self.steps
            .iter()
            .filter(|s| s.executed && s.ok == ok)
            .count()
    }
}

fn up(s: &str) -> String {
    s.to_uppercase()
}

/// Führt ein Statement aus und hält das Ergebnis fest.
fn run(
    exec: &mut dyn Executor,
    rep: &mut RunReport,
    object: &str,
    action: &str,
    sql: String,
    dry_run: bool,
) -> Result<bool> {
    let findings = lint(&sql);
    let mut step = Step {
        object: object.to_owned(),
        action: action.to_owned(),
        sql: sql.clone(),
        executed: false,
        ok: findings.is_empty(),
        error: None,
        lint: findings,
    };
    if step.ok && !dry_run {
        step.executed = true;
        match exec.exec(&sql)? {
            Ok(_) => {}
            Err(e) => {
                step.ok = false;
                step.error = Some(e);
            }
        }
    }
    let ok = step.ok;
    rep.steps.push(step);
    Ok(ok)
}

/// Datenbanken mit Owner: Name (gross) → Owner (gross).
fn databases(
    exec: &mut dyn Executor,
    names: &[String],
) -> Result<Result<HashMap<String, String>, TdError>> {
    if names.is_empty() {
        return Ok(Ok(HashMap::new()));
    }
    let list: Vec<String> = names.iter().map(|n| lit(n)).collect();
    let sql = format!(
        "SELECT TRIM(DatabaseName) AS db, TRIM(OwnerName) AS owner FROM DBC.DatabasesV WHERE DatabaseName IN ({})",
        list.join(", ")
    );
    Ok(exec.exec(&sql)?.map(|rows| {
        rows.into_iter()
            .filter_map(|r| {
                Some((
                    up(r.get("db")?.as_deref()?),
                    up(r.get("owner")?.as_deref().unwrap_or("")),
                ))
            })
            .collect()
    }))
}

/// Objekte in Datenbanken: Datenbank (gross) → Namen (gross).
fn objects(
    exec: &mut dyn Executor,
    dbs: &[String],
) -> Result<Result<HashMap<String, BTreeSet<String>>, TdError>> {
    let mut out: HashMap<String, BTreeSet<String>> = HashMap::new();
    if dbs.is_empty() {
        return Ok(Ok(out));
    }
    let list: Vec<String> = dbs.iter().map(|n| lit(n)).collect();
    let sql = format!(
        "SELECT TRIM(DatabaseName) AS db, TRIM(TableName) AS t FROM DBC.TablesV WHERE DatabaseName IN ({})",
        list.join(", ")
    );
    match exec.exec(&sql)? {
        Ok(rows) => {
            for r in rows {
                if let (Some(Some(d)), Some(Some(t))) = (r.get("db"), r.get("t")) {
                    out.entry(up(d)).or_default().insert(up(t));
                }
            }
            Ok(Ok(out))
        }
        Err(e) => Ok(Err(e)),
    }
}

/// Sorgt für die Eltern-Datenbank. `Err(text)` heisst Abbruch.
fn ensure_parent(
    exec: &mut dyn Executor,
    cfg: &Config,
    rep: &mut RunReport,
    dry_run: bool,
) -> Result<Result<(), String>> {
    let parent = &cfg.target.parent_database;
    let found = match databases(exec, std::slice::from_ref(parent))? {
        Ok(m) => m,
        Err(e) => return Ok(Err(format!("Katalog lesen: {e}"))),
    };
    if found.contains_key(&up(parent)) {
        return Ok(Ok(()));
    }
    if cfg.target.parent_from.is_empty() {
        return Ok(Err(format!(
            "Eltern-Datenbank {parent} fehlt; anlegen oder [target] parent_from setzen"
        )));
    }
    let sql = format!(
        "CREATE DATABASE {} FROM {} AS PERM = {}",
        ident(parent),
        ident(&cfg.target.parent_from),
        cfg.target.parent_perm_space
    );
    if run(exec, rep, parent, "CREATE DATABASE", sql, dry_run)? {
        Ok(Ok(()))
    } else {
        Ok(Err(format!(
            "Eltern-Datenbank {parent} liess sich nicht anlegen"
        )))
    }
}

fn sendable(t: &TargetTable) -> bool {
    t.status != Status::Manuell
}

/// Prüft jede Tabelle in der Prüf-Datenbank: anlegen, dann löschen.
pub fn check(tr: &Translation, cfg: &Config, exec: &mut dyn Executor) -> Result<RunReport> {
    let mut rep = RunReport {
        kind: "Prüfung".into(),
        ..Default::default()
    };
    if let Err(e) = ensure_parent(exec, cfg, &mut rep, false)? {
        rep.aborted = Some(e);
        return Ok(rep);
    }
    let chk = cfg.target.check_database.clone();
    let parent = up(&cfg.target.parent_database);
    match databases(exec, std::slice::from_ref(&chk))? {
        Err(e) => {
            rep.aborted = Some(format!("Katalog lesen: {e}"));
            return Ok(rep);
        }
        Ok(m) => match m.get(&up(&chk)) {
            Some(owner) if owner != &parent => {
                rep.aborted = Some(format!(
                    "Prüf-Datenbank {chk} gehört {owner}, nicht {parent}"
                ));
                return Ok(rep);
            }
            Some(_) => {
                // Reste eines abgebrochenen Laufs entfernen
                run(
                    exec,
                    &mut rep,
                    &chk,
                    "DELETE DATABASE",
                    format!("DELETE DATABASE {} ALL", ident(&chk)),
                    false,
                )?;
            }
            None => {
                let sql = format!(
                    "CREATE DATABASE {} FROM {} AS PERM = {}",
                    ident(&chk),
                    ident(&cfg.target.parent_database),
                    cfg.target.check_perm_space
                );
                if !run(exec, &mut rep, &chk, "CREATE DATABASE", sql, false)? {
                    rep.aborted = Some(format!("Prüf-Datenbank {chk} liess sich nicht anlegen"));
                    return Ok(rep);
                }
            }
        },
    }
    // Alle Tabellen anlegen, dann die Teile, dann Foreign Keys; am Schluss alles löschen.
    let mut created: Vec<(&TargetTable, String, String)> = Vec::new();
    for (i, t) in tr.tables.iter().enumerate() {
        let object = format!("{}.{}", t.database, t.name);
        if !sendable(t) {
            rep.skipped.push(object);
            continue;
        }
        let name: String = format!("C{i:04}_{}", t.name)
            .chars()
            .take(MAX_NAME_LEN)
            .collect();
        let sql = strip_comments(&t.create_sql(&chk, &name));
        let sql = sql.trim_end().trim_end_matches(';').to_owned();
        if run(exec, &mut rep, &object, "CREATE TABLE", sql, false)? {
            created.push((t, chk.clone(), name));
        }
    }
    apply_extras(exec, &mut rep, &created, false)?;
    run(
        exec,
        &mut rep,
        &chk,
        "DELETE DATABASE",
        format!("DELETE DATABASE {} ALL", ident(&chk)),
        false,
    )?;
    Ok(rep)
}

/// Legt Indizes, Constraints und Kommentare an, danach die Foreign Keys.
/// `created`: Tabelle mit Datenbank und Name, unter denen sie angelegt wurde.
/// Ein Foreign Key wird nur gesendet, wenn auch die Eltern-Tabelle angelegt wurde.
fn apply_extras(
    exec: &mut dyn Executor,
    rep: &mut RunReport,
    created: &[(&TargetTable, String, String)],
    dry_run: bool,
) -> Result<()> {
    let names: HashMap<(String, String), (String, String)> = created
        .iter()
        .map(|(t, d, n)| ((up(&t.database), up(&t.name)), (d.clone(), n.clone())))
        .collect();
    let parent = |d: &str, t: &str| -> (String, String) {
        names
            .get(&(up(d), up(t)))
            .cloned()
            .unwrap_or_else(|| (d.to_owned(), t.to_owned()))
    };
    for fk_pass in [false, true] {
        for (t, d, n) in created {
            for x in t.extras.iter().filter(|x| x.is_fk() == fk_pass) {
                let object = format!("{}.{}", t.database, t.name);
                if let Extra::ForeignKey {
                    parent_database,
                    parent_table,
                    ..
                } = x
                    && !names.contains_key(&(up(parent_database), up(parent_table))) {
                        rep.skipped.push(format!(
                            "{object}: {} (Eltern-Tabelle nicht angelegt)",
                            x.label()
                        ));
                        continue;
                    }
                run(
                    exec,
                    rep,
                    &object,
                    &x.label(),
                    x.sql(d, n, &parent),
                    dry_run,
                )?;
            }
        }
    }
    Ok(())
}

/// Spielt Datenbanken und Tabellen ein.
pub fn deploy(
    tr: &Translation,
    cfg: &Config,
    exec: &mut dyn Executor,
    replace: bool,
    dry_run: bool,
) -> Result<RunReport> {
    let mut rep = RunReport {
        kind: "Einspielen".into(),
        dry_run,
        replace,
        ..Default::default()
    };
    let parent = up(&cfg.target.parent_database);
    let db_names: Vec<String> = tr.databases.iter().map(|d| d.name.clone()).collect();

    // Bestand lesen
    let existing = match databases(exec, &db_names)? {
        Ok(m) => m,
        Err(e) => {
            rep.aborted = Some(format!("Katalog lesen: {e}"));
            return Ok(rep);
        }
    };
    let ours: Vec<String> = existing.keys().cloned().collect();
    let objs = match objects(exec, &ours)? {
        Ok(m) => m,
        Err(e) => {
            rep.aborted = Some(format!("Katalog lesen: {e}"));
            return Ok(rep);
        }
    };

    // Konflikte vor jeder Änderung
    let mut conflicts = Vec::new();
    for d in &tr.databases {
        if let Some(owner) = existing.get(&up(&d.name)) {
            if owner != &parent {
                conflicts.push(format!("Datenbank {} besteht schon und gehört {owner}, nicht {parent}; maigrate fasst sie nicht an", d.name));
            } else if !replace {
                conflicts.push(format!(
                    "Datenbank {} besteht schon (--replace zum Ersetzen der Tabellen)",
                    d.name
                ));
            }
        }
    }
    // Foreign Keys in maigrate-Datenbanken: vor dem Ersetzen entfernen
    let mut drop_fks: Vec<(String, String, String)> = Vec::new();
    let ours_valid: Vec<String> = ours
        .iter()
        .filter(|d| existing.get(*d) == Some(&parent))
        .cloned()
        .collect();
    if replace && !ours_valid.is_empty() {
        let list: Vec<String> = ours_valid.iter().map(|n| lit(n)).collect();
        let sql = format!(
            "SELECT DISTINCT TRIM(ChildDB) AS child_db, TRIM(ChildTable) AS child_table, TRIM(IndexName) AS fk_name, TRIM(ParentDB) AS parent_db \
             FROM DBC.All_RI_ChildrenV WHERE ChildDB IN ({0}) OR ParentDB IN ({0})",
            list.join(", ")
        );
        match exec.exec(&sql)? {
            Err(e) => conflicts.push(format!("Foreign Keys lesen: {e}")),
            Ok(rows) => {
                for r in rows {
                    let g = |k: &str| r.get(k).cloned().flatten().unwrap_or_default();
                    let (cdb, ct, n) = (g("child_db"), g("child_table"), g("fk_name"));
                    if !ours_valid.contains(&up(&cdb)) {
                        conflicts.push(format!("{cdb}.{ct} verweist mit Foreign Key {n} auf eine maigrate-Datenbank; zuerst dort entfernen"));
                    } else if n.is_empty() {
                        conflicts.push(format!(
                            "Foreign Key ohne Name auf {cdb}.{ct}; von Hand entfernen"
                        ));
                    } else {
                        drop_fks.push((cdb, ct, n));
                    }
                }
            }
        }
    }
    if !conflicts.is_empty() {
        rep.aborted = Some(conflicts.join("\n"));
        return Ok(rep);
    }
    drop_fks.sort();
    drop_fks.dedup();
    for (cdb, ct, n) in &drop_fks {
        let sql = format!(
            "ALTER TABLE {}.{} DROP CONSTRAINT {}",
            ident(cdb),
            ident(ct),
            ident(n)
        );
        run(
            exec,
            &mut rep,
            &format!("{cdb}.{ct}"),
            "DROP FOREIGN KEY",
            sql,
            dry_run,
        )?;
    }

    if let Err(e) = ensure_parent(exec, cfg, &mut rep, dry_run)? {
        rep.aborted = Some(e);
        return Ok(rep);
    }

    // Datenbanken
    let mut db_ok: BTreeMap<String, bool> = BTreeMap::new();
    for d in &tr.databases {
        if existing.contains_key(&up(&d.name)) {
            db_ok.insert(up(&d.name), true);
            continue;
        }
        let sql = strip_comments(&d.ddl)
            .trim_end()
            .trim_end_matches(';')
            .to_owned();
        let ok = run(exec, &mut rep, &d.name, "CREATE DATABASE", sql, dry_run)?;
        db_ok.insert(up(&d.name), ok);
    }

    // Tabellen
    let mut created: Vec<(&TargetTable, String, String)> = Vec::new();
    for t in &tr.tables {
        let object = format!("{}.{}", t.database, t.name);
        if !sendable(t) {
            rep.skipped.push(object);
            continue;
        }
        if !db_ok.get(&up(&t.database)).copied().unwrap_or(false) {
            rep.skipped.push(format!("{object} (Datenbank fehlt)"));
            continue;
        }
        let exists = objs
            .get(&up(&t.database))
            .is_some_and(|s| s.contains(&up(&t.name)));
        if exists {
            let sql = format!("DROP TABLE {}.{}", ident(&t.database), ident(&t.name));
            if !run(exec, &mut rep, &object, "DROP TABLE", sql, dry_run)? {
                continue;
            }
        }
        let sql = strip_comments(&t.create_sql(&t.database, &t.name));
        let sql = sql.trim_end().trim_end_matches(';').to_owned();
        if run(exec, &mut rep, &object, "CREATE TABLE", sql, dry_run)? {
            created.push((t, t.database.clone(), t.name.clone()));
        }
    }
    apply_extras(exec, &mut rep, &created, dry_run)?;

    if !dry_run {
        let tables: Vec<&TargetTable> = created.iter().map(|(t, _, _)| *t).collect();
        verify(exec, &tables, &mut rep)?;
    }
    Ok(rep)
}

/// Abgleich: Gibt es jede angelegte Tabelle mit den erwarteten Spalten?
fn verify(exec: &mut dyn Executor, created: &[&TargetTable], rep: &mut RunReport) -> Result<()> {
    let mut by_db: BTreeMap<String, Vec<&TargetTable>> = BTreeMap::new();
    for t in created {
        by_db.entry(t.database.clone()).or_default().push(t);
    }
    for (db, tables) in by_db {
        let sql = format!(
            "SELECT TRIM(TableName) AS t, TRIM(ColumnName) AS c FROM DBC.ColumnsV WHERE DatabaseName = {}",
            lit(&db)
        );
        let rows = match exec.exec(&sql)? {
            Ok(r) => r,
            Err(e) => {
                rep.verify
                    .push(format!("{db}: Katalog lesen nicht möglich: {e}"));
                continue;
            }
        };
        let mut cols: HashMap<String, BTreeSet<String>> = HashMap::new();
        for r in rows {
            if let (Some(Some(t)), Some(Some(c))) = (r.get("t"), r.get("c")) {
                cols.entry(up(t)).or_default().insert(up(c));
            }
        }
        for t in tables {
            let want: BTreeSet<String> = t.columns.iter().map(|c| up(c)).collect();
            match cols.get(&up(&t.name)) {
                None => rep
                    .verify
                    .push(format!("{db}.{}: Tabelle fehlt im Katalog", t.name)),
                Some(have) if have != &want => {
                    let missing: Vec<_> = want.difference(have).cloned().collect();
                    let extra: Vec<_> = have.difference(&want).cloned().collect();
                    rep.verify.push(format!(
                        "{db}.{}: Spalten weichen ab (fehlen: {}; zusätzlich: {})",
                        t.name,
                        missing.join(", "),
                        extra.join(", ")
                    ));
                }
                Some(_) => {}
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::SourceFile;
    use crate::td::Row;

    /// Teradata-Ersatz: kennt Datenbanken und Tabellen, merkt sich alle Statements.
    #[derive(Default)]
    struct Fake {
        dbs: HashMap<String, String>,
        tables: HashMap<String, BTreeMap<String, Vec<String>>>,
        /// Foreign Keys: (Kind-Datenbank, Kind-Tabelle, Name)
        ri: Vec<(String, String, String)>,
        log: Vec<String>,
    }

    fn row(kv: &[(&str, &str)]) -> Row {
        kv.iter()
            .map(|(k, v)| (k.to_string(), Some(v.to_string())))
            .collect()
    }

    impl Executor for Fake {
        fn exec(&mut self, sql: &str) -> Result<Result<Vec<Row>, TdError>> {
            self.log.push(sql.to_owned());
            let u = sql.to_uppercase();
            if u.contains("FROM DBC.ALL_RI_CHILDRENV") {
                return Ok(Ok(self
                    .ri
                    .iter()
                    .map(|(d, t, n)| row(&[("child_db", d), ("child_table", t), ("fk_name", n)]))
                    .collect()));
            }
            if u.contains("DROP CONSTRAINT") {
                self.ri.clear();
                return Ok(Ok(vec![]));
            }
            if u.starts_with("DROP TABLE") && !self.ri.is_empty() {
                return Ok(Err(TdError {
                    code: Some(5313),
                    message: "Referenced table".into(),
                }));
            }
            if u.contains("FROM DBC.DATABASESV") {
                return Ok(Ok(self
                    .dbs
                    .iter()
                    .filter(|(d, _)| u.contains(&format!("'{d}'")))
                    .map(|(d, o)| row(&[("db", d), ("owner", o)]))
                    .collect()));
            }
            if u.contains("FROM DBC.TABLESV") {
                let mut out = vec![];
                for (d, ts) in &self.tables {
                    for t in ts.keys() {
                        out.push(row(&[("db", d), ("t", t)]));
                    }
                }
                return Ok(Ok(out));
            }
            if u.contains("FROM DBC.COLUMNSV") {
                let mut out = vec![];
                for (d, ts) in &self.tables {
                    if u.contains(&format!("'{d}'")) {
                        for (t, cs) in ts {
                            for c in cs {
                                out.push(row(&[("t", t), ("c", c)]));
                            }
                        }
                    }
                }
                return Ok(Ok(out));
            }
            if let Some(rest) = u.strip_prefix("CREATE DATABASE ") {
                let name = rest.split_whitespace().next().unwrap().to_string();
                let from = rest
                    .split(" FROM ")
                    .nth(1)
                    .unwrap()
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .to_string();
                self.dbs.insert(name, from);
                return Ok(Ok(vec![]));
            }
            if let Some(rest) = u.strip_prefix("CREATE MULTISET TABLE ") {
                let full = rest.split_whitespace().next().unwrap();
                let (d, t) = full.split_once('.').unwrap();
                if u.contains("FEHLER") {
                    return Ok(Err(TdError {
                        code: Some(3706),
                        message: "Syntax error".into(),
                    }));
                }
                let cols: Vec<String> = sql
                    .lines()
                    .filter(|l| l.starts_with("    "))
                    .map(|l| l.split_whitespace().next().unwrap().to_uppercase())
                    .collect();
                self.tables
                    .entry(d.into())
                    .or_default()
                    .insert(t.into(), cols);
                return Ok(Ok(vec![]));
            }
            if let Some(rest) = u.strip_prefix("DELETE DATABASE ") {
                let d = rest.split_whitespace().next().unwrap();
                self.tables.remove(d);
                return Ok(Ok(vec![]));
            }
            if let Some(rest) = u.strip_prefix("DROP TABLE ") {
                let (d, t) = rest.trim().split_once('.').unwrap();
                self.tables.get_mut(d).map(|m| m.remove(t));
                return Ok(Ok(vec![]));
            }
            Ok(Ok(vec![]))
        }
    }

    fn translation(prefix: &str) -> (Translation, Config) {
        let mut cfg = Config::default();
        cfg.target.database_prefix = prefix.into();
        cfg.target.parent_from = "DBC".into();
        let files = vec![SourceFile {
            path: "Db1/a.sql".into(),
            text:
                "USE Db1\nGO\nCREATE TABLE dbo.A (Id int NOT NULL PRIMARY KEY, X varchar(5))\nGO\n\
                   CREATE TABLE dbo.Fehler (Id int)\nGO\nCREATE TABLE dbo.M (V sql_variant)\nGO\n"
                    .into(),
            encoding: "UTF-8",
        }];
        struct S(Vec<SourceFile>);
        impl crate::source::Source for S {
            fn files(&self) -> Result<Vec<SourceFile>> {
                Ok(self.0.clone())
            }
            fn describe(&self) -> String {
                "Test".into()
            }
        }
        (crate::translate(&S(files), &cfg).unwrap(), cfg)
    }

    #[test]
    fn einspielen_und_abgleich() {
        let (tr, cfg) = translation("MG_");
        let mut fake = Fake::default();
        let rep = deploy(&tr, &cfg, &mut fake, false, false).unwrap();
        assert!(rep.aborted.is_none(), "{:?}", rep.aborted);
        assert!(fake.dbs.contains_key("MAIGRATE"));
        assert!(fake.dbs.contains_key("MG_DB1"));
        assert!(fake.tables["MG_DB1"].contains_key("A"));
        assert_eq!(rep.skipped, vec!["MG_Db1.M"]);
        let failed: Vec<_> = rep.steps.iter().filter(|s| !s.ok).collect();
        assert_eq!(failed.len(), 1);
        assert_eq!(failed[0].error.as_ref().unwrap().code, Some(3706));
        assert!(rep.verify.is_empty(), "{:?}", rep.verify);

        // zweiter Lauf ohne --replace bricht ab, mit --replace ersetzt er
        let rep2 = deploy(&tr, &cfg, &mut fake, false, false).unwrap();
        assert!(rep2.aborted.unwrap().contains("besteht schon"));
        let rep3 = deploy(&tr, &cfg, &mut fake, true, false).unwrap();
        assert!(rep3.aborted.is_none());
        assert!(rep3.steps.iter().any(|s| s.action == "DROP TABLE"));
    }

    #[test]
    fn replace_entfernt_foreign_keys_zuerst() {
        let (tr, cfg) = translation("MG_");
        let mut fake = Fake::default();
        deploy(&tr, &cfg, &mut fake, false, false).unwrap();
        fake.ri.push(("MG_DB1".into(), "A".into(), "FK_X".into()));
        let rep = deploy(&tr, &cfg, &mut fake, true, false).unwrap();
        assert!(rep.aborted.is_none(), "{:?}", rep.aborted);
        let pos = |p: &str| fake.log.iter().rposition(|s| s.starts_with(p)).unwrap();
        assert!(pos("ALTER TABLE MG_DB1.A DROP CONSTRAINT FK_X") < pos("DROP TABLE"));
        assert!(
            rep.steps
                .iter()
                .all(|s| s.ok || s.object.ends_with("Fehler"))
        );

        // Verweis aus fremder Datenbank: Abbruch
        fake.ri.push(("FREMD".into(), "T".into(), "FK_Y".into()));
        let rep = deploy(&tr, &cfg, &mut fake, true, false).unwrap();
        assert!(rep.aborted.unwrap().contains("FREMD.T"));
    }

    #[test]
    fn fremde_datenbank_bleibt_unberuehrt() {
        let (tr, cfg) = translation("");
        let mut fake = Fake::default();
        fake.dbs.insert("DB1".into(), "SEM_ANDERE".into());
        let rep = deploy(&tr, &cfg, &mut fake, true, false).unwrap();
        assert!(rep.aborted.unwrap().contains("fasst sie nicht an"));
        assert!(
            !fake
                .log
                .iter()
                .any(|s| s.starts_with("CREATE") || s.starts_with("DROP"))
        );
    }

    #[test]
    fn trockenlauf_aendert_nichts() {
        let (tr, cfg) = translation("MG_");
        let mut fake = Fake::default();
        let rep = deploy(&tr, &cfg, &mut fake, false, true).unwrap();
        assert!(rep.steps.iter().all(|s| !s.executed));
        assert!(fake.dbs.is_empty());
    }

    #[test]
    fn pruefung_legt_an_und_loescht() {
        let (tr, cfg) = translation("MG_");
        let mut fake = Fake::default();
        let rep = check(&tr, &cfg, &mut fake).unwrap();
        assert!(rep.aborted.is_none());
        assert_eq!(rep.count(false), 1);
        assert!(
            fake.tables
                .get("MAIGRATE_CHECK")
                .is_none_or(|m| m.is_empty())
        );
        assert!(!fake.dbs.contains_key("MG_DB1"));
    }
}
