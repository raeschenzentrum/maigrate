//! Merklisten: Skripte, Objekte, Namen und Code-Stellen, die dem Benutzer beim Durchsehen
//! auffallen. Einträge entstehen mit Rechtsklick in der Oberfläche oder von Hand. Es gibt
//! beliebig viele Listen mit Namen; jeder Eintrag steht in einer. Die Reihenfolge ist die
//! Priorität.
//!
//! Alle Listen liegen neben den lokalen Regeln in `merkliste.json`. Die Datei enthält Namen und Code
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
    /// Name der Liste.
    pub liste: String,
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

/// Name der ersten Liste; dahin kommen auch Einträge aus der Zeit mit nur einer Liste.
const ERSTE: &str = "Allgemein";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Listen {
    /// Namen der Listen in der Reihenfolge der Anzeige; nie leer.
    pub listen: Vec<String>,
    pub eintraege: Vec<Eintrag>,
}

impl Listen {
    /// Vorhandene Liste, ohne Unterschied von Gross/Klein, in ihrer Schreibweise.
    fn finde(&self, name: &str) -> Option<String> {
        let n = name.trim().to_lowercase();
        self.listen.iter().find(|l| l.to_lowercase() == n).cloned()
    }

    fn muss(&self, name: &str) -> Result<String> {
        self.finde(name)
            .with_context(|| format!("Merkliste «{}» gibt es nicht", name.trim()))
    }

    /// Neuer Listenname: nicht leer, nicht zu lang, noch nicht vergeben.
    fn frei(&self, name: &str) -> Result<String> {
        let n = name.trim();
        if n.is_empty() {
            bail!("Name der Liste fehlt");
        }
        if n.chars().count() > 80 || n.contains(char::is_control) {
            bail!("Name der Liste ist zu lang oder hat unerlaubte Zeichen");
        }
        if let Some(l) = self.finde(n) {
            bail!("Merkliste «{l}» gibt es schon");
        }
        Ok(n.to_owned())
    }
}

/// Listen lesen. Eine kaputte Datei ist ein Fehler, sonst überschriebe der nächste Eintrag sie.
pub fn load(dir: &Path) -> Result<Listen> {
    let f = file(dir);
    let mut l = Listen::default();
    if f.exists() {
        // Früher stand nur eine Liste in der Datei, als Array
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Datei {
            Alt(Vec<Eintrag>),
            Neu(Listen),
        }
        let text = std::fs::read_to_string(&f)?;
        l = match serde_json::from_str(&text)
            .with_context(|| format!("{} ist nicht lesbar", f.display()))?
        {
            Datei::Alt(eintraege) => Listen {
                listen: Vec::new(),
                eintraege,
            },
            Datei::Neu(l) => l,
        };
    }
    // Einträge ohne Liste und Listen, die nur in Einträgen vorkommen
    for e in &mut l.eintraege {
        if e.liste.is_empty() {
            e.liste = l.listen.first().map_or(ERSTE, |x| x.as_str()).to_owned();
        }
        if !l.listen.contains(&e.liste) {
            l.listen.push(e.liste.clone());
        }
    }
    if l.listen.is_empty() {
        l.listen.push(ERSTE.into());
    }
    Ok(l)
}

fn store(dir: &Path, v: &Listen) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    // Zuerst daneben schreiben: bei einem Abbruch bleibt die alte Datei ganz
    let neu = dir.join("merkliste.json.neu");
    std::fs::write(&neu, serde_json::to_string_pretty(v)?)?;
    std::fs::rename(neu, file(dir))?;
    Ok(())
}

/// Neue, leere Liste.
pub fn liste_neu(dir: &Path, name: &str) -> Result<()> {
    let _g = LOCK.lock().unwrap();
    let mut v = load(dir)?;
    let n = v.frei(name)?;
    v.listen.push(n);
    store(dir, &v)
}

/// Liste umbenennen; die Einträge kommen mit.
pub fn liste_um(dir: &Path, alt: &str, neu: &str) -> Result<()> {
    let _g = LOCK.lock().unwrap();
    let mut v = load(dir)?;
    let alt = v.muss(alt)?;
    // Nur Gross/Klein ändern ist erlaubt
    let mut andere = v.clone();
    andere.listen.retain(|l| *l != alt);
    let neu = andere.frei(neu)?;
    for l in v.listen.iter_mut().filter(|l| **l == alt) {
        l.clone_from(&neu);
    }
    for e in v.eintraege.iter_mut().filter(|e| e.liste == alt) {
        e.liste.clone_from(&neu);
    }
    store(dir, &v)
}

/// Liste samt Einträgen löschen.
pub fn liste_weg(dir: &Path, name: &str) -> Result<()> {
    let _g = LOCK.lock().unwrap();
    let mut v = load(dir)?;
    let n = v.muss(name)?;
    v.listen.retain(|l| *l != n);
    v.eintraege.retain(|e| e.liste != n);
    store(dir, &v)
}

/// Eintrag ans Ende seiner Liste (ohne Angabe: der ersten). Steht dasselbe schon darauf,
/// bleibt die Liste, wie sie ist (ein erledigter Eintrag wird wieder offen). Ergebnis: Id und
/// ob der Eintrag neu ist.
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
    e.liste = if e.liste.trim().is_empty() {
        v.listen[0].clone()
    } else {
        v.muss(&e.liste)?
    };
    if let Some(x) = v.eintraege.iter_mut().find(|x| {
        x.liste == e.liste
            && x.name.eq_ignore_ascii_case(&e.name)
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
    e.id = v.eintraege.iter().map(|x| x.id).max().unwrap_or(0) + 1;
    e.status = "offen".into();
    e.erfasst = wann.into();
    e.geaendert = String::new();
    let id = e.id;
    v.eintraege.push(e);
    store(dir, &v)?;
    Ok((id, true))
}

/// Was an einem Eintrag ändert; `None` bleibt.
#[derive(Debug, Default)]
pub struct Aenderung<'a> {
    pub status: Option<&'a str>,
    pub notiz: Option<&'a str>,
    /// In diese Liste verschieben, ans Ende.
    pub liste: Option<&'a str>,
    /// Neue Position unter allen Einträgen (0 = ganz oben).
    pub nach: Option<usize>,
}

pub fn update(dir: &Path, id: u64, a: &Aenderung, wann: &str) -> Result<()> {
    let _g = LOCK.lock().unwrap();
    let mut v = load(dir)?;
    let ziel = a.liste.map(|l| v.muss(l)).transpose()?;
    let l = &mut v.eintraege;
    let Some(i) = l.iter().position(|x| x.id == id) else {
        bail!("Eintrag {id} steht nicht auf der Merkliste");
    };
    if let Some(s) = a.status {
        if !STATUS.contains(&s) {
            bail!("Status {s} unbekannt");
        }
        l[i].status = s.into();
    }
    if let Some(n) = a.notiz {
        if n.len() > 2000 {
            bail!("Notiz ist zu lang");
        }
        l[i].notiz = n.trim().into();
    }
    l[i].geaendert = wann.into();
    if let Some(z) = ziel.filter(|z| *z != l[i].liste) {
        let mut e = l.remove(i);
        e.liste = z;
        l.push(e);
    } else if let Some(p) = a.nach {
        let e = l.remove(i);
        l.insert(p.min(l.len()), e);
    }
    store(dir, &v)
}

pub fn remove(dir: &Path, id: u64) -> Result<()> {
    let _g = LOCK.lock().unwrap();
    let mut v = load(dir)?;
    let n = v.eintraege.len();
    v.eintraege.retain(|x| x.id != id);
    if v.eintraege.len() == n {
        bail!("Eintrag {id} steht nicht auf der Merkliste");
    }
    store(dir, &v)
}

/// Eine Liste (oder alle) als Markdown: zuerst die offenen Einträge, dann die erledigten.
pub fn markdown(v: &Listen, liste: Option<&str>) -> Result<String> {
    let namen = match liste {
        Some(l) => vec![v.muss(l)?],
        None => v.listen.clone(),
    };
    let mut s = String::new();
    for n in namen {
        if !s.is_empty() {
            s.push('\n');
        }
        let _ = writeln!(s, "# Merkliste: {n}");
        let mut nr = 0;
        for st in STATUS {
            for e in v
                .eintraege
                .iter()
                .filter(|e| e.liste == n && e.status == st)
            {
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
        if nr == 0 {
            s.push_str("\nDie Liste ist leer.\n");
        }
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("mg-merk-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn e(n: &str, code: &str, liste: &str) -> Eintrag {
        Eintrag {
            name: n.into(),
            art: "Skript".into(),
            code: code.into(),
            liste: liste.into(),
            ..Default::default()
        }
    }

    #[test]
    fn merken() {
        let d = dir("a");
        let (a, neu) = add(&d, e("a.sql", "", ""), "heute").unwrap();
        assert!(neu);
        let (b, _) = add(&d, e("a.sql", "SELECT 1", ""), "heute").unwrap();
        assert_ne!(a, b);
        // Dasselbe nochmals: kein zweiter Eintrag, aber wieder offen
        let x = Aenderung {
            status: Some("erledigt"),
            notiz: Some(" wichtig "),
            ..Default::default()
        };
        update(&d, a, &x, "x").unwrap();
        assert_eq!(
            add(&d, e("A.sql", "", "allgemein"), "heute").unwrap(),
            (a, false)
        );
        let v = load(&d).unwrap().eintraege;
        assert_eq!((v.len(), v[0].status.as_str()), (2, "offen"));
        assert_eq!(v[0].notiz, "wichtig");
        let x = Aenderung {
            nach: Some(0),
            ..Default::default()
        };
        update(&d, b, &x, "x").unwrap();
        assert_eq!(load(&d).unwrap().eintraege[0].id, b);
        assert!(add(&d, e(" ", "", ""), "").is_err());
        assert!(update(&d, 99, &x, "").is_err());
        remove(&d, a).unwrap();
        // Kaputte Datei: Fehler statt überschreiben
        std::fs::write(file(&d), "{").unwrap();
        assert!(add(&d, e("b.sql", "", ""), "").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn mehrere_listen() {
        let d = dir("b");
        // Datei aus der Zeit mit einer Liste: ein Array ohne Listennamen
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            file(&d),
            r#"[{"id":7,"name":"alt.sql","art":"Skript","notiz":"n","status":"offen"}]"#,
        )
        .unwrap();
        let v = load(&d).unwrap();
        assert_eq!(v.listen, [ERSTE]);
        assert_eq!(v.eintraege[0].liste, ERSTE);
        liste_neu(&d, " Updates ").unwrap();
        assert!(liste_neu(&d, "UPDATES").is_err());
        assert!(liste_neu(&d, " ").is_err());
        assert!(add(&d, e("a.sql", "", "gibt es nicht"), "").is_err());
        // Derselbe Name darf in zwei Listen stehen
        let (id, neu) = add(&d, e("alt.sql", "", "Updates"), "").unwrap();
        assert_eq!((id, neu), (8, true));
        let x = Aenderung {
            liste: Some("Updates"),
            ..Default::default()
        };
        update(&d, 7, &x, "").unwrap();
        liste_um(&d, "Updates", "updates").unwrap();
        assert!(liste_um(&d, "updates", "Allgemein").is_err());
        let v = load(&d).unwrap();
        assert_eq!(v.listen, [ERSTE, "updates"]);
        assert!(v.eintraege.iter().all(|e| e.liste == "updates"));
        assert_eq!(v.eintraege[1].notiz, "n");
        let m = markdown(&v, Some("updates")).unwrap();
        assert!(m.starts_with("# Merkliste: updates\n") && m.contains("## 2. alt.sql"));
        assert!(markdown(&v, None).unwrap().contains("Die Liste ist leer."));
        liste_weg(&d, "updates").unwrap();
        liste_weg(&d, ERSTE).unwrap();
        // Ganz ohne Liste geht es nicht
        let v = load(&d).unwrap();
        assert_eq!((v.listen.len(), v.eintraege.len()), (1, 0));
        let _ = std::fs::remove_dir_all(&d);
    }
}
