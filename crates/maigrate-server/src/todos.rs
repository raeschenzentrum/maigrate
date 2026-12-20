//! Todos: je Todo eine Markdown-Datei mit Kopf, in einem Ordner je Bereich ([`crate::ablage`]).
//!
//! ```text
//! ---
//! titel: "Mehrere Zips je Projekt"
//! status: offen
//! kategorie: Frontends
//! ---
//! Beschreibung …
//! ```
//!
//! Die Nummer steht am Anfang des Dateinamens (`f28-mehrere-zips.md`). Felder im Kopf, die
//! mAIgrate nicht kennt, bleiben beim Speichern stehen.

use std::path::Path;

use anyhow::{Context, Result, bail};
use maigrate_core::wissen::{dateien, feld, kopf};
use serde_json::{Value, json};

use crate::ablage::{self, Art};

const STATUS: &[&str] = &["offen", "in Arbeit", "wartet", "erledigt", "verworfen"];
const PRIO: &[&str] = &["hoch", "mittel", "niedrig"];
/// Felder im Kopf in fester Reihenfolge.
const FELDER: &[&str] = &[
    "titel",
    "status",
    "wartet_auf",
    "kategorie",
    "prio",
    "stufe",
    "erstellt",
    "erledigt",
];

/// Nummer aus dem Dateinamen: Buchstaben und Ziffern bis zum ersten `-`.
fn nummer(datei: &str) -> Option<(String, u32)> {
    let n = datei.strip_suffix(".md")?.split('-').next()?;
    let b: String = n.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let z = n[b.len()..].parse().ok()?;
    (!b.is_empty()).then(|| (b.to_uppercase(), z))
}

fn eintrag(datei: &str, text: &str) -> Value {
    let (k, body) = kopf(text);
    let f = |n: &str| feld(k, n).unwrap_or_default();
    let nr = nummer(datei).map(|(b, z)| format!("{b}{z}"));
    json!({
        "datei": datei, "nr": nr, "titel": maigrate_core::wissen::titel(text, datei),
        "status": feld(k, "status").unwrap_or_else(|| "offen".into()),
        "wartet_auf": f("wartet_auf"), "kategorie": f("kategorie"), "prio": f("prio"),
        "stufe": f("stufe"), "erstellt": f("erstellt"), "erledigt": f("erledigt"),
        "text": body.trim(), "version": ablage::version(text),
    })
}

/// Todos eines Ordners. `README.md` und Dateien mit `_` am Anfang zählen nicht.
pub fn liste(ordner: &Path) -> Vec<Value> {
    dateien(ordner)
        .into_iter()
        .filter(|d| !d.contains('/') && !d.starts_with('_') && !d.eq_ignore_ascii_case("readme.md"))
        .filter_map(|d| {
            let b = std::fs::read(ordner.join(&d)).ok()?;
            Some(eintrag(&d, &String::from_utf8_lossy(&b)))
        })
        .collect()
}

pub fn ansicht(sh: &crate::Shared) -> Value {
    let l: Vec<Value> = ablage::bereiche(sh)
        .into_iter()
        .map(|(id, name, archiviert)| {
            let o = ablage::ordner(sh, &id, Art::Todos);
            json!({"id": id, "name": name, "archiviert": archiviert, "eintraege": liste(&o)})
        })
        .collect();
    json!({"bereiche": l, "status": STATUS, "prio": PRIO})
}

fn zitat(v: &str) -> String {
    let v = v.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Kopf neu zusammensetzen: gesetzte Felder ersetzen oder anhängen, Unbekanntes behalten.
fn kopf_mit(alt: &str, werte: &[(&str, String)]) -> String {
    let mut out = String::new();
    let mut weg = false;
    for z in alt.lines() {
        let einzug = z.starts_with([' ', '\t', '-']);
        if !einzug {
            weg = z
                .split_once(':')
                .is_some_and(|(k, _)| werte.iter().any(|(n, _)| *n == k));
        }
        if !weg {
            out.push_str(z);
            out.push('\n');
        }
    }
    let neu: String = werte
        .iter()
        .filter(|(_, v)| !v.trim().is_empty())
        .map(|(k, v)| format!("{k}: {}\n", zitat(v)))
        .collect();
    neu + &out
}

/// Nächste Nummer: gleicher Buchstabe wie die andern Todos der Kategorie, sonst `T`.
fn naechste(alle: &[Value], kategorie: &str) -> (String, u32) {
    let nr: Vec<((String, u32), &str)> = alle
        .iter()
        .filter_map(|e| {
            Some((
                nummer(e["datei"].as_str()?)?,
                e["kategorie"].as_str().unwrap_or_default(),
            ))
        })
        .collect();
    let b = nr
        .iter()
        .filter(|(_, k)| *k == kategorie)
        .max_by_key(|((b, _), _)| {
            nr.iter()
                .filter(|((c, _), k)| c == b && *k == kategorie)
                .count()
        })
        .map_or_else(|| "T".to_owned(), |((b, _), _)| b.clone());
    let z = nr
        .iter()
        .filter(|((c, _), _)| *c == b)
        .map(|((_, z), _)| *z)
        .max()
        .unwrap_or(0);
    (b, z + 1)
}

/// Todo anlegen (`datei` leer) oder ändern. Felder, die in `v` fehlen, bleiben.
pub fn speichere(ordner: &Path, v: &Value, heute: &str) -> Result<String> {
    let alle = liste(ordner);
    let datei = v["datei"].as_str().unwrap_or_default();
    let neu = datei.is_empty();
    let (alt, version) = if neu {
        (String::new(), String::new())
    } else {
        let p = ablage::md_pfad(ordner, datei)?;
        let t = std::fs::read(&p).with_context(|| format!("{datei} lesen"))?;
        (
            String::from_utf8_lossy(&t).into_owned(),
            v["version"].as_str().unwrap_or("-").to_owned(),
        )
    };
    let (k, body) = kopf(&alt);
    let bisher = eintrag(datei, &alt);
    let mut werte: Vec<(&str, String)> = FELDER
        .iter()
        .map(|f| {
            let w = v[*f].as_str().map(str::trim).map(str::to_owned);
            // Der Titel kann bisher aus einer Überschrift stammen; dann nicht verdoppeln
            (*f, w.or_else(|| feld(k, f)).unwrap_or_default())
        })
        .collect();
    let wert = |w: &[(&str, String)], n: &str| {
        w.iter()
            .find(|(k, _)| *k == n)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    let titel = if wert(&werte, "titel").is_empty() && !neu && v["titel"].is_null() {
        bisher["titel"].as_str().unwrap_or_default().to_owned()
    } else {
        wert(&werte, "titel")
    };
    if titel.is_empty() {
        bail!("Titel fehlt");
    }
    let status = Some(wert(&werte, "status"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "offen".into());
    if !STATUS.contains(&status.as_str()) {
        bail!("Status {status} unbekannt");
    }
    if status == "wartet" && wert(&werte, "wartet_auf").is_empty() {
        bail!("Bei «wartet» bitte angeben, worauf");
    }
    let prio = wert(&werte, "prio");
    if !prio.is_empty() && !PRIO.contains(&prio.as_str()) {
        bail!("Priorität {prio} unbekannt");
    }
    for (n, w) in &mut werte {
        match *n {
            "status" => *w = status.clone(),
            "wartet_auf" if status != "wartet" => w.clear(),
            "erstellt" if neu => *w = heute.to_owned(),
            "erledigt" if status != "erledigt" => w.clear(),
            "erledigt" if w.is_empty() => *w = heute.to_owned(),
            _ => {}
        }
    }
    let text = v["text"].as_str().unwrap_or(body).trim();
    let datei = if neu {
        let (b, z) = naechste(&alle, &wert(&werte, "kategorie"));
        format!("{}{z}-{}.md", b.to_lowercase(), ablage::kurzname(&titel))
    } else {
        datei.to_owned()
    };
    let inhalt = format!("---\n{}---\n\n{text}\n", kopf_mit(k, &werte));
    ablage::schreibe(&ablage::md_pfad(ordner, &datei)?, &inhalt, &version)?;
    Ok(datei)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anlegen_aendern_behalten() {
        let d = crate::ablage::tests::temp("todos");
        std::fs::write(
            d.join("f28-zips.md"),
            "---\ntitel: Zips\nstatus: offen\nkategorie: Frontends\nabhaengig_von:\n  - f27\nfremd: bleibt\n---\nText\n",
        )
        .unwrap();
        std::fs::write(d.join("README.md"), "kein Todo").unwrap();
        let n = speichere(
            &d,
            &json!({"titel": "Neue \"Ansicht\"", "kategorie": "Frontends", "text": "Was"}),
            "2026-12-20",
        )
        .unwrap();
        assert_eq!(n, "f29-neue-ansicht.md");
        let t = speichere(&d, &json!({"titel": "Ohne"}), "2026-12-20").unwrap();
        assert_eq!(t, "t1-ohne.md");
        let l = liste(&d);
        assert_eq!(l.len(), 3);
        assert_eq!(l[1]["titel"], "Neue \"Ansicht\"");
        assert_eq!(l[1]["nr"], "F29");

        let alt = &l[0];
        assert!(
            speichere(
                &d,
                &json!({"datei": "f28-zips.md", "status": "erledigt"}),
                "x"
            )
            .is_err()
        );
        let mut v = json!({"datei": "f28-zips.md", "status": "wartet", "version": alt["version"]});
        assert!(speichere(&d, &v, "x").is_err());
        v["wartet_auf"] = json!("Sven");
        speichere(&d, &v, "2026-12-21").unwrap();
        let s = std::fs::read_to_string(d.join("f28-zips.md")).unwrap();
        assert!(
            s.contains("abhaengig_von:\n  - f27\nfremd: bleibt\n"),
            "{s}"
        );
        assert!(
            s.contains("status: \"wartet\"") && s.ends_with("---\n\nText\n"),
            "{s}"
        );
        let v =
            json!({"datei": "f28-zips.md", "status": "erledigt", "version": ablage::version(&s)});
        speichere(&d, &v, "2026-12-22").unwrap();
        let e = liste(&d).remove(0);
        assert_eq!(e["erledigt"], "2026-12-22");
        assert_eq!(e["wartet_auf"], "");
        assert_eq!(e["titel"], "Zips");
        std::fs::remove_dir_all(d).unwrap();
    }
}
