//! Stufe 2: Ziel-SQL auf Teradata prüfen und einspielen.
//!
//! - [`check`] legt jede Tabelle in einer Prüf-Datenbank an und löscht sie gleich wieder.
//! - [`deploy`] legt die Ziel-Datenbanken und Tabellen an. Bestehende Objekte führen zum
//!   Abbruch, ausser mit `replace`. Datenbanken, die nicht unter der Eltern-Datenbank
//!   liegen, fasst maigrate nie an.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use anyhow::Result;
use serde::Serialize;

use crate::config::Config;
use crate::lint::{lint, strip_comments};
use crate::llm::LlmClient;
use crate::pipeline::Translation;
use crate::progress::{Progress, Tracker};
use crate::rules::extras::Extra;
use crate::rules::names::{ident, max_name_len};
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
    /// Ergebnis je View.
    pub views: Vec<ViewOutcome>,
    /// Ergebnis je Procedure.
    pub procs: Vec<ViewOutcome>,
    /// Echte LLM-Aufrufe (ohne Cache).
    pub llm_calls: usize,
}

/// Ergebnis für eine View oder Procedure.
#[derive(Debug, Clone, Serialize)]
pub struct ViewOutcome {
    /// `MG_DB.VIEW`
    pub object: String,
    pub database: String,
    pub name: String,
    /// `regel` oder `llm`
    pub origin: String,
    /// Versuche auf Teradata
    pub attempts: u32,
    pub ok: bool,
    /// Zuletzt gesendetes bzw. geplantes SQL.
    pub sql: String,
    pub error: Option<TdError>,
    /// Grund, falls nicht gesendet.
    pub note: Option<String>,
    /// Sekunden, die das LLM für diese View gebraucht hat (Cache-Treffer fast 0).
    pub llm_secs: f64,
    /// Aufrufe ans LLM für diese View (Übersetzung und Reparaturen).
    pub llm_requests: u32,
}

/// Optionen für [`deploy`].
#[derive(Debug, Clone, Copy, Default)]
pub struct DeployOptions {
    pub replace: bool,
    pub dry_run: bool,
    /// Nur Views einspielen; Datenbanken und Tabellen müssen bestehen.
    pub views_only: bool,
    /// Nur eine Stichprobe von so vielen Views (plus deren Abhängigkeiten).
    pub views_sample: Option<usize>,
    /// Nur Procedures einspielen; Datenbanken, Tabellen und Views müssen bestehen.
    pub procs_only: bool,
    /// Nur eine Stichprobe von so vielen Procedures (plus aufgerufene Procedures).
    pub procs_sample: Option<usize>,
}

impl RunReport {
    pub fn count(&self, ok: bool) -> usize {
        self.steps
            .iter()
            .filter(|s| s.executed && s.ok == ok)
            .count()
    }
}

pub(crate) fn up(s: &str) -> String {
    s.to_uppercase()
}

/// Führt ein Statement aus und hält das Ergebnis fest.
pub(crate) fn run(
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

/// Fehler des zuletzt ausgeführten Statements, für die Fortschrittsmeldung.
pub(crate) fn last_error(rep: &RunReport) -> Option<String> {
    let s = rep.steps.last()?;
    if let Some(e) = &s.error {
        return Some(e.to_string());
    }
    (!s.lint.is_empty()).then(|| s.lint.join("; "))
}

/// Text für eine fertige View oder Procedure.
pub(crate) fn outcome_detail(o: &ViewOutcome) -> Option<String> {
    if let Some(n) = &o.note {
        return Some(n.clone());
    }
    if !o.ok {
        return o.error.as_ref().map(|e| e.to_string());
    }
    let mut d = o.origin.clone();
    if o.attempts > 1 {
        d.push_str(&format!(", {} Versuche", o.attempts));
    }
    if o.llm_requests > 0 {
        d.push_str(&format!(", LLM {:.0} s", o.llm_secs));
    }
    Some(d)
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
pub(crate) fn objects(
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
pub fn check(
    tr: &Translation,
    cfg: &Config,
    exec: &mut dyn Executor,
    progress: &mut dyn Progress,
) -> Result<RunReport> {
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
    let mut tk = Tracker::start(
        progress,
        "Tabellen prüfen",
        tr.tables.iter().filter(|t| sendable(t)).count(),
    );
    for (i, t) in tr.tables.iter().enumerate() {
        let object = format!("{}.{}", t.database, t.name);
        if !sendable(t) {
            rep.skipped.push(object);
            continue;
        }
        tk.begin();
        let name: String = format!("C{i:04}_{}", t.name)
            .chars()
            .take(max_name_len())
            .collect();
        let sql = strip_comments(&t.create_sql(&chk, &name));
        let sql = sql.trim_end().trim_end_matches(';').to_owned();
        let ok = run(exec, &mut rep, &object, "CREATE TABLE", sql, false)?;
        tk.done(progress, &object, ok, last_error(&rep));
        if ok {
            created.push((t, chk.clone(), name));
        }
    }
    apply_extras(exec, &mut rep, &created, false, progress)?;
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
    progress: &mut dyn Progress,
) -> Result<()> {
    let total: usize = created.iter().map(|(t, _, _)| t.extras.len()).sum();
    let mut tk = Tracker::start(progress, "Indizes und Constraints", total);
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
                    && !names.contains_key(&(up(parent_database), up(parent_table)))
                {
                    rep.skipped.push(format!(
                        "{object}: {} (Eltern-Tabelle nicht angelegt)",
                        x.label()
                    ));
                    tk.skipped(progress, &object, "Eltern-Tabelle nicht angelegt".into());
                    continue;
                }
                tk.begin();
                let ok = run(
                    exec,
                    rep,
                    &object,
                    &x.label(),
                    x.sql(d, n, &parent),
                    dry_run,
                )?;
                tk.done(
                    progress,
                    &format!("{object}: {}", x.label()),
                    ok,
                    last_error(rep),
                );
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
    llm: Option<&mut LlmClient>,
    opts: DeployOptions,
    progress: &mut dyn Progress,
) -> Result<RunReport> {
    let DeployOptions {
        replace,
        dry_run,
        views_only,
        views_sample,
        procs_only,
        procs_sample,
    } = opts;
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

    if views_only || procs_only {
        let mut problems = Vec::new();
        for d in &tr.databases {
            match existing.get(&up(&d.name)) {
                None => problems.push(format!(
                    "Datenbank {} fehlt; zuerst ohne --views-only/--procs-only einspielen",
                    d.name
                )),
                Some(o) if o != &parent => {
                    problems.push(format!("Datenbank {} gehört {o}, nicht {parent}", d.name))
                }
                _ => {}
            }
        }
        if !problems.is_empty() {
            rep.aborted = Some(problems.join("\n"));
            return Ok(rep);
        }
        let tables_ok: HashSet<(String, String)> = tr
            .tables
            .iter()
            .filter(|t| {
                objs.get(&up(&t.database))
                    .is_some_and(|s| s.contains(&up(&t.name)))
            })
            .map(|t| (up(&t.database), up(&t.name)))
            .collect();
        let existing_objs = flatten(&objs);
        if procs_only {
            crate::deploy_proc::deploy_procs(
                exec,
                llm,
                tr,
                cfg,
                &mut rep,
                dry_run,
                &existing_objs,
                procs_sample,
                progress,
            )?;
            return Ok(rep);
        }
        deploy_views(
            exec,
            llm,
            tr,
            cfg,
            &mut rep,
            dry_run,
            &tables_ok,
            &existing_objs,
            views_sample,
            progress,
        )?;
        return Ok(rep);
    }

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
    let mut tk = Tracker::start(
        progress,
        "Datenbanken",
        tr.databases
            .iter()
            .filter(|d| !existing.contains_key(&up(&d.name)))
            .count(),
    );
    for d in &tr.databases {
        if existing.contains_key(&up(&d.name)) {
            db_ok.insert(up(&d.name), true);
            continue;
        }
        tk.begin();
        let sql = strip_comments(&d.ddl)
            .trim_end()
            .trim_end_matches(';')
            .to_owned();
        let ok = run(exec, &mut rep, &d.name, "CREATE DATABASE", sql, dry_run)?;
        tk.done(progress, &d.name, ok, last_error(&rep));
        db_ok.insert(up(&d.name), ok);
    }

    // Tabellen
    let mut created: Vec<(&TargetTable, String, String)> = Vec::new();
    let mut tk = Tracker::start(
        progress,
        "Tabellen",
        tr.tables.iter().filter(|t| sendable(t)).count(),
    );
    for t in &tr.tables {
        let object = format!("{}.{}", t.database, t.name);
        if !sendable(t) {
            rep.skipped.push(object);
            continue;
        }
        tk.begin();
        if !db_ok.get(&up(&t.database)).copied().unwrap_or(false) {
            rep.skipped.push(format!("{object} (Datenbank fehlt)"));
            tk.skipped(progress, &object, "Datenbank fehlt".into());
            continue;
        }
        let exists = objs
            .get(&up(&t.database))
            .is_some_and(|s| s.contains(&up(&t.name)));
        if exists {
            let sql = format!("DROP TABLE {}.{}", ident(&t.database), ident(&t.name));
            if !run(exec, &mut rep, &object, "DROP TABLE", sql, dry_run)? {
                tk.done(progress, &object, false, last_error(&rep));
                continue;
            }
        }
        let sql = strip_comments(&t.create_sql(&t.database, &t.name));
        let sql = sql.trim_end().trim_end_matches(';').to_owned();
        let ok = run(exec, &mut rep, &object, "CREATE TABLE", sql, dry_run)?;
        tk.done(progress, &object, ok, last_error(&rep));
        if ok {
            created.push((t, t.database.clone(), t.name.clone()));
        }
    }
    apply_extras(exec, &mut rep, &created, dry_run, progress)?;

    if !dry_run {
        let tables: Vec<&TargetTable> = created.iter().map(|(t, _, _)| *t).collect();
        verify(exec, &tables, &mut rep)?;
    }
    let tables_ok: HashSet<(String, String)> = created
        .iter()
        .map(|(t, _, _)| (up(&t.database), up(&t.name)))
        .collect();
    let existing_objs = flatten(&objs);
    let mut llm = llm;
    deploy_views(
        exec,
        llm.as_deref_mut(),
        tr,
        cfg,
        &mut rep,
        dry_run,
        &tables_ok,
        &existing_objs,
        views_sample,
        progress,
    )?;
    // Procedures prüfen gegen den Stand nach Tabellen und Views
    let now = match objects(exec, &db_names.iter().map(|d| up(d)).collect::<Vec<_>>())? {
        Ok(m) => flatten(&m),
        Err(_) => existing_objs,
    };
    crate::deploy_proc::deploy_procs(
        exec,
        llm,
        tr,
        cfg,
        &mut rep,
        dry_run,
        &now,
        procs_sample,
        progress,
    )?;
    Ok(rep)
}

/// Teradata-Fehler, die das LLM nicht beheben kann: Objekt fehlt.
/// 5315: Rechte fehlen (SELECT WITH GRANT OPTION).
const NOT_REPAIRABLE: &[u32] = &[3802, 3807, 5315];

/// Spielt Views in Abhängigkeitsreihenfolge ein, mit LLM und Reparaturschleife.
#[allow(clippy::too_many_arguments)]
fn deploy_views(
    exec: &mut dyn Executor,
    mut llm: Option<&mut LlmClient>,
    tr: &Translation,
    cfg: &Config,
    rep: &mut RunReport,
    dry_run: bool,
    tables_ok: &HashSet<(String, String)>,
    existing: &HashSet<(String, String)>,
    sample: Option<usize>,
    progress: &mut dyn Progress,
) -> Result<()> {
    // Reihenfolge: zuerst die Views, auf die andere verweisen
    let pos: HashMap<(String, String), usize> = tr
        .views
        .iter()
        .enumerate()
        .map(|(i, v)| ((up(&v.database), up(&v.name)), i))
        .collect();
    let mut order = Vec::new();
    let mut state = vec![0u8; tr.views.len()];
    fn visit(
        i: usize,
        tr: &Translation,
        pos: &HashMap<(String, String), usize>,
        state: &mut [u8],
        order: &mut Vec<usize>,
    ) {
        if state[i] != 0 {
            return;
        }
        state[i] = 1;
        for (d, n) in &tr.views[i].view_refs {
            if let Some(&j) = pos.get(&(up(d), up(n))) {
                visit(j, tr, pos, state, order);
            }
        }
        state[i] = 2;
        order.push(i);
    }
    let starts: Vec<usize> = match sample {
        Some(n) => sample_views(tr, n),
        None => (0..tr.views.len()).collect(),
    };
    for i in starts {
        visit(i, tr, &pos, &mut state, &mut order);
    }

    let mut grants = BTreeSet::new();
    view_grants(tr, &order, &mut grants);
    send_grants(exec, rep, &grants, dry_run)?;

    // Views, die schon bestehen, gelten als Grundlage für abhängige Views
    let mut ok_views: HashSet<(String, String)> = existing.clone();
    let mut tk = Tracker::start(progress, "Views", order.len());
    for i in order {
        let v = &tr.views[i];
        let object = format!("{}.{}", v.database, v.name);
        tk.begin();
        let out = 'item: {
            let mut out = ViewOutcome {
                object: object.clone(),
                database: v.database.clone(),
                name: v.name.clone(),
                origin: "regel".into(),
                attempts: 0,
                ok: false,
                sql: v.sql.clone(),
                error: None,
                note: None,
                llm_secs: 0.0,
                llm_requests: 0,
            };
            let blocked = if !v.missing.is_empty() {
                Some(format!("Objekt fehlt im Bestand: {}", v.missing.join(", ")))
            } else if let Some((d, n)) = v
                .table_refs
                .iter()
                .find(|r| !tables_ok.contains(&(up(&r.0), up(&r.1))))
            {
                Some(format!("Tabelle {d}.{n} nicht angelegt"))
            } else if !dry_run
                && let Some((d, n)) = v
                    .view_refs
                    .iter()
                    .find(|r| !ok_views.contains(&(up(&r.0), up(&r.1))))
            {
                Some(format!("View {d}.{n} nicht angelegt"))
            } else {
                None
            };
            if let Some(b) = blocked {
                out.note = Some(b);
                break 'item out;
            }
            let context = view_context(tr, v);
            if !v.llm_reasons.is_empty() {
                if dry_run {
                    out.note = Some(format!("LLM nötig: {}", v.llm_reasons.join("; ")));
                    break 'item out;
                }
                let Some(l) = llm.as_deref_mut() else {
                    out.note = Some(format!(
                        "LLM nicht konfiguriert; nötig für: {}",
                        v.llm_reasons.join("; ")
                    ));
                    break 'item out;
                };
                let t0 = std::time::Instant::now();
                tk.working(progress, &object, "LLM übersetzt");
                let res = l.translate_view(&v.source_sql, &v.sql, &v.llm_reasons, &context);
                out.llm_secs += t0.elapsed().as_secs_f64();
                out.llm_requests += 1;
                match res {
                    Ok(s) => {
                        out.sql = normalize_view_sql(&s);
                        out.origin = "llm".into();
                    }
                    Err(e) => {
                        out.note = Some(format!("LLM-Fehler: {e}"));
                        break 'item out;
                    }
                }
            }
            if dry_run {
                rep.steps.push(Step {
                    object,
                    action: "REPLACE VIEW".into(),
                    sql: out.sql.clone(),
                    executed: false,
                    ok: true,
                    error: None,
                    lint: vec![],
                });
                break 'item out;
            }
            loop {
                out.attempts += 1;
                let err = match check_view_sql(&out.sql, &v.database, &v.name) {
                    Some(e) => e,
                    None => match exec.exec(&out.sql)? {
                        Ok(_) => {
                            out.ok = true;
                            out.error = None;
                            break;
                        }
                        Err(e) => e,
                    },
                };
                out.error = Some(err.clone());
                let repairable = !err.code.is_some_and(|c| NOT_REPAIRABLE.contains(&c));
                let can = repairable && out.attempts <= cfg.llm.max_repairs && llm.is_some();
                if !can {
                    break;
                }
                let l = llm.as_deref_mut().unwrap();
                let t0 = std::time::Instant::now();
                tk.working(
                    progress,
                    &object,
                    &format!("LLM repariert nach Fehler {}", err.code.unwrap_or(0)),
                );
                let res = l.repair_view(&v.source_sql, &out.sql, &err.to_string(), &context);
                out.llm_secs += t0.elapsed().as_secs_f64();
                out.llm_requests += 1;
                match res {
                    Ok(s) => {
                        out.sql = normalize_view_sql(&s);
                        out.origin = "llm".into();
                    }
                    Err(e) => {
                        out.note = Some(format!("LLM-Fehler: {e}"));
                        break;
                    }
                }
            }
            if out.ok {
                ok_views.insert((up(&v.database), up(&v.name)));
            }
            rep.steps.push(Step {
                object,
                action: if out.attempts > 1 {
                    format!("REPLACE VIEW ({} Versuche, {})", out.attempts, out.origin)
                } else {
                    format!("REPLACE VIEW ({})", out.origin)
                },
                sql: out.sql.clone(),
                executed: true,
                ok: out.ok,
                error: out.error.clone(),
                lint: vec![],
            });
            out
        };
        match &out.note {
            Some(n) => tk.skipped(progress, &out.object, n.clone()),
            None => tk.done(progress, &out.object, out.ok, outcome_detail(&out)),
        }
        rep.views.push(out);
    }
    if let Some(l) = llm {
        rep.llm_calls = l.calls;
    }
    Ok(())
}

pub(crate) fn flatten(objs: &HashMap<String, BTreeSet<String>>) -> HashSet<(String, String)> {
    objs.iter()
        .flat_map(|(d, ts)| ts.iter().map(move |t| (d.clone(), t.clone())))
        .collect()
}

/// Stichprobe: zuerst Views mit LLM-Bedarf, dann gleichmässig verteilt über den Rest.
/// Views mit fehlenden Objekten zählen nicht.
fn sample_views(tr: &Translation, n: usize) -> Vec<usize> {
    let sendable: Vec<usize> = (0..tr.views.len())
        .filter(|&i| tr.views[i].missing.is_empty())
        .collect();
    let mut pick: Vec<usize> = sendable
        .iter()
        .copied()
        .filter(|&i| !tr.views[i].llm_reasons.is_empty())
        .take(n)
        .collect();
    let rest: Vec<usize> = sendable
        .iter()
        .copied()
        .filter(|i| !pick.contains(i))
        .collect();
    let need = n.saturating_sub(pick.len());
    if need > 0 && !rest.is_empty() {
        let step = (rest.len() as f64 / need as f64).max(1.0);
        let mut k = 0.0;
        while pick.len() < n && (k as usize) < rest.len() {
            pick.push(rest[k as usize]);
            k += step;
        }
    }
    pick
}

/// Kontext fürs LLM: Spalten der Tabellen und Views, auf die die View verweist.
fn view_context(tr: &Translation, v: &crate::rules::view::TargetView) -> String {
    let mut s = String::from("Referenced objects in Teradata (name: columns):\n");
    for (d, n) in &v.table_refs {
        if let Some(t) = tr
            .tables
            .iter()
            .find(|t| t.database.eq_ignore_ascii_case(d) && t.name.eq_ignore_ascii_case(n))
        {
            s.push_str(&format!("- {d}.{n}: {}\n", t.columns.join(", ")));
        }
    }
    for (d, n) in &v.view_refs {
        s.push_str(&format!("- {d}.{n} (view)\n"));
    }
    s
}

/// `CREATE VIEW` → `REPLACE VIEW`, `;` am Ende weg.
fn normalize_view_sql(s: &str) -> String {
    let t = s.trim().trim_end_matches(';').trim();
    let up_t = t.to_uppercase();
    for p in ["CREATE OR REPLACE VIEW", "CREATE VIEW"] {
        if up_t.starts_with(p) {
            return format!("REPLACE VIEW{}", &t[p.len()..]);
        }
    }
    t.to_owned()
}

/// Prüft LLM-Ausgabe vor dem Senden: richtiger Name, keine verbotenen Muster.
fn check_view_sql(sql: &str, db: &str, name: &str) -> Option<TdError> {
    let norm: String = sql.to_uppercase().replace('"', "");
    let want = format!("REPLACE VIEW {}.{}", db.to_uppercase(), name.to_uppercase());
    if !norm
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .starts_with(&want)
    {
        return Some(TdError {
            code: None,
            message: format!("Statement muss mit «{want}» beginnen"),
        });
    }
    let found = lint(sql);
    if !found.is_empty() {
        return Some(TdError {
            code: None,
            message: found.join("; "),
        });
    }
    None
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

/// Views über Datenbanken hinweg: Die Datenbank der View braucht SELECT WITH GRANT OPTION
/// auf die Datenbank, auf die sie verweist (sonst Fehler 5315 beim Lesen).
/// Sammelt die Paare (Quelle, Empfänger) für die Views in `idx`.
pub(crate) fn view_grants(
    tr: &Translation,
    idx: &[usize],
    grants: &mut BTreeSet<(String, String)>,
) {
    let ours: HashSet<String> = tr.databases.iter().map(|d| up(&d.name)).collect();
    for &i in idx {
        let v = &tr.views[i];
        for (d, _) in v.table_refs.iter().chain(&v.view_refs) {
            if !d.eq_ignore_ascii_case(&v.database) && ours.contains(&up(d)) {
                grants.insert((d.clone(), v.database.clone()));
            }
        }
    }
}

/// Sendet `GRANT SELECT … WITH GRANT OPTION` je Paar (Quelle, Empfänger).
pub(crate) fn send_grants(
    exec: &mut dyn Executor,
    rep: &mut RunReport,
    grants: &BTreeSet<(String, String)>,
    dry_run: bool,
) -> Result<()> {
    for (from, to) in grants {
        let sql = format!(
            "GRANT SELECT ON {} TO {} WITH GRANT OPTION",
            ident(from),
            ident(to)
        );
        run(
            exec,
            rep,
            &format!("{to} → {from}"),
            "GRANT SELECT",
            sql,
            dry_run,
        )?;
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
    fn fortschritt_meldet_abschnitte_und_objekte() {
        use crate::progress::Event;
        let (tr, cfg) = translation("MG_");
        let mut fake = Fake::default();
        let mut events: Vec<Event> = Vec::new();
        let mut sink = |e: &Event| events.push(e.clone());
        deploy(
            &tr,
            &cfg,
            &mut fake,
            None,
            DeployOptions::default(),
            &mut sink,
        )
        .unwrap();
        let phases: Vec<String> = events
            .iter()
            .filter_map(|e| match e {
                Event::Phase { name, .. } => Some(name.clone()),
                _ => None,
            })
            .collect();
        assert!(phases.contains(&"Datenbanken".to_string()), "{phases:?}");
        assert!(phases.contains(&"Tabellen".to_string()), "{phases:?}");
        let tables: Vec<(usize, usize, bool)> = events
            .iter()
            .filter_map(|e| match e {
                Event::Done {
                    phase,
                    index,
                    total,
                    ok,
                    ..
                } if phase == "Tabellen" => Some((*index, *total, *ok)),
                _ => None,
            })
            .collect();
        assert!(!tables.is_empty());
        let total = tables[0].1;
        assert_eq!(tables.len(), total);
        assert_eq!(tables.last().unwrap().0, total);
        // eine Tabelle scheitert im Fake mit 3706
        assert_eq!(tables.iter().filter(|t| !t.2).count(), 1);
    }

    #[test]
    fn einspielen_und_abgleich() {
        let (tr, cfg) = translation("MG_");
        let mut fake = Fake::default();
        let rep = deploy(
            &tr,
            &cfg,
            &mut fake,
            None,
            DeployOptions::default(),
            &mut crate::progress::Silent,
        )
        .unwrap();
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
        let rep2 = deploy(
            &tr,
            &cfg,
            &mut fake,
            None,
            DeployOptions::default(),
            &mut crate::progress::Silent,
        )
        .unwrap();
        assert!(rep2.aborted.unwrap().contains("besteht schon"));
        let rep3 = deploy(
            &tr,
            &cfg,
            &mut fake,
            None,
            DeployOptions {
                replace: true,
                ..Default::default()
            },
            &mut crate::progress::Silent,
        )
        .unwrap();
        assert!(rep3.aborted.is_none());
        assert!(rep3.steps.iter().any(|s| s.action == "DROP TABLE"));
    }

    #[test]
    fn replace_entfernt_foreign_keys_zuerst() {
        let (tr, cfg) = translation("MG_");
        let mut fake = Fake::default();
        deploy(
            &tr,
            &cfg,
            &mut fake,
            None,
            DeployOptions::default(),
            &mut crate::progress::Silent,
        )
        .unwrap();
        fake.ri.push(("MG_DB1".into(), "A".into(), "FK_X".into()));
        let rep = deploy(
            &tr,
            &cfg,
            &mut fake,
            None,
            DeployOptions {
                replace: true,
                ..Default::default()
            },
            &mut crate::progress::Silent,
        )
        .unwrap();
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
        let rep = deploy(
            &tr,
            &cfg,
            &mut fake,
            None,
            DeployOptions {
                replace: true,
                ..Default::default()
            },
            &mut crate::progress::Silent,
        )
        .unwrap();
        assert!(rep.aborted.unwrap().contains("FREMD.T"));
    }

    #[test]
    fn fremde_datenbank_bleibt_unberuehrt() {
        let (tr, cfg) = translation("");
        let mut fake = Fake::default();
        fake.dbs.insert("DB1".into(), "SEM_ANDERE".into());
        let rep = deploy(
            &tr,
            &cfg,
            &mut fake,
            None,
            DeployOptions {
                replace: true,
                ..Default::default()
            },
            &mut crate::progress::Silent,
        )
        .unwrap();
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
        let rep = deploy(
            &tr,
            &cfg,
            &mut fake,
            None,
            DeployOptions {
                dry_run: true,
                ..Default::default()
            },
            &mut crate::progress::Silent,
        )
        .unwrap();
        assert!(rep.steps.iter().all(|s| !s.executed));
        assert!(fake.dbs.is_empty());
    }

    #[test]
    fn pruefung_legt_an_und_loescht() {
        let (tr, cfg) = translation("MG_");
        let mut fake = Fake::default();
        let rep = check(&tr, &cfg, &mut fake, &mut crate::progress::Silent).unwrap();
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
