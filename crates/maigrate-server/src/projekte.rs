//! Projekte: je Quelle eigene Läufe, Regeln, Merklisten, Nachlieferung und Beschreibungen.
//!
//! Die Liste steht in `<jobs_dir>/projekte.json`. Die Dateien eines Projekts liegen unter
//! `<rules.dir>/projekte/<id>/` (Entscheide aus dem Chat in `rules.toml`, dazu
//! `merkliste.json`, `nachlieferung.json`, `beschreibungen.json`). Beides enthält Namen aus dem
//! Kundenbestand und gehört nicht ins Repo.
//!
//! Heute hat ein Projekt genau eine Quelle: ein Zip oder einen Ordner. Das Format kennt schon
//! eine Liste von Quellen mit Art, damit später mehrere Zips, eine Datenbank oder ein
//! Git-Repository dazukommen können. Jedes Zip, das noch zu keinem Projekt gehört, bekommt von
//! selbst eines.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Eine Quelle eines Projekts. Weitere Arten (Datenbank, Git) kommen hier dazu.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "art", rename_all = "lowercase")]
pub enum Quelle {
    Zip { pfad: String },
    Ordner { pfad: String },
}

impl Quelle {
    /// Zip oder Ordner auf dem Server.
    pub fn neu(pfad: &str) -> Result<Self> {
        let p = std::fs::canonicalize(pfad.trim())
            .with_context(|| format!("Quelle nicht gefunden: {}", pfad.trim()))?;
        let pfad = p.display().to_string();
        if p.is_dir() {
            Ok(Quelle::Ordner { pfad })
        } else if ist_zip(&p) {
            Ok(Quelle::Zip { pfad })
        } else {
            bail!("Quelle ist weder Zip-Datei noch Ordner: {pfad}")
        }
    }

    pub fn pfad(&self) -> &str {
        match self {
            Quelle::Zip { pfad } | Quelle::Ordner { pfad } => pfad,
        }
    }

    fn name(&self) -> String {
        dateiname(self.pfad())
    }

    fn ansicht(&self) -> Value {
        let meta = std::fs::metadata(self.pfad()).ok();
        let zeit = meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs());
        json!({
            "art": match self { Quelle::Zip { .. } => "zip", Quelle::Ordner { .. } => "ordner" },
            "pfad": self.pfad(),
            "name": self.name(),
            "bytes": meta.as_ref().filter(|m| m.is_file()).map(|m| m.len()),
            "geaendert": zeit,
            "vorhanden": meta.is_some(),
        })
    }
}

fn ist_zip(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip"))
}

fn dateiname(pfad: &str) -> String {
    pfad.rsplit('/').next().unwrap_or(pfad).to_owned()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Projekt {
    /// Kurzname für Ordner und API: Kleinbuchstaben, Ziffern, `-`. Bleibt beim Umbenennen.
    pub id: String,
    pub name: String,
    pub quellen: Vec<Quelle>,
    /// Ersetzte Quellen; ihre Läufe gehören weiter zum Projekt.
    pub fruehere: Vec<String>,
    pub erstellt: u64,
    pub archiviert: bool,
}

impl Projekt {
    /// Die Quelle für Läufe und Lineage. Mehrere Quellen kann mAIgrate noch nicht verbinden.
    pub fn pfad(&self) -> Result<&str> {
        match self.quellen.as_slice() {
            [q] => Ok(q.pfad()),
            [] => bail!("Projekt «{}» hat keine Quelle", self.name),
            _ => bail!("Projekt «{}»: mehrere Quellen gehen noch nicht", self.name),
        }
    }

    fn hat(&self, pfad: &str) -> bool {
        self.quellen.iter().any(|q| q.pfad() == pfad)
    }

    pub fn ansicht(&self) -> Value {
        json!({
            "id": self.id, "name": self.name, "erstellt": self.erstellt,
            "archiviert": self.archiviert, "fruehere": self.fruehere,
            "quellen": self.quellen.iter().map(Quelle::ansicht).collect::<Vec<_>>(),
        })
    }
}

pub struct Ablage {
    datei: PathBuf,
    regeln: PathBuf,
    liste: Mutex<Vec<Projekt>>,
}

/// Läufe aus der Zeit vor den Projekten: Quelle und wie oft sie vorkommt.
type Haeufigkeit = HashMap<String, usize>;

impl Ablage {
    /// Liest die Projekte. Gibt es noch keine, entsteht je Zip eines, und die bisherigen Regeln
    /// und Listen werden darauf verteilt. Die alten Dateien bleiben unverändert liegen.
    pub fn laden(
        jobs_dir: &Path,
        regeln: &Path,
        zips: &[String],
        laeufe: &Haeufigkeit,
        jetzt: u64,
    ) -> Result<Self> {
        let datei = jobs_dir.join("projekte.json");
        let neu = !datei.exists();
        let liste: Vec<Projekt> = if neu {
            Vec::new()
        } else {
            let t = std::fs::read_to_string(&datei)
                .with_context(|| format!("{} lesen", datei.display()))?;
            serde_json::from_str(&t).with_context(|| format!("{} ungültig", datei.display()))?
        };
        let a = Self {
            datei,
            regeln: regeln.to_owned(),
            liste: Mutex::new(liste),
        };
        if neu {
            let mut l = a.liste.lock().unwrap();
            ergaenze(&mut l, zips, jetzt);
            a.verteile(&l, laeufe)?;
            // Zuletzt: bricht das Verteilen ab, beginnt der nächste Start von vorn
            a.speichere(&l)?;
        } else {
            a.abgleich(zips, jetzt)?;
        }
        Ok(a)
    }

    fn speichere(&self, l: &[Projekt]) -> Result<()> {
        let tmp = self.datei.with_extension("json.neu");
        std::fs::write(&tmp, serde_json::to_string_pretty(l)?)
            .with_context(|| format!("{} schreiben", tmp.display()))?;
        std::fs::rename(&tmp, &self.datei)
            .with_context(|| format!("{} schreiben", self.datei.display()))
    }

    /// Ändert die Liste; schlägt das Speichern fehl, bleibt sie, wie sie war.
    fn aendere<T>(&self, f: impl FnOnce(&mut Vec<Projekt>) -> Result<T>) -> Result<T> {
        let mut l = self.liste.lock().unwrap();
        let mut neu = l.clone();
        let r = f(&mut neu)?;
        self.speichere(&neu)?;
        *l = neu;
        Ok(r)
    }

    /// Je Zip ohne Projekt eines anlegen.
    pub fn abgleich(&self, zips: &[String], jetzt: u64) -> Result<()> {
        let fehlt = {
            let l = self.liste.lock().unwrap();
            zips.iter().any(|z| !bekannt(&l, z))
        };
        if fehlt {
            self.aendere(|l| {
                ergaenze(l, zips, jetzt);
                Ok(())
            })?;
        }
        Ok(())
    }

    pub fn alle(&self) -> Vec<Projekt> {
        self.liste.lock().unwrap().clone()
    }

    pub fn finde(&self, id: &str) -> Option<Projekt> {
        self.liste
            .lock()
            .unwrap()
            .iter()
            .find(|p| p.id == id)
            .cloned()
    }

    /// Projekt zu einer Quelle, auch zu einer ersetzten.
    pub fn zu_quelle(&self, pfad: &str) -> Option<Projekt> {
        let l = self.liste.lock().unwrap();
        l.iter()
            .find(|p| p.hat(pfad))
            .or_else(|| l.iter().find(|p| p.fruehere.iter().any(|f| f == pfad)))
            .cloned()
    }

    /// Ordner mit Regeln und Listen. Ohne Projekt (Läufe über die API auf einem beliebigen
    /// Pfad) gilt der gemeinsame Ordner wie bei der CLI.
    pub fn ordner(&self, id: &str) -> PathBuf {
        if id.is_empty() {
            self.regeln.clone()
        } else {
            self.regeln.join("projekte").join(id)
        }
    }

    pub fn anlegen(&self, name: Option<&str>, pfad: &str, jetzt: u64) -> Result<Projekt> {
        let q = Quelle::neu(pfad)?;
        self.aendere(|l| {
            if let Some(p) = l.iter().find(|p| p.hat(q.pfad())) {
                bail!("Diese Quelle gehört schon zum Projekt «{}»", p.name);
            }
            let n = match name.map(str::trim).filter(|n| !n.is_empty()) {
                Some(n) => frei(l, n, "")?,
                None => vorschlag(l, &q.name()),
            };
            let p = Projekt {
                id: kennung(l, &n),
                name: n,
                quellen: vec![q],
                erstellt: jetzt,
                ..Default::default()
            };
            l.push(p.clone());
            Ok(p)
        })
    }

    pub fn umbenennen(&self, id: &str, name: &str) -> Result<()> {
        self.aendere(|l| {
            let n = frei(l, name, id)?;
            muss(l, id)?.name = n;
            Ok(())
        })
    }

    pub fn archivieren(&self, id: &str, ja: bool) -> Result<()> {
        self.aendere(|l| {
            muss(l, id)?.archiviert = ja;
            Ok(())
        })
    }

    /// Andere Quelle für das Projekt. Hat die Quelle schon ein eigenes, noch leeres Projekt
    /// (ohne Läufe, ohne Dateien), fällt dieses weg.
    pub fn quelle_setzen(
        &self,
        id: &str,
        pfad: &str,
        hat_laeufe: impl Fn(&str) -> bool,
    ) -> Result<()> {
        let q = Quelle::neu(pfad)?;
        self.aendere(|l| {
            muss(l, id)?;
            if let Some(i) = l.iter().position(|p| p.id != id && p.hat(q.pfad())) {
                if hat_laeufe(&l[i].id) || self.ordner(&l[i].id).exists() {
                    bail!("Diese Quelle gehört schon zum Projekt «{}»", l[i].name);
                }
                l.remove(i);
            }
            let p = muss(l, id)?;
            let alt = std::mem::replace(&mut p.quellen, vec![q.clone()]);
            for a in alt {
                if a != q && !p.fruehere.iter().any(|f| f == a.pfad()) {
                    p.fruehere.push(a.pfad().to_owned());
                }
            }
            p.fruehere.retain(|f| f != q.pfad());
            Ok(())
        })
    }

    /// Bisherige Dateien auf die Projekte verteilen: Einträge mit bekannter Quelle zu ihrem
    /// Projekt, alles andere zum Projekt mit den meisten Läufen.
    fn verteile(&self, l: &[Projekt], laeufe: &Haeufigkeit) -> Result<()> {
        let anzahl = |p: &Projekt| {
            laeufe
                .iter()
                .filter(|(q, _)| p.hat(q))
                .map(|(_, n)| n)
                .sum::<usize>()
        };
        let Some(haupt) = l.iter().rev().max_by_key(|p| anzahl(p)) else {
            return Ok(());
        };
        let lies = |n: &str| -> Result<Option<Value>> {
            let f = self.regeln.join(n);
            if !f.exists() {
                return Ok(None);
            }
            let t = std::fs::read_to_string(&f)?;
            Ok(Some(
                serde_json::from_str(&t).with_context(|| format!("{} ungültig", f.display()))?,
            ))
        };
        let ablegen = |id: &str, n: &str, text: &[u8]| -> Result<()> {
            let d = self.ordner(id);
            std::fs::create_dir_all(&d)?;
            std::fs::write(d.join(n), text).with_context(|| format!("{n} für Projekt {id}"))
        };
        for n in ["rules.toml", "nachlieferung.json"] {
            if let Ok(t) = std::fs::read(self.regeln.join(n)) {
                ablegen(&haupt.id, n, &t)?;
            }
        }
        if let Some(m) = lies("merkliste.json")? {
            // Altes Format: nur eine Liste von Einträgen
            let eintraege = m["eintraege"].as_array().or(m.as_array());
            for p in l {
                let meine: Vec<&Value> = eintraege
                    .into_iter()
                    .flatten()
                    .filter(|e| {
                        let link = e["link"].as_str().unwrap_or_default();
                        let von = l.iter().find(|p| {
                            p.quellen.iter().any(|q| {
                                crate::decode(link)
                                    .split(['&', '#'])
                                    .any(|t| t.strip_prefix("quelle=") == Some(q.pfad()))
                            })
                        });
                        von.unwrap_or(haupt).id == p.id
                    })
                    .collect();
                // Leere Listen bleiben beim Hauptprojekt
                let listen: Vec<&Value> = m["listen"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|n| {
                        meine.iter().any(|e| e["liste"] == **n)
                            || (p.id == haupt.id
                                && !eintraege.into_iter().flatten().any(|e| e["liste"] == **n))
                    })
                    .collect();
                if !meine.is_empty() || !listen.is_empty() {
                    let v = if m.is_array() {
                        json!(meine)
                    } else {
                        json!({"listen": listen, "eintraege": meine})
                    };
                    ablegen(&p.id, "merkliste.json", &serde_json::to_vec_pretty(&v)?)?;
                }
            }
        }
        if let Some(b) = lies("beschreibungen.json")? {
            for p in l {
                let meine: Vec<&Value> = b
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|e| {
                        let von = l
                            .iter()
                            .find(|p| p.quellen.iter().any(|q| e["quelle"] == q.name().as_str()));
                        von.unwrap_or(haupt).id == p.id
                    })
                    .collect();
                if !meine.is_empty() {
                    ablegen(
                        &p.id,
                        "beschreibungen.json",
                        &serde_json::to_vec_pretty(&meine)?,
                    )?;
                }
            }
        }
        Ok(())
    }
}

fn bekannt(l: &[Projekt], pfad: &str) -> bool {
    l.iter()
        .any(|p| p.hat(pfad) || p.fruehere.iter().any(|f| f == pfad))
}

fn ergaenze(l: &mut Vec<Projekt>, zips: &[String], jetzt: u64) {
    for z in zips {
        if bekannt(l, z) {
            continue;
        }
        let name = vorschlag(l, &dateiname(z));
        l.push(Projekt {
            id: kennung(l, &name),
            name,
            quellen: vec![Quelle::Zip { pfad: z.clone() }],
            erstellt: jetzt,
            ..Default::default()
        });
    }
}

fn muss<'a>(l: &'a mut [Projekt], id: &str) -> Result<&'a mut Projekt> {
    l.iter_mut()
        .find(|p| p.id == id)
        .with_context(|| format!("Projekt {id} gibt es nicht"))
}

/// Name prüfen: nicht leer, nicht zu lang, bei keinem anderen Projekt als `id` vergeben.
fn frei(l: &[Projekt], name: &str, id: &str) -> Result<String> {
    let n = name.trim();
    if n.is_empty() {
        bail!("Name des Projekts fehlt");
    }
    if n.chars().count() > 80 {
        bail!("Name des Projekts ist zu lang (höchstens 80 Zeichen)");
    }
    if l.iter()
        .any(|p| p.id != id && p.name.to_lowercase() == n.to_lowercase())
    {
        bail!("Projekt «{n}» gibt es schon");
    }
    Ok(n.to_owned())
}

/// Name aus dem Dateinamen: ohne Endung, `_` als Leerzeichen, bei Bedarf mit Nummer.
fn vorschlag(l: &[Projekt], datei: &str) -> String {
    let stamm = match datei.rsplit_once('.') {
        Some((s, e)) if e.eq_ignore_ascii_case("zip") => s,
        _ => datei,
    };
    let n: String = stamm.replace('_', " ").trim().chars().take(70).collect();
    let n = if n.is_empty() { "Projekt".into() } else { n };
    (1..)
        .map(|i| {
            if i == 1 {
                n.clone()
            } else {
                format!("{n} ({i})")
            }
        })
        .find(|x| frei(l, x, "").is_ok())
        .unwrap()
}

fn kennung(l: &[Projekt], name: &str) -> String {
    let mut s = String::new();
    for c in name.to_lowercase().chars() {
        match c {
            'ä' => s.push_str("ae"),
            'ö' => s.push_str("oe"),
            'ü' => s.push_str("ue"),
            c if c.is_ascii_alphanumeric() => s.push(c),
            _ if !s.is_empty() && !s.ends_with('-') => s.push('-'),
            _ => {}
        }
    }
    let s: String = s.chars().take(40).collect();
    let s = s.trim_matches('-');
    let s = if s.is_empty() { "projekt" } else { s };
    (1..)
        .map(|i| {
            if i == 1 {
                s.to_owned()
            } else {
                format!("{s}-{i}")
            }
        })
        .find(|x| !l.iter().any(|p| p.id == *x))
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Ort(PathBuf);
    impl Ort {
        fn neu(n: &str) -> Self {
            let d = std::env::temp_dir().join(format!("maigrate-proj-{n}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(d.join("regeln")).unwrap();
            Self(std::fs::canonicalize(&d).unwrap())
        }
        fn zip(&self, n: &str) -> String {
            let p = self.0.join(n);
            std::fs::write(&p, "PK").unwrap();
            p.display().to_string()
        }
        fn laden(&self, zips: &[String], l: &Haeufigkeit) -> Result<Ablage> {
            Ablage::laden(&self.0, &self.0.join("regeln"), zips, l, 1)
        }
    }
    impl Drop for Ort {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn json_in(a: &Ablage, id: &str, n: &str) -> Value {
        serde_json::from_slice(&std::fs::read(a.ordner(id).join(n)).unwrap()).unwrap()
    }

    #[test]
    fn bestand_verteilen() {
        let o = Ort::neu("verteilen");
        let (a, b) = (o.zip("Auszug_A.zip"), o.zip("Beispiel_B.zip"));
        let r = o.0.join("regeln");
        std::fs::write(r.join("rules.toml"), "# Entscheid\n").unwrap();
        std::fs::write(r.join("nachlieferung.json"), "[]").unwrap();
        let link = |p: &str| format!("#lineage=&quelle={}&objekt=X", p.replace('/', "%2F"));
        let m = json!({"listen": ["L1", "L2", "Leer"], "eintraege": [
            {"id": 1, "liste": "L1", "link": link(&b)},
            {"id": 2, "liste": "L2", "link": link(&a)},
            {"id": 3, "liste": "L2", "link": "#lauf=3"}]});
        std::fs::write(r.join("merkliste.json"), m.to_string()).unwrap();
        let bs = json!([{"id": "X", "quelle": "Beispiel_B.zip"}, {"id": "Y", "quelle": "weg.zip"}]);
        std::fs::write(r.join("beschreibungen.json"), bs.to_string()).unwrap();
        let laeufe = Haeufigkeit::from([(a.clone(), 5), (b.clone(), 1)]);
        let p = o.laden(&[b.clone(), a.clone()], &laeufe).unwrap();
        assert_eq!(p.zu_quelle(&a).unwrap().name, "Auszug A");
        // Regeln nur beim Projekt mit den meisten Läufen
        assert!(p.ordner("auszug-a").join("rules.toml").exists());
        assert!(!p.ordner("beispiel-b").join("rules.toml").exists());
        let (ma, mb) = (
            json_in(&p, "auszug-a", "merkliste.json"),
            json_in(&p, "beispiel-b", "merkliste.json"),
        );
        assert_eq!(ma["listen"], json!(["L2", "Leer"]));
        assert_eq!(ma["eintraege"].as_array().unwrap().len(), 2);
        assert_eq!(mb["listen"], json!(["L1"]));
        assert_eq!(
            json_in(&p, "beispiel-b", "beschreibungen.json")[0]["id"],
            "X"
        );
        assert_eq!(json_in(&p, "auszug-a", "beschreibungen.json")[0]["id"], "Y");
        // Die alten Dateien bleiben, ein zweiter Start verteilt nicht noch einmal
        assert!(r.join("merkliste.json").exists());
        std::fs::remove_file(p.ordner("auszug-a").join("rules.toml")).unwrap();
        let p = o.laden(&[a, b], &laeufe).unwrap();
        assert!(!p.ordner("auszug-a").join("rules.toml").exists());
        assert_eq!(p.alle().len(), 2);
    }

    #[test]
    fn verwalten() {
        let o = Ort::neu("verwalten");
        let a = o.zip("A.zip");
        let p = o
            .laden(std::slice::from_ref(&a), &Default::default())
            .unwrap();
        // Neues Zip: neues Projekt
        let b = o.zip("B.zip");
        p.abgleich(&[a.clone(), b.clone()], 2).unwrap();
        assert_eq!(p.alle().len(), 2);
        p.umbenennen("a", "Kunde Zürich").unwrap();
        assert!(p.umbenennen("b", "kunde zürich").is_err());
        assert!(p.anlegen(None, &a, 2).is_err());
        // B ist leer: als Quelle für A verwendbar, das Projekt B fällt weg
        assert!(p.quelle_setzen("a", &b, |_| true).is_err());
        p.quelle_setzen("a", &b, |_| false).unwrap();
        p.abgleich(&[a.clone(), b.clone()], 3).unwrap();
        let alle = p.alle();
        assert_eq!(alle.len(), 1);
        assert_eq!(alle[0].pfad().unwrap(), b);
        assert_eq!(p.zu_quelle(&a).unwrap().id, "a");
        // Ordner als Quelle; eine ungültige Datei nicht
        let x = p
            .anlegen(None, &o.0.join("regeln").display().to_string(), 4)
            .unwrap();
        assert!(matches!(x.quellen[0], Quelle::Ordner { .. }));
        assert!(
            p.anlegen(None, &o.0.join("projekte.json").display().to_string(), 4)
                .is_err()
        );
        // Kaputte Datei: Fehler statt leerer Liste
        std::fs::write(o.0.join("projekte.json"), "{").unwrap();
        assert!(o.laden(&[a], &Default::default()).is_err());
    }
}
