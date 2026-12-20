//! SSIS-Pakete (`.dtsx`) für die Lineage: welcher Ladeschritt liest und schreibt was, in
//! welcher Datenbank.
//!
//! mAIgrate übersetzt die Pakete nicht. Es liest nur die SQL-Befehle und Tabellen aus
//! Datenflüssen und «Execute SQL»-Tasks. Die Datenbank kommt aus der Verbindung
//! (`Initial Catalog`), im Paket selbst oder in einer Datei `.conmgr`.
//!
//! Grenzen: Skript-Tasks (C#) und Aufrufe anderer Pakete liest mAIgrate nicht.

use std::collections::HashMap;

use roxmltree::{Document, Node};

use crate::source::SourceFile;

/// Wozu ein Stück SQL im Paket dient.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rolle {
    /// Quelle eines Datenflusses: auch `EXEC p` liefert hier Daten.
    Quelle,
    /// Ziel eines Datenflusses.
    Ziel,
    /// «Execute SQL»-Task oder OLE-DB-Befehl.
    Befehl,
}

#[derive(Debug, Clone)]
pub struct Teil {
    pub rolle: Rolle,
    /// Name des Tasks oder der Komponente.
    pub name: String,
    /// Datenbank der Verbindung; ohne bekannte Datenbank `(Verbindung NAME)`.
    pub db: String,
    pub sql: String,
    /// `refId` des Tasks, für die Reihenfolge.
    task: String,
}

/// Ein Ladeschritt: ein Container des Pakets mit seinen Tasks, ohne Container der Task selbst.
#[derive(Debug, Clone)]
pub struct Schritt {
    pub datei: String,
    /// `Paket: Schritt`.
    pub name: String,
    pub teile: Vec<Teil>,
    /// SQL entsteht erst beim Lauf (Ausdruck), Verweise können fehlen.
    pub dynamisch: bool,
    /// Das Paket legt die Reihenfolge der Tasks fest.
    pub geordnet: bool,
}

/// Attribut ohne Rücksicht auf den Namespace (`DTS:ObjectName`, `SQLTask:Connection`).
fn attr<'a>(n: Node<'a, '_>, name: &str) -> Option<&'a str> {
    n.attributes()
        .find(|a| a.name() == name)
        .map(|a| a.value())
        .filter(|v| !v.is_empty())
}

/// Eigenschaft als Attribut oder, bis SQL Server 2008, als `<DTS:Property DTS:Name="…">`.
fn eigenschaft<'a>(n: Node<'a, '_>, name: &str) -> Option<&'a str> {
    attr(n, name).or_else(|| {
        n.children()
            .find(|c| c.has_tag_name_lokal("Property") && attr(*c, "Name") == Some(name))
            .and_then(|c| c.text())
            .filter(|v| !v.is_empty())
    })
}

trait Lokal {
    fn has_tag_name_lokal(&self, name: &str) -> bool;
}

impl Lokal for Node<'_, '_> {
    fn has_tag_name_lokal(&self, name: &str) -> bool {
        self.is_element() && self.tag_name().name() == name
    }
}

/// Datenbank aus einer Verbindungszeichenfolge.
fn datenbank(verbindung: &str) -> Option<String> {
    verbindung.split(';').find_map(|t| {
        let (k, v) = t.split_once('=')?;
        let k = k.trim();
        (k.eq_ignore_ascii_case("Initial Catalog") || k.eq_ignore_ascii_case("Database"))
            .then(|| v.trim().trim_matches(['"', '\'']).to_owned())
            .filter(|v| !v.is_empty())
    })
}

/// Verbindungen: DTSID und Name (gross) → Datenbank oder `(Verbindung NAME)`.
type Verbindungen = HashMap<String, String>;

fn verbindungen(doc: &Document, out: &mut Verbindungen) {
    for n in doc
        .descendants()
        .filter(|n| n.has_tag_name_lokal("ConnectionManager"))
    {
        // Der innere Knoten gleichen Namens hat nur die Verbindungszeichenfolge
        let Some(id) = eigenschaft(n, "DTSID") else {
            continue;
        };
        let name = eigenschaft(n, "ObjectName").unwrap_or(id);
        let db = n
            .descendants()
            .find_map(|c| eigenschaft(c, "ConnectionString"))
            .and_then(datenbank)
            .unwrap_or_else(|| format!("(Verbindung {name})"));
        out.insert(id.to_uppercase(), db.clone());
        out.insert(name.to_uppercase(), db);
    }
}

fn db_zu(v: &Verbindungen, id: Option<&str>, refid: Option<&str>) -> String {
    let id = id.unwrap_or_default();
    // `{GUID}:external`; `Project.ConnectionManagers[NAME]`
    let guid = id.split(':').next().unwrap_or(id).to_uppercase();
    let name = refid
        .and_then(|r| r.rsplit_once('['))
        .map(|(_, n)| n.trim_end_matches(']').to_owned())
        .unwrap_or_default();
    v.get(&guid)
        .or_else(|| v.get(&name.to_uppercase()))
        .cloned()
        .unwrap_or_else(|| {
            format!(
                "(Verbindung {})",
                if name.is_empty() { "unbekannt" } else { &name }
            )
        })
}

/// Variable: Wert und ob er aus einem Ausdruck kommt.
fn variable(task: Node, name: &str) -> Option<(String, bool)> {
    let kurz = name.rsplit("::").next().unwrap_or(name);
    task.ancestors().find_map(|a| {
        a.children()
            .filter(|c| c.has_tag_name_lokal("Variables"))
            .flat_map(|c| c.children())
            .chain(a.children())
            .filter(|c| c.has_tag_name_lokal("Variable"))
            .find(|c| eigenschaft(*c, "ObjectName") == Some(kurz))
            .map(|c| {
                let wert = c
                    .children()
                    .find(|x| x.has_tag_name_lokal("VariableValue"))
                    .and_then(|x| x.text())
                    .unwrap_or_default();
                (wert.to_owned(), eigenschaft(c, "Expression").is_some())
            })
    })
}

/// Komponente eines Datenflusses.
fn komponente(k: Node, v: &Verbindungen, s: &mut Schritt) {
    let prop = |name: &str| {
        k.children()
            .filter(|c| c.has_tag_name_lokal("properties"))
            .flat_map(|c| c.children())
            .find(|c| c.has_tag_name_lokal("property") && attr(*c, "name") == Some(name))
            .and_then(|c| c.text())
            .map(str::trim)
            .filter(|x| !x.is_empty())
    };
    let gibt = |liste: &str, einzel: &str| {
        k.children()
            .filter(|c| c.has_tag_name_lokal(liste))
            .flat_map(|c| c.children())
            .any(|c| c.has_tag_name_lokal(einzel) && attr(c, "isErrorOut") != Some("true"))
    };
    let (ein, aus) = (gibt("inputs", "input"), gibt("outputs", "output"));
    let Some(c) = k
        .descendants()
        .find(|c| c.has_tag_name_lokal("connection") && attr(*c, "connectionManagerID").is_some())
    else {
        return;
    };
    let db = db_zu(
        v,
        attr(c, "connectionManagerID"),
        attr(c, "connectionManagerRefId"),
    );
    let name = attr(k, "name").unwrap_or_default().to_owned();
    let ziel = ein && !aus;
    let modus = prop("AccessMode").unwrap_or_default();
    let tabelle = prop("OpenRowset").or_else(|| prop("TableOrViewName"));
    let befehl = prop("SqlCommand");
    let variabel = prop("OpenRowsetVariable").or_else(|| prop("SqlCommandVariable"));
    let als_tabelle = |t: &str| {
        if ziel {
            format!("INSERT INTO {t}")
        } else {
            format!("SELECT * FROM {t}")
        }
    };
    // AccessMode der Quelle: 0 Tabelle, 1 Tabelle aus Variable, 2 SQL, 3 SQL aus Variable.
    // Ziel: 0 Tabelle, 1 Tabelle aus Variable, 2 SQL, 3 und 4 dasselbe mit «fast load».
    let aus_variable = if ziel {
        matches!(modus, "1" | "4")
    } else {
        matches!(modus, "1" | "3")
    };
    let sql = if aus_variable {
        s.dynamisch = true;
        let Some((wert, _)) = variabel.and_then(|n| variable(k, n)) else {
            return;
        };
        if ziel || modus == "1" {
            als_tabelle(&wert)
        } else {
            wert
        }
    } else if let (Some(b), true) = (befehl, modus == "2" || tabelle.is_none()) {
        b.to_owned()
    } else if let Some(t) = tabelle {
        als_tabelle(t)
    } else {
        return;
    };
    let rolle = if ziel {
        Rolle::Ziel
    } else if ein && !sql.trim_start().to_uppercase().starts_with("SELECT") {
        // OLE-DB-Befehl je Zeile (UPDATE, EXEC); eine Lookup-Komponente liest dagegen nur
        Rolle::Befehl
    } else {
        Rolle::Quelle
    };
    s.teile.push(Teil {
        rolle,
        name,
        db,
        sql,
        task: String::new(),
    });
}

/// «Execute SQL»-Task.
fn befehl(task: Node, d: Node, v: &Verbindungen, s: &mut Schritt) {
    let text = attr(d, "SqlStatementSource").unwrap_or_default();
    let ausdruck = task.children().any(|c| {
        c.has_tag_name_lokal("PropertyExpression") && attr(c, "Name") == Some("SqlStatementSource")
    });
    let sql = match attr(d, "SqlStmtSourceType") {
        Some("Variable") => {
            s.dynamisch = true;
            variable(task, text).map(|w| w.0).unwrap_or_default()
        }
        Some("FileConnection") => {
            s.dynamisch = true;
            String::new()
        }
        _ => text.to_owned(),
    };
    s.dynamisch |= ausdruck;
    if !sql.trim().is_empty() {
        s.teile.push(Teil {
            rolle: Rolle::Befehl,
            name: eigenschaft(task, "ObjectName")
                .unwrap_or_default()
                .to_owned(),
            db: db_zu(v, attr(d, "Connection"), None),
            sql,
            task: String::new(),
        });
    }
}

/// Rang jedes Tasks nach den Verknüpfungen im Paket (`PrecedenceConstraint`): ein Task kommt
/// nach allen, auf die er wartet. Tasks mit gleichem Rang laufen nebeneinander.
fn reihenfolge(d: &Document) -> HashMap<String, usize> {
    let kanten: Vec<(&str, &str)> = d
        .descendants()
        .filter(|n| n.has_tag_name_lokal("PrecedenceConstraint"))
        .filter_map(|n| Some((attr(n, "From")?, attr(n, "To")?)))
        .collect();
    let mut rang: HashMap<String, usize> = kanten
        .iter()
        .flat_map(|(a, b)| [(a.to_string(), 0), (b.to_string(), 0)])
        .collect();
    // Längster Weg; bei einem Kreis hört die Schleife trotzdem auf
    for _ in 0..rang.len() {
        let mut neu = false;
        for (a, b) in &kanten {
            let r = rang[*a] + 1;
            if rang[*b] < r {
                rang.insert(b.to_string(), r);
                neu = true;
            }
        }
        if !neu {
            break;
        }
    }
    rang
}

/// Ladeschritte aller Pakete. Nicht lesbare Dateien fallen weg.
/// `dateien`: `.dtsx` und `.conmgr`.
pub fn schritte(dateien: &[SourceFile]) -> Vec<Schritt> {
    let docs: Vec<(&SourceFile, Document)> = dateien
        .iter()
        .filter_map(|f| Document::parse(&f.text).ok().map(|d| (f, d)))
        .collect();
    let endet = |f: &SourceFile, e: &str| f.path.to_lowercase().ends_with(e);
    let mut projekt = Verbindungen::new();
    for (_, d) in docs.iter().filter(|(f, _)| endet(f, ".conmgr")) {
        verbindungen(d, &mut projekt);
    }
    let mut out: Vec<Schritt> = Vec::new();
    for (f, d) in docs.iter().filter(|(f, _)| endet(f, ".dtsx")) {
        let mut v = projekt.clone();
        verbindungen(d, &mut v);
        let datei = f.path.rsplit('/').next().unwrap_or(&f.path);
        let paket = &datei[..datei.len() - ".dtsx".len()];
        let anfang = out.len();
        for task in d
            .descendants()
            .filter(|n| n.has_tag_name_lokal("Executable"))
        {
            let Some(daten) = task.children().find(|c| c.has_tag_name_lokal("ObjectData")) else {
                continue;
            };
            let sql = daten
                .children()
                .find(|c| c.has_tag_name_lokal("SqlTaskData"));
            let fluss = daten.children().find(|c| c.has_tag_name_lokal("pipeline"));
            let aus = |n: Node| {
                eigenschaft(n, "Disabled")
                    .is_some_and(|x| x.eq_ignore_ascii_case("true") || x == "-1" || x == "1")
            };
            if (sql.is_none() && fluss.is_none()) || task.ancestors().any(aus) {
                continue;
            }
            // Nächster Container; liegt der Task direkt im Paket, ist er selbst der Schritt
            let container = task
                .ancestors()
                .skip(1)
                .find(|a| a.has_tag_name_lokal("Executable"))
                .filter(|a| {
                    a.ancestors()
                        .skip(1)
                        .any(|b| b.has_tag_name_lokal("Executable"))
                })
                .unwrap_or(task);
            let name = format!(
                "{paket}: {}",
                eigenschaft(container, "ObjectName").unwrap_or("?")
            );
            let i = match out[anfang..].iter().position(|s| s.name == name) {
                Some(i) => anfang + i,
                None => {
                    out.push(Schritt {
                        datei: f.path.clone(),
                        name,
                        teile: Vec::new(),
                        dynamisch: false,
                        geordnet: true,
                    });
                    out.len() - 1
                }
            };
            let bisher = out[i].teile.len();
            if let Some(x) = sql {
                befehl(task, x, &v, &mut out[i]);
            }
            for k in fluss
                .into_iter()
                .flat_map(|x| x.descendants())
                .filter(|k| k.has_tag_name_lokal("component"))
            {
                komponente(k, &v, &mut out[i]);
            }
            let neu = &mut out[i].teile[bisher..];
            // Im Datenfluss zuerst lesen, dann schreiben
            neu.sort_by_key(|t| t.rolle == Rolle::Ziel);
            for t in neu {
                t.task = eigenschaft(task, "refId").unwrap_or_default().to_owned();
            }
        }
        let rang = reihenfolge(d);
        for s in &mut out[anfang..] {
            let mehrere = s.teile.iter().any(|t| t.task != s.teile[0].task);
            s.geordnet = !mehrere || s.teile.iter().all(|t| rang.contains_key(&t.task));
            if s.geordnet {
                s.teile
                    .sort_by_key(|t| rang.get(&t.task).copied().unwrap_or(0));
            }
        }
    }
    out.retain(|s| !s.teile.is_empty() || s.dynamisch);
    out
}

/// Lesbare Form eines Schritts für die Anzeige.
pub fn text(s: &Schritt) -> String {
    let mut t = format!("-- SSIS-Paket {}\n", s.datei);
    if !s.geordnet {
        t.push_str("-- Das Paket legt die Reihenfolge dieser Tasks nicht fest\n");
    } else if s.teile.len() > 1 {
        t.push_str("-- In der Reihenfolge, in der das Paket sie ausführt\n");
    }
    for x in &s.teile {
        let r = match x.rolle {
            Rolle::Quelle => "Datenfluss, Quelle",
            Rolle::Ziel => "Datenfluss, Ziel",
            Rolle::Befehl => "SQL-Befehl",
        };
        t.push_str(&format!(
            "\n-- {r} «{}», Datenbank {}\n{}\n",
            x.name,
            x.db,
            x.sql.replace("\r\n", "\n").trim()
        ));
    }
    t
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn dateien() -> Vec<SourceFile> {
        let f = |path: &str, text: &str| SourceFile {
            path: path.into(),
            text: text.into(),
            encoding: "UTF-8",
        };
        vec![
            f(
                "etl/Quelle.conmgr",
                r#"<DTS:ConnectionManager xmlns:DTS="www.microsoft.com/SqlServer/Dts" DTS:ObjectName="Quelle" DTS:DTSID="{A1}"><DTS:ObjectData><DTS:ConnectionManager DTS:ConnectionString="Data Source=.;Initial Catalog=SRC;"/></DTS:ObjectData></DTS:ConnectionManager>"#,
            ),
            f(
                "etl/Laden.dtsx",
                r#"<DTS:Executable xmlns:DTS="www.microsoft.com/SqlServer/Dts" DTS:ObjectName="Laden">
<DTS:ConnectionManagers><DTS:ConnectionManager DTS:ObjectName="Ziel" DTS:DTSID="{B2}"><DTS:ObjectData><DTS:ConnectionManager DTS:ConnectionString="Server=x;Database=dwh"/></DTS:ObjectData></DTS:ConnectionManager></DTS:ConnectionManagers>
<DTS:Executables>
 <DTS:Executable DTS:ObjectName="Kunde"><DTS:Executables>
  <DTS:Executable DTS:refId="P\K\F" DTS:ObjectName="Fluss"><DTS:ObjectData><pipeline><components>
   <component name="q"><properties><property name="SqlCommand">EXEC dbo.HOLE_KUNDE ?</property><property name="AccessMode">2</property><property name="OpenRowset">[dbo].[ALT]</property></properties><connections><connection connectionManagerID="{A1}:external"/></connections><outputs><output/><output isErrorOut="true"/></outputs></component>
   <component name="z"><properties><property name="OpenRowset">[dbo].[KUNDE_STG]</property><property name="AccessMode">3</property></properties><connections><connection connectionManagerID="x" connectionManagerRefId="Package.ConnectionManagers[Ziel]"/></connections><inputs><input/></inputs><outputs><output isErrorOut="true"/></outputs></component>
  </components></pipeline></DTS:ObjectData></DTS:Executable>
  <DTS:Executable DTS:refId="P\K\W" DTS:ObjectName="Weiter"><DTS:ObjectData><SQLTask:SqlTaskData SQLTask:Connection="{B2}" SQLTask:SqlStatementSource="EXEC dbo.LADE_KUNDE;" xmlns:SQLTask="x"/></DTS:ObjectData></DTS:Executable>
  <DTS:Executable DTS:refId="P\K\L" DTS:ObjectName="Leeren"><DTS:ObjectData><SQLTask:SqlTaskData SQLTask:Connection="{B2}" SQLTask:SqlStatementSource="DELETE FROM dbo.KUNDE_STG;" xmlns:SQLTask="x"/></DTS:ObjectData></DTS:Executable>
 </DTS:Executables><DTS:PrecedenceConstraints><DTS:PrecedenceConstraint DTS:From="P\K\F" DTS:To="P\K\W"/><DTS:PrecedenceConstraint DTS:From="P\K\L" DTS:To="P\K\F"/></DTS:PrecedenceConstraints></DTS:Executable>
 <DTS:Executable DTS:ObjectName="Alt" DTS:Disabled="True"><DTS:ObjectData><SQLTask:SqlTaskData SQLTask:Connection="{B2}" SQLTask:SqlStatementSource="EXEC dbo.ALT;" xmlns:SQLTask="x"/></DTS:ObjectData></DTS:Executable>
 <DTS:Executable><DTS:Property DTS:Name="ObjectName">Einzeln</DTS:Property><DTS:ObjectData><SQLTask:SqlTaskData SQLTask:Connection="{C3}" SQLTask:SqlStatementSource="TRUNCATE TABLE dbo.T" xmlns:SQLTask="x"/></DTS:ObjectData></DTS:Executable>
</DTS:Executables></DTS:Executable>"#,
            ),
        ]
    }

    #[test]
    fn liest_schritte() {
        let s = schritte(&dateien());
        let namen: Vec<&str> = s.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(namen, ["Laden: Kunde", "Laden: Einzeln"]);
        let t: Vec<(Rolle, &str, &str)> = s[0]
            .teile
            .iter()
            .map(|x| (x.rolle, x.db.as_str(), x.sql.as_str()))
            .collect();
        assert_eq!(
            t,
            [
                // Steht in der Datei am Schluss, läuft aber zuerst
                (Rolle::Befehl, "dwh", "DELETE FROM dbo.KUNDE_STG;"),
                (Rolle::Quelle, "SRC", "EXEC dbo.HOLE_KUNDE ?"),
                (Rolle::Ziel, "dwh", "INSERT INTO [dbo].[KUNDE_STG]"),
                (Rolle::Befehl, "dwh", "EXEC dbo.LADE_KUNDE;"),
            ]
        );
        assert_eq!(s[1].teile[0].db, "(Verbindung unbekannt)");
    }
}
