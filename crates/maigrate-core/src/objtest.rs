//! Objekttests nach dem Einspielen (T1): jede eingespielte View einmal lesen.
//!
//! Teradata prüft beim Anlegen einer View nur, ob sie sich übersetzen lässt. Manche
//! Fehler kommen erst beim Lesen, z. B. LATIN und UNICODE gemischt (Fehler 5355).
//! `SELECT TOP 1 *` löst alle Spalten auf und findet diese Fehler auch auf leeren Tabellen.
//! Fehler, die von den Daten abhängen (Umwandlung eines Werts), findet der Test nur mit Daten.
//!
//! Procedures ruft der Test nicht auf: viele ändern Strukturen (Constraints, Indizes),
//! ein Aufruf ist also kein reiner Test.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use serde::Serialize;

use crate::pipeline::Translation;
use crate::rules::names::ident;
use crate::td::{Executor, TdError, lit};

#[derive(Debug, Clone, Serialize)]
pub struct ObjTest {
    pub database: String,
    pub name: String,
    /// Herkunft der Übersetzung laut Bestand: `regel` oder `llm`.
    pub origin: &'static str,
    pub ok: bool,
    pub error: Option<TdError>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct TestReport {
    /// Views im Bestand (übersetzt).
    pub views_total: usize,
    /// Davon auf Teradata vorhanden.
    pub views_deployed: usize,
    /// Gelesen (alle oder Stichprobe).
    pub tested: Vec<ObjTest>,
}

impl TestReport {
    pub fn failed(&self) -> usize {
        self.tested.iter().filter(|t| !t.ok).count()
    }
}

/// Liest die eingespielten Views des Bestands. `sample`: nur n Views, gleichmässig verteilt.
pub fn test_views(
    tr: &Translation,
    exec: &mut dyn Executor,
    sample: Option<usize>,
) -> Result<TestReport> {
    let mut rep = TestReport {
        views_total: tr.views.len(),
        ..Default::default()
    };
    let dbs: BTreeSet<&str> = tr.views.iter().map(|v| v.database.as_str()).collect();
    if dbs.is_empty() {
        return Ok(rep);
    }
    // Welche Views gibt es auf Teradata?
    let list: Vec<String> = dbs.iter().map(|d| lit(d)).collect();
    let sql = format!(
        "SELECT TRIM(DatabaseName) AS db, TRIM(TableName) AS name FROM DBC.TablesV \
         WHERE TableKind = 'V' AND DatabaseName IN ({})",
        list.join(", ")
    );
    let rows = match exec.exec(&sql)? {
        Ok(r) => r,
        Err(e) => anyhow::bail!("Views auf Teradata lesen: {e}"),
    };
    let deployed: BTreeSet<(String, String)> = rows
        .iter()
        .filter_map(|r| {
            let d = r.get("db").cloned().flatten()?;
            let n = r.get("name").cloned().flatten()?;
            Some((d.to_uppercase(), n.to_uppercase()))
        })
        .collect();
    let present: Vec<&crate::rules::view::TargetView> = tr
        .views
        .iter()
        .filter(|v| deployed.contains(&(v.database.to_uppercase(), v.name.to_uppercase())))
        .collect();
    rep.views_deployed = present.len();
    let pick: Vec<&crate::rules::view::TargetView> = match sample {
        Some(n) if n < present.len() => {
            let step = present.len() as f64 / n.max(1) as f64;
            (0..n)
                .map(|k| present[(k as f64 * step) as usize])
                .collect()
        }
        _ => present,
    };
    for v in pick {
        let sql = format!(
            "SELECT TOP 1 * FROM {}.{}",
            ident(&v.database),
            ident(&v.name)
        );
        let res = exec.exec(&sql)?;
        rep.tested.push(ObjTest {
            database: v.database.clone(),
            name: v.name.clone(),
            origin: if v.llm_reasons.is_empty() {
                "regel"
            } else {
                "llm"
            },
            ok: res.is_ok(),
            error: res.err(),
        });
    }
    Ok(rep)
}

/// Schreibt `objekttest.json` und `objekttest.md` in den Ordner.
pub fn write(rep: &TestReport, out: &std::path::Path) -> Result<()> {
    std::fs::create_dir_all(out)?;
    std::fs::write(
        out.join("objekttest.json"),
        serde_json::to_string_pretty(rep)?,
    )?;
    std::fs::write(out.join("objekttest.md"), markdown(rep))?;
    Ok(())
}

/// Bericht als Markdown: Übersicht, Fehler nach Nummer, dann jede fehlerhafte View.
pub fn markdown(rep: &TestReport) -> String {
    let mut s = String::from("# Objekttest Views\n\n");
    s.push_str(&format!(
        "| | Anzahl |\n|---|---|\n| Views im Bestand | {} |\n| auf Teradata vorhanden | {} |\n| gelesen | {} |\n| ok | {} |\n| Fehler | {} |\n\n",
        rep.views_total,
        rep.views_deployed,
        rep.tested.len(),
        rep.tested.len() - rep.failed(),
        rep.failed()
    ));
    if rep.failed() == 0 {
        s.push_str("Alle gelesenen Views ok.\n");
        return s;
    }
    let mut by_code: BTreeMap<String, usize> = BTreeMap::new();
    for t in rep.tested.iter().filter(|t| !t.ok) {
        let c = t
            .error
            .as_ref()
            .and_then(|e| e.code)
            .map(|c| c.to_string())
            .unwrap_or_else(|| "ohne Nummer".into());
        *by_code.entry(c).or_default() += 1;
    }
    s.push_str("## Fehler nach Nummer\n\n| Fehler | Views |\n|---|---|\n");
    for (c, n) in &by_code {
        s.push_str(&format!("| {c} | {n} |\n"));
    }
    s.push_str("\n## Fehlerhafte Views\n\n| View | Herkunft | Fehler |\n|---|---|---|\n");
    for t in rep.tested.iter().filter(|t| !t.ok) {
        let e = t
            .error
            .as_ref()
            .map(|e| e.to_string().replace('|', "\\|"))
            .unwrap_or_default();
        s.push_str(&format!(
            "| {}.{} | {} | {e} |\n",
            t.database, t.name, t.origin
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::td::Row;

    struct Fake {
        sent: Vec<String>,
    }
    impl Executor for Fake {
        fn exec(&mut self, sql: &str) -> Result<Result<Vec<Row>, TdError>> {
            self.sent.push(sql.to_owned());
            if sql.contains("DBC.TablesV") {
                let row = |d: &str, n: &str| -> Row {
                    [
                        ("db".to_string(), Some(d.to_string())),
                        ("name".to_string(), Some(n.to_string())),
                    ]
                    .into_iter()
                    .collect()
                };
                return Ok(Ok(vec![row("MG_A", "V1"), row("MG_A", "V2")]));
            }
            if sql.contains("V2") {
                return Ok(Err(TdError {
                    code: Some(5355),
                    message: "The arguments of the CAST function must be of the same character data type.".into(),
                }));
            }
            Ok(Ok(vec![]))
        }
    }

    fn view(db: &str, name: &str) -> crate::rules::view::TargetView {
        crate::rules::view::TargetView {
            source_database: "A".into(),
            source_schema: "dbo".into(),
            source_name: name.into(),
            database: db.into(),
            name: name.into(),
            loc: crate::model::Loc {
                file: String::new(),
                line: 0,
            },
            status: crate::rules::table::Status::Ok,
            sql: String::new(),
            source_sql: String::new(),
            llm_reasons: vec![],
            missing: vec![],
            view_refs: vec![],
            table_refs: vec![],
            func_refs: vec![],
        }
    }

    #[test]
    fn liest_nur_eingespielte_views() {
        let tr = Translation {
            views: vec![view("MG_A", "V1"), view("MG_A", "V2"), view("MG_A", "V3")],
            ..Default::default()
        };
        let mut f = Fake { sent: vec![] };
        let rep = test_views(&tr, &mut f, None).unwrap();
        assert_eq!(rep.views_total, 3);
        assert_eq!(rep.views_deployed, 2);
        assert_eq!(rep.tested.len(), 2);
        assert_eq!(rep.failed(), 1);
        assert!(f.sent.iter().any(|s| s == "SELECT TOP 1 * FROM MG_A.V1"));
        assert!(!f.sent.iter().any(|s| s.contains("V3")));
        let md = markdown(&rep);
        assert!(md.contains("| 5355 | 1 |"), "{md}");
        // Stichprobe
        let rep = test_views(&tr, &mut Fake { sent: vec![] }, Some(1)).unwrap();
        assert_eq!(rep.tested.len(), 1);
    }
}
