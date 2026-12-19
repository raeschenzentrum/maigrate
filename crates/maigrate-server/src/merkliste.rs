//! Merkliste: Skripte, Objekte, Namen und Code-Stellen, die dem Benutzer beim Durchsehen
//! auffallen. Einträge entstehen mit Rechtsklick in der Oberfläche oder von Hand. Die
//! Reihenfolge ist die Priorität.
//!
//! Die Liste liegt neben den lokalen Regeln in `merkliste.json`. Sie enthält Namen und Code
//! aus dem Bestand des Kunden und gehört darum wie `rules.toml` nicht ins Repo.

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

static LOCK: Mutex<()> = Mutex::new(());

pub const STATUS: [&str; 2] = ["offen", "erledigt"];

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Eintrag {
    pub id: u64,
    /// Name des Objekts oder Skripts; bei Code das Objekt, in dem er steht.
    pub name: String,
    /// `Tabelle`, `View`, `Procedure`, `Skript`, …, `Datenbank`, `Code` oder `Name`.
    pub art: String,
    /// Zusatz, z. B. Pfad im Zip oder Zeilen.
    pub ort: String,
    /// `MS SQL`, `Teradata` oder leer.
    pub seite: String,
    /// Gemerkter Code; leer, wenn das ganze Objekt gemeint ist.
    pub code: String,
    /// Adresse in der Oberfläche (`#…`), um die Stelle wieder zu öffnen.
    pub link: String,
    pub notiz: String,
    pub status: String,
    pub erfasst: String,
    pub geaendert: String,
}

fn file(dir: &Path) -> PathBuf {
    dir.join("merkliste.json")
}

/// Liste lesen. Eine kaputte Datei ist ein Fehler, sonst überschriebe der nächste Eintrag sie.
pub fn load(dir: &Path) -> Result<Vec<Eintrag>> {
    let f = file(dir);
    if !f.exists() {
        return Ok(Vec::new());
    }
    serde_json::from_str(&std::fs::read_to_string(&f)?)
        .with_context(|| format!("{} ist nicht lesbar", f.display()))
}

fn store(dir: &Path, v: &[Eintrag]) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    // Zuerst daneben schreiben: bei einem Abbruch bleibt die alte Liste ganz
    let neu = dir.join("merkliste.json.neu");
    std::fs::write(&neu, serde_json::to_string_pretty(v)?)?;
    std::fs::rename(neu, file(dir))?;
    Ok(())
}

/// Eintrag ans Ende der Liste. Steht dasselbe schon darauf, bleibt die Liste, wie sie ist
/// (ein erledigter Eintrag wird wieder offen). Ergebnis: Id und ob der Eintrag neu ist.
pub fn add(dir: &Path, mut e: Eintrag, wann: &str) -> Result<(u64, bool)> {
    e.name = e.name.trim().to_owned();
    if e.name.is_empty() {
        bail!("Name fehlt");
    }
    if e.name.len() > 400 || e.ort.len() > 1000 || e.link.len() > 4000 || e.notiz.len() > 2000 {
        bail!("Eintrag ist zu lang");
    }
    if e.code.len() > 100_000 {
        bail!("Code ist zu lang (höchstens 100 000 Zeichen)");
    }
    if !e.link.is_empty() && !e.link.starts_with('#') {
        bail!("Link muss mit # beginnen");
    }
    let _g = LOCK.lock().unwrap();
    let mut v = load(dir)?;
    if let Some(x) = v.iter_mut().find(|x| {
        x.name.eq_ignore_ascii_case(&e.name)
            && x.code == e.code
            && x.ort == e.ort
            && x.seite == e.seite
    }) {
        let id = x.id;
        if x.status != "offen" {
            x.status = "offen".into();
            x.geaendert = wann.into();
            store(dir, &v)?;
        }
        return Ok((id, false));
    }
    e.id = v.iter().map(|x| x.id).max().unwrap_or(0) + 1;
    e.status = "offen".into();
    e.erfasst = wann.into();
    e.geaendert = String::new();
    let id = e.id;
    v.push(e);
    store(dir, &v)?;
    Ok((id, true))
}

/// Status, Notiz oder Position ändern. `nach`: neue Position (0 = ganz oben).
pub fn update(
    dir: &Path,
    id: u64,
    status: Option<&str>,
    notiz: Option<&str>,
    nach: Option<usize>,
    wann: &str,
) -> Result<()> {
    let _g = LOCK.lock().unwrap();
    let mut v = load(dir)?;
    let Some(i) = v.iter().position(|x| x.id == id) else {
        bail!("Eintrag {id} steht nicht auf der Merkliste");
    };
    if let Some(s) = status {
        if !STATUS.contains(&s) {
            bail!("Status {s} unbekannt");
        }
        v[i].status = s.into();
    }
    if let Some(n) = notiz {
        if n.len() > 2000 {
            bail!("Notiz ist zu lang");
        }
        v[i].notiz = n.trim().into();
    }
    v[i].geaendert = wann.into();
    if let Some(p) = nach {
        let e = v.remove(i);
        v.insert(p.min(v.len()), e);
    }
    store(dir, &v)
}

pub fn remove(dir: &Path, id: u64) -> Result<()> {
    let _g = LOCK.lock().unwrap();
    let mut v = load(dir)?;
    let n = v.len();
    v.retain(|x| x.id != id);
    if v.len() == n {
        bail!("Eintrag {id} steht nicht auf der Merkliste");
    }
    store(dir, &v)
}

/// Liste als Markdown: zuerst die offenen Einträge, dann die erledigten.
pub fn markdown(v: &[Eintrag]) -> String {
    let mut s = String::from("# Merkliste\n");
    if v.is_empty() {
        s.push_str("\nDie Liste ist leer.\n");
    }
    let mut nr = 0;
    for st in STATUS {
        for e in v.iter().filter(|e| e.status == st) {
            nr += 1;
            let _ = write!(s, "\n## {nr}. {}\n\n{}", e.name, e.art);
            for x in [&e.seite, &e.ort] {
                if !x.is_empty() {
                    let _ = write!(s, " · {x}");
                }
            }
            let _ = writeln!(s, " · {}. Erfasst: {}.", e.status, e.erfasst);
            if !e.notiz.is_empty() {
                let _ = write!(s, "\nNotiz: {}\n", e.notiz);
            }
            if !e.code.is_empty() {
                let _ = write!(s, "\n```sql\n{}\n```\n", e.code.trim_end());
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merken() {
        let d = std::env::temp_dir().join(format!("mg-merk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let e = |n: &str, c: &str| Eintrag {
            name: n.into(),
            art: "Skript".into(),
            code: c.into(),
            ..Default::default()
        };
        let (a, neu) = add(&d, e("a.sql", ""), "heute").unwrap();
        assert!(neu);
        let (b, _) = add(&d, e("a.sql", "SELECT 1"), "heute").unwrap();
        assert_ne!(a, b);
        // Dasselbe nochmals: kein zweiter Eintrag, aber wieder offen
        update(&d, a, Some("erledigt"), Some(" wichtig "), None, "x").unwrap();
        assert_eq!(add(&d, e("A.sql", ""), "heute").unwrap(), (a, false));
        let v = load(&d).unwrap();
        assert_eq!((v.len(), v[0].status.as_str()), (2, "offen"));
        assert_eq!(v[0].notiz, "wichtig");
        update(&d, b, None, None, Some(0), "x").unwrap();
        assert_eq!(load(&d).unwrap()[0].id, b);
        assert!(markdown(&load(&d).unwrap()).contains("```sql\nSELECT 1\n```"));
        assert!(add(&d, e(" ", ""), "").is_err());
        assert!(update(&d, 99, None, None, None, "").is_err());
        remove(&d, a).unwrap();
        // Kaputte Datei: Fehler statt überschreiben
        std::fs::write(d.join("merkliste.json"), "{").unwrap();
        assert!(add(&d, e("b.sql", ""), "").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
