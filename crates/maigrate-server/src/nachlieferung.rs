//! Nachliefer-Liste (U9, U16): Objekte, die im Export fehlen und nachgeliefert werden sollen.
//!
//! Ein Eintrag entsteht, wenn im Chat «Nachliefern» oder «Wird nachgeliefert» gewählt wird.
//! Jeder Eintrag hat eine ausführliche Beschreibung (was das Objekt ist, wo es gebraucht wird,
//! was ohne es fehlt, wie man es nachliefert). Die Reihenfolge der Liste ist die Priorität.
//!
//! Die Liste liegt neben den lokalen Regeln in `nachlieferung.json`. Sie enthält Namen aus dem
//! Bestand des Kunden und gehört darum wie `rules.toml` nicht ins Repo.

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

static LOCK: Mutex<()> = Mutex::new(());

pub const STATUS: [&str; 4] = ["offen", "angefragt", "geliefert", "verworfen"];

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Eintrag {
    /// Schlüssel wie in den Regeln: Procedure ohne Datenbank, sonst `DB.schema.NAME`.
    pub name: String,
    /// `Procedure`, `Function` oder `Tabelle/View`.
    pub art: String,
    pub titel: String,
    /// Kurz: wie viele Objekte es brauchen.
    pub wirkung: String,
    /// Ausführlich, mehrzeilig.
    pub beschreibung: String,
    /// `offen`, `angefragt`, `geliefert`, `verworfen`.
    pub status: String,
    #[serde(default)]
    pub notiz: String,
    /// Lauf, Datum, Benutzer.
    pub erfasst: String,
    #[serde(default)]
    pub geaendert: String,
}

fn file(dir: &Path) -> PathBuf {
    dir.join("nachlieferung.json")
}

pub fn load(dir: &Path) -> Vec<Eintrag> {
    std::fs::read_to_string(file(dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn store(dir: &Path, v: &[Eintrag]) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(file(dir), serde_json::to_string_pretty(v)?)?;
    Ok(())
}

/// Eintrag anlegen oder Beschreibung und Wirkung auffrischen. Ein verworfener Eintrag wird
/// wieder offen. Neue Einträge kommen ans Ende.
pub fn upsert(dir: &Path, e: Eintrag) -> Result<()> {
    let _g = LOCK.lock().unwrap();
    let mut v = load(dir);
    match v.iter_mut().find(|x| x.name.eq_ignore_ascii_case(&e.name)) {
        Some(x) => {
            x.beschreibung = e.beschreibung;
            x.wirkung = e.wirkung;
            x.titel = e.titel;
            if x.status == "verworfen" {
                x.status = "offen".into();
            }
            x.geaendert = e.erfasst;
        }
        None => v.push(e),
    }
    store(dir, &v)
}

/// Ist das Objekt auf der Liste (in einem Status ausser «verworfen»)?
pub fn hat(dir: &Path, name: &str) -> bool {
    load(dir)
        .iter()
        .any(|x| x.name.eq_ignore_ascii_case(name) && x.status != "verworfen")
}

/// Status, Notiz oder Position ändern. `nach`: neue Position (0 = ganz oben).
pub fn update(
    dir: &Path,
    name: &str,
    status: Option<&str>,
    notiz: Option<&str>,
    nach: Option<usize>,
    wann: &str,
) -> Result<Vec<Eintrag>> {
    let _g = LOCK.lock().unwrap();
    let mut v = load(dir);
    let Some(i) = v.iter().position(|x| x.name.eq_ignore_ascii_case(name)) else {
        bail!("{name} steht nicht auf der Nachliefer-Liste");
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
    store(dir, &v)?;
    Ok(v)
}

/// Eintrag löschen.
pub fn remove(dir: &Path, name: &str) -> Result<()> {
    let _g = LOCK.lock().unwrap();
    let mut v = load(dir);
    let n = v.len();
    v.retain(|x| !x.name.eq_ignore_ascii_case(name));
    if v.len() == n {
        bail!("{name} steht nicht auf der Nachliefer-Liste");
    }
    store(dir, &v)
}

/// Liste als Markdown, zum Weitergeben an die Leute mit Zugriff aufs Altsystem.
pub fn markdown(v: &[Eintrag]) -> String {
    let mut s = String::from("# Nachlieferung: fehlende Objekte aus dem Altsystem\n\n");
    let offen: Vec<&Eintrag> = v.iter().filter(|e| e.status != "verworfen").collect();
    if offen.is_empty() {
        s.push_str("Die Liste ist leer.\n");
        return s;
    }
    s.push_str(
        "Diese Objekte fehlen im Export. Ohne sie kann mAIgrate die Objekte, die sie brauchen, \
         nicht übersetzen oder nicht einspielen. Die Reihenfolge ist die Priorität.\n\n\
         So liefert man nach: das Skript des Objekts aus dem Altsystem exportieren \
         (SQL Server Management Studio: Rechtsklick auf das Objekt, «Skript als» → «CREATE»). \
         Die Dateien in einen Zip legen. Beim nächsten Lauf gibt man den Zip als Zusatz an.\n\n\
         | Nr | Objekt | Art | Status | Wirkung | Notiz |\n|---:|---|---|---|---|---|\n",
    );
    for (i, e) in offen.iter().enumerate() {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} |",
            i + 1,
            e.name,
            e.art,
            e.status,
            e.wirkung,
            e.notiz.replace('\n', " ")
        );
    }
    for (i, e) in offen.iter().enumerate() {
        let _ = write!(
            s,
            "\n## {}. {}\n\nStatus: {}. Erfasst: {}.\n\n{}\n",
            i + 1,
            e.titel,
            e.status,
            e.erfasst,
            e.beschreibung
        );
        if !e.notiz.is_empty() {
            let _ = writeln!(s, "\nNotiz: {}", e.notiz);
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liste_pflegen() {
        let d = std::env::temp_dir().join(format!("mg-nl-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let e = |n: &str| Eintrag {
            name: n.into(),
            art: "Procedure".into(),
            titel: format!("Procedure {n}"),
            status: "offen".into(),
            ..Default::default()
        };
        upsert(&d, e("A")).unwrap();
        upsert(&d, e("B")).unwrap();
        upsert(&d, e("a")).unwrap();
        assert_eq!(load(&d).len(), 2);
        let v = update(
            &d,
            "B",
            Some("angefragt"),
            Some("Mail an X"),
            Some(0),
            "heute",
        )
        .unwrap();
        assert_eq!(v[0].name, "B");
        assert_eq!(v[0].status, "angefragt");
        assert!(update(&d, "B", Some("weg"), None, None, "").is_err());
        update(&d, "A", Some("verworfen"), None, None, "").unwrap();
        assert!(!hat(&d, "a"));
        assert!(markdown(&load(&d)).contains("| 1 | B |"));
        upsert(&d, e("A")).unwrap();
        assert!(hat(&d, "A"));
        remove(&d, "A").unwrap();
        assert_eq!(load(&d).len(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }
}
