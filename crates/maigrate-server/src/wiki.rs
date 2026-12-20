//! Wissen in der Oberfläche: Markdown-Ordner der Anwendung und der Projekte, dazu nur zum
//! Lesen weitere Ordner (`[server] wissen_lesen`), die geltenden Regeln und die
//! Beschreibungen der Objekte.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use maigrate_core::rules::book;
use maigrate_core::wissen::{Ki, Wissen, dateien, titel};
use serde_json::{Value, json};

use crate::ablage::{self, Art};
use crate::{Shared, beschreibungen};

/// Nur lesbare Ordner: Kennung `lesen:<n>`, Name ist der Ordnername.
fn lesen(sh: &Shared) -> Vec<(String, String, PathBuf)> {
    sh.cfg
        .server
        .wissen_lesen
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let p = PathBuf::from(p);
            let n = p
                .file_name()
                .map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into());
            (format!("lesen:{i}"), n, p)
        })
        .collect()
}

/// Regeln als Dokumente: eingebaute Dateien und die Entscheide des Projekts.
fn regeln(sh: &Shared, projekt: &str) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = Vec::new();
    if !projekt.is_empty()
        && let Ok(t) = std::fs::read_to_string(sh.ordner(projekt).join("rules.toml"))
    {
        v.push(("Entscheide des Projekts (rules.toml)".into(), t));
    }
    v.extend(
        book::BUILTIN
            .iter()
            .map(|(n, t)| (format!("Eingebaut: {n}"), (*t).to_owned())),
    );
    v
}

fn beschreibung(sh: &Shared, projekt: &str) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = beschreibungen::load(&sh.ordner(projekt))
        .unwrap_or_default()
        .into_iter()
        .filter(|e| !e.text.trim().is_empty())
        .map(|e| (e.id, e.text))
        .collect();
    v.sort();
    v.dedup_by(|a, b| a.0 == b.0);
    v
}

/// Bereiche mit ihren Dateien. Regeln und Beschreibungen gehören zum gewählten Projekt.
pub fn ansicht(sh: &Shared, projekt: &str) -> Value {
    let ordner = |id: &str, name: &str, p: &Path, art: &str, archiviert: bool| {
        let l: Vec<Value> = dateien(p)
            .into_iter()
            .map(|d| {
                let t = std::fs::read(p.join(&d)).unwrap_or_default();
                let t = String::from_utf8_lossy(&t);
                json!({"pfad": d, "titel": titel(&t, &d), "ki": Ki::aus(&t).name()})
            })
            .collect();
        json!({"id": id, "name": name, "art": art, "archiviert": archiviert,
               "ordner": p.display().to_string(), "vorhanden": p.is_dir(), "dateien": l})
    };
    let fest = |id: &str, l: Vec<(String, String)>| {
        let d: Vec<Value> = l
            .iter()
            .map(|(n, _)| json!({"pfad": n, "titel": n, "ki": "ja"}))
            .collect();
        json!({"id": id, "name": id, "art": id, "archiviert": false, "vorhanden": true, "dateien": d})
    };
    let mut b: Vec<Value> = ablage::bereiche(sh)
        .iter()
        .map(|(id, n, a)| {
            let art = if id.is_empty() {
                "anwendung"
            } else {
                "projekt"
            };
            ordner(id, n, &ablage::ordner(sh, id, Art::Wissen), art, *a)
        })
        .collect();
    b.extend(
        lesen(sh)
            .iter()
            .map(|(id, n, p)| ordner(id, n, p, "lesen", false)),
    );
    b.push(fest("regeln", regeln(sh, projekt)));
    if !projekt.is_empty() {
        b.push(fest("beschreibungen", beschreibung(sh, projekt)));
    }
    json!({"bereiche": b})
}

fn ordner_zu(sh: &Shared, bereich: &str) -> Result<(PathBuf, bool)> {
    if let Some((_, _, p)) = lesen(sh).into_iter().find(|x| x.0 == bereich) {
        return Ok((p, false));
    }
    if !ablage::bereiche(sh).iter().any(|b| b.0 == bereich) {
        bail!("Bereich {bereich} gibt es nicht");
    }
    Ok((ablage::ordner(sh, bereich, Art::Wissen), true))
}

pub fn seite(sh: &Shared, projekt: &str, bereich: &str, pfad: &str) -> Result<Value> {
    let fest = match bereich {
        "regeln" => Some(regeln(sh, projekt)),
        "beschreibungen" => Some(beschreibung(sh, projekt)),
        _ => None,
    };
    if let Some(l) = fest {
        let (n, t) = l
            .into_iter()
            .find(|x| x.0 == pfad)
            .context("Das gibt es nicht mehr. Bitte neu laden.")?;
        let code = bereich == "regeln";
        return Ok(json!({"titel": n, "text": t, "code": code, "schreibbar": false}));
    }
    let (o, schreibbar) = ordner_zu(sh, bereich)?;
    let b = std::fs::read(ablage::md_pfad(&o, pfad)?).with_context(|| format!("{pfad} lesen"))?;
    let t = String::from_utf8_lossy(&b).into_owned();
    Ok(
        json!({"titel": titel(&t, pfad), "version": ablage::version(&t),
              "datei": o.join(pfad).display().to_string(),
              "text": t, "code": false, "schreibbar": schreibbar}),
    )
}

/// Seite speichern; ohne `version` entsteht eine neue. `titel` statt `pfad` gibt den Namen vor.
pub fn speichere(sh: &Shared, v: &Value) -> Result<String> {
    let s = |n: &str| v[n].as_str().unwrap_or_default().trim().to_owned();
    let (o, schreibbar) = ordner_zu(sh, &s("bereich"))?;
    if !schreibbar {
        bail!("Dieser Ordner ist nur zum Lesen");
    }
    let mut pfad = s("pfad");
    if pfad.is_empty() {
        let k = ablage::kurzname(&s("titel"));
        if k.is_empty() {
            bail!("Titel fehlt");
        }
        pfad = format!("{k}.md");
    }
    let text = v["text"].as_str().unwrap_or_default().trim_end().to_owned() + "\n";
    ablage::schreibe(&ablage::md_pfad(&o, &pfad)?, &text, &s("version"))?;
    Ok(pfad)
}

/// Ordner, die das LLM bei einem Projekt benutzt: Anwendung, nur lesbare und das Projekt.
pub fn ordner_fuer(sh: &Shared, projekt: &str) -> Vec<(String, PathBuf)> {
    let mut v = vec![("mAIgrate".to_owned(), ablage::ordner(sh, "", Art::Wissen))];
    v.extend(lesen(sh).into_iter().map(|(_, n, p)| (n, p)));
    if let Some(p) = sh.projekte.finde(projekt) {
        v.push((p.name, ablage::ordner(sh, projekt, Art::Wissen)));
    }
    v
}

/// Alles für Suche und Chat: die Ordner und die Beschreibungen des Projekts.
pub fn wissen(sh: &Shared, projekt: &str) -> Wissen {
    let mut w = Wissen::laden(&ordner_fuer(sh, projekt));
    if !projekt.is_empty() {
        for (id, t) in beschreibung(sh, projekt) {
            w.dazu("Beschreibungen", &id, &t);
        }
    }
    w
}

/// Kennung und Pfad für einen Treffer, damit die Oberfläche ihn öffnen kann.
pub fn verweis(sh: &Shared, projekt: &str, a: &maigrate_core::wissen::Abschnitt) -> Value {
    let id = if a.bereich == "Beschreibungen" {
        "beschreibungen".to_owned()
    } else if a.bereich == "mAIgrate" {
        String::new()
    } else if let Some(l) = lesen(sh).into_iter().find(|l| l.1 == a.bereich) {
        l.0
    } else {
        projekt.to_owned()
    };
    json!({"bereich": id, "pfad": a.pfad, "titel": a.titel, "ort": a.ort})
}

pub fn suche(sh: &Shared, projekt: &str, frage: &str) -> Value {
    let w = wissen(sh, projekt);
    let l: Vec<Value> = w
        .suche(frage, 30, Ki::Nein)
        .into_iter()
        .map(|a| {
            let mut v = verweis(sh, projekt, a);
            v["name"] = json!(a.bereich);
            v["text"] = json!(a.text.chars().take(260).collect::<String>());
            v
        })
        .collect();
    json!({"treffer": l})
}
