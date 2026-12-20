//! Beschreibungen der Objekte: Ablage und Aufträge ans LLM.
//!
//! Alle Beschreibungen liegen neben den lokalen Regeln in `beschreibungen.json`. Die Datei
//! enthält Wissen über den Bestand des Kunden und gehört darum nicht ins Repo.
//!
//! Ein Eintrag gehört zu einem Objekt (`DB.SCHEMA.NAME`) und merkt sich die Prüfsummen von
//! Code und Verweisen. Dasselbe Objekt in einem neuen Zip findet ihn so wieder.
//!
//! Das LLM schreibt nie über einen vorhandenen Text: sein Ergebnis ist dann ein Vorschlag,
//! den der Benutzer übernimmt oder verwirft.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, bail};
use maigrate_core::aufgabe::{Antworter, loese};
use maigrate_core::beschreibung::{
    Abweichung, Akte, Erstellen, Pruefen, Summen, befund, eigene_abschnitte,
};
use maigrate_core::llm::LlmClient;
use maigrate_core::rules::book;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

static LOCK: Mutex<()> = Mutex::new(());

/// Aufrufe ans LLM je Aufgabe: ein Versuch und eine Korrektur.
const VERSUCHE: usize = 2;
const MAX_TEXT: usize = 60_000;

/// Neue Fassung des LLM, noch nicht übernommen.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Vorschlag {
    pub text: String,
    /// Was an der bisherigen Fassung nicht stimmt; leer bei «Neu schreiben».
    pub abweichungen: Vec<Abweichung>,
    pub summen: Summen,
    pub modell: String,
    pub zeit: String,
    pub gekuerzt: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Eintrag {
    /// `DB.SCHEMA.NAME` gross, bei Skripten und SSIS der Pfad.
    pub id: String,
    /// Dateiname der Quelle, zu der die Prüfsummen gehören.
    pub quelle: String,
    pub text: String,
    pub summen: Summen,
    /// Modell, von dem der Text stammt; leer, wenn er ganz von Hand ist.
    pub modell: String,
    pub von_hand: bool,
    /// `entwurf` oder `geprüft`; «veraltet» ergibt sich aus den Prüfsummen.
    pub stand: String,
    /// Das LLM hat nicht den ganzen Code gesehen.
    pub gekuerzt: bool,
    pub erstellt: String,
    pub geaendert: String,
    /// Wann und durch wen geprüft.
    pub geprueft: String,
    /// Letzte Prüfung mit KI ohne Abweichung.
    pub ki_geprueft: String,
    pub vorschlag: Option<Vorschlag>,
    /// Zählt bei jeder Änderung hoch, gegen gleichzeitiges Bearbeiten.
    pub version: u64,
}

fn file(dir: &Path) -> PathBuf {
    dir.join("beschreibungen.json")
}

/// Alle Einträge. Eine kaputte Datei ist ein Fehler, sonst überschriebe der nächste sie.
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
    // Zuerst daneben schreiben: bei einem Abbruch bleibt die alte Datei ganz
    let neu = dir.join("beschreibungen.json.neu");
    std::fs::write(&neu, serde_json::to_string_pretty(v)?)?;
    std::fs::rename(neu, file(dir))?;
    Ok(())
}

/// Eintrag zu einem Objekt: zuerst gleicher Code, dann gleiche Quelle, sonst der neuste.
/// Dasselbe Objekt kann in zwei Quellen verschieden sein; dann gibt es zwei Einträge.
fn finde(v: &[Eintrag], id: &str, quelle: &str, s: &Summen) -> Option<usize> {
    let alle = || v.iter().enumerate().filter(|(_, e)| e.id == id);
    alle()
        .find(|(_, e)| e.summen.code == s.code && e.quelle == quelle)
        .or_else(|| alle().find(|(_, e)| e.summen.code == s.code))
        .or_else(|| alle().find(|(_, e)| e.quelle == quelle))
        .or_else(|| alle().max_by(|a, b| a.1.geaendert.cmp(&b.1.geaendert)))
        .map(|(i, _)| i)
}

/// Objekt, zu dem eine Beschreibung gehört, mit dem heutigen Stand.
pub struct Objekt<'a> {
    pub akte: &'a Akte,
    pub quelle: &'a str,
}

/// Eintrag ändern. Ein Eintrag, der zu anderem Code aus einer anderen Quelle gehört, bleibt
/// stehen, und die Änderung kommt in eine Kopie für diese Quelle: zu jedem Code bleibt der
/// passende Text.
fn aendern(
    dir: &Path,
    o: &Objekt,
    version: Option<u64>,
    f: impl FnOnce(&mut Eintrag) -> Result<()>,
) -> Result<Eintrag> {
    let _g = LOCK.lock().unwrap();
    let mut v = load(dir)?;
    let s = o.akte.summen();
    let i = finde(&v, &o.akte.id, o.quelle, &s);
    let mut e = i.map(|i| v[i].clone()).unwrap_or_default();
    if version.is_some_and(|x| x != e.version) {
        bail!("Die Beschreibung wurde inzwischen geändert. Bitte neu laden.");
    }
    let eigener = e.summen.code == s.code || e.quelle == o.quelle;
    e.id = o.akte.id.clone();
    f(&mut e)?;
    e.version += 1;
    match i {
        Some(i) if eigener => v[i] = e.clone(),
        _ => {
            e.quelle = o.quelle.to_owned();
            v.push(e.clone());
        }
    }
    store(dir, &v)?;
    Ok(e)
}

/// Ergebnis von «erstellen»: ohne bisherigen Text direkt als Entwurf, sonst als Vorschlag.
fn ablegen(dir: &Path, o: &Objekt, p: Vorschlag) -> Result<Eintrag> {
    aendern(dir, o, None, |e| {
        if e.text.trim().is_empty() {
            uebernimm(e, p, o);
            e.erstellt = e.geaendert.clone();
        } else {
            e.vorschlag = Some(p);
        }
        Ok(())
    })
}

fn uebernimm(e: &mut Eintrag, p: Vorschlag, o: &Objekt) {
    e.text = p.text;
    e.summen = p.summen;
    e.modell = p.modell;
    e.gekuerzt = p.gekuerzt;
    e.geaendert = p.zeit;
    e.quelle = o.quelle.to_owned();
    e.stand = "entwurf".into();
    e.von_hand = false;
    e.geprueft.clear();
    e.ki_geprueft.clear();
    e.vorschlag = None;
}

pub fn uebernehmen(dir: &Path, o: &Objekt, version: u64, wann: &str) -> Result<Eintrag> {
    aendern(dir, o, Some(version), |e| {
        let mut p = e.vorschlag.take().context("Kein Vorschlag vorhanden")?;
        p.zeit = wann.to_owned();
        uebernimm(e, p, o);
        Ok(())
    })
}

pub fn verwerfen(dir: &Path, o: &Objekt, version: u64) -> Result<Eintrag> {
    aendern(dir, o, Some(version), |e| {
        e.vorschlag = None;
        Ok(())
    })
}

/// Text von Hand. Der Benutzer hat den heutigen Code vor sich, darum gelten seine Prüfsummen.
pub fn speichern(dir: &Path, o: &Objekt, version: u64, text: &str, wann: &str) -> Result<Eintrag> {
    let text = text.trim();
    if text.is_empty() {
        bail!("Text fehlt");
    }
    if text.len() > MAX_TEXT {
        bail!("Text ist zu lang");
    }
    aendern(dir, o, Some(version), |e| {
        if e.text.is_empty() {
            e.erstellt = wann.to_owned();
        }
        e.text = format!("{text}\n");
        e.von_hand = true;
        e.stand = "entwurf".into();
        e.summen = o.akte.summen();
        e.quelle = o.quelle.to_owned();
        e.geaendert = wann.to_owned();
        e.geprueft.clear();
        e.ki_geprueft.clear();
        Ok(())
    })
}

/// Vom Benutzer gegen den heutigen Code geprüft.
pub fn als_geprueft(dir: &Path, o: &Objekt, version: u64, wann: &str) -> Result<Eintrag> {
    aendern(dir, o, Some(version), |e| {
        if e.text.is_empty() {
            bail!("Keine Beschreibung vorhanden");
        }
        e.stand = "geprüft".into();
        e.geprueft = wann.to_owned();
        e.summen = o.akte.summen();
        e.quelle = o.quelle.to_owned();
        Ok(())
    })
}

/// Das LLM hat keine Abweichung gefunden. Hat sich der Code geändert, gilt die Prüfung durch
/// den Benutzer nicht mehr: der Text ist wieder ein Entwurf.
fn stimmt_noch(dir: &Path, o: &Objekt, text: &str, wann: &str) -> Result<Eintrag> {
    aendern(dir, o, None, |e| {
        if e.text != text {
            bail!("Der Text wurde während der Prüfung geändert. Bitte nochmals prüfen.");
        }
        let s = o.akte.summen();
        if e.summen != s {
            e.stand = "entwurf".into();
            e.geprueft.clear();
        }
        e.summen = s;
        e.quelle = o.quelle.to_owned();
        e.ki_geprueft = wann.to_owned();
        e.vorschlag = None;
        Ok(())
    })
}

/// Laufende Aufträge und die letzte Meldung je Objekt. Nach einem Neustart sind sie weg, die
/// Ergebnisse stehen in der Datei.
#[derive(Default)]
pub struct Auftraege {
    stand: Mutex<HashMap<(String, String), Value>>,
    /// Ein Auftrag nach dem anderen, sonst verdrängen sie sich auf der GPU.
    reihe: Mutex<()>,
}

impl Auftraege {
    fn setze(&self, k: &(String, String), v: Value) {
        self.stand.lock().unwrap().insert(k.clone(), v);
    }

    /// Reserviert das Objekt; `false`, wenn schon ein Auftrag läuft.
    fn beginne(&self, k: &(String, String), tat: &str, seit: u64) -> bool {
        let mut m = self.stand.lock().unwrap();
        if m.get(k).is_some_and(|v| v["laeuft"] == true) {
            return false;
        }
        m.insert(
            k.clone(),
            json!({"laeuft": true, "tat": tat, "schritt": "wartet", "seit": seit}),
        );
        true
    }
}

/// Alles für die Anzeige.
pub fn ansicht(dir: &Path, o: &Objekt, auf: &Auftraege, llm: bool) -> Result<Value> {
    let v = load(dir)?;
    let s = o.akte.summen();
    let e = finde(&v, &o.akte.id, o.quelle, &s).map(|i| &v[i]);
    let k = (o.quelle.to_owned(), o.akte.id.clone());
    let auftrag = auf.stand.lock().unwrap().get(&k).cloned();
    let Some(e) = e else {
        return Ok(json!({"eintrag": null, "auftrag": auftrag, "llm": llm}));
    };
    let (code, verweise) = (e.summen.code != s.code, e.summen.verweise != s.verweise);
    Ok(json!({
        "eintrag": e,
        "stand": if code || verweise { "veraltet" } else { e.stand.as_str() },
        "geaendert": {"code": code, "verweise": verweise},
        "andere_quelle": (e.quelle != o.quelle).then_some(&e.quelle),
        "befund": befund(o.akte, &e.text),
        "vorschlag_befund": e.vorschlag.as_ref().map(|p| befund(o.akte, &p.text)),
        "auftrag": auftrag,
        "llm": llm,
    }))
}

/// Auftrag ausführen; Rückgabe ist die Meldung für den Benutzer.
fn arbeite(
    dir: &Path,
    o: &Objekt,
    llm: &mut dyn Antworter,
    (modell, num_ctx, wissen): (&str, u32, &str),
    tat: &str,
    wann: &str,
    schritt: &dyn Fn(&str),
) -> Result<&'static str> {
    let s = o.akte.summen();
    let bisher = {
        let v = load(dir)?;
        finde(&v, &o.akte.id, o.quelle, &s)
            .map(|i| v[i].clone())
            .filter(|e| !e.text.trim().is_empty())
    };
    let eigen = bisher
        .as_ref()
        .map(|e| eigene_abschnitte(&e.text))
        .unwrap_or_default();
    let vorschlag = |text: String, gekuerzt: bool, abweichungen: Vec<Abweichung>| Vorschlag {
        text: text + &eigen,
        abweichungen,
        summen: s.clone(),
        modell: modell.to_owned(),
        zeit: wann.to_owned(),
        gekuerzt,
    };
    if tat == "erstellen" {
        schritt("schreibt");
        let a = Erstellen {
            akte: o.akte,
            num_ctx,
            wissen,
            alt: None,
        };
        let (mut f, _) = loese(llm, &a, VERSUCHE)?;
        // Gleich gegenlesen lassen: findet das LLM Fehler im eigenen Text, schreibt es einmal neu.
        // Scheitert das Gegenlesen, gilt die erste Fassung.
        schritt("prüft");
        let p = Pruefen {
            akte: o.akte,
            num_ctx,
            text: &f.text,
        };
        if let Ok((abw, _)) = loese(llm, &p, VERSUCHE)
            && !abw.is_empty()
        {
            schritt("verbessert");
            let a = Erstellen {
                akte: o.akte,
                num_ctx,
                wissen,
                alt: Some((&f.text, &abw)),
            };
            if let Ok((g, _)) = loese(llm, &a, VERSUCHE) {
                f = g;
            }
        }
        let neu = bisher.is_none();
        ablegen(dir, o, vorschlag(f.text, f.gekuerzt, vec![]))?;
        return Ok(if neu { "erstellt" } else { "vorschlag" });
    }
    let e = bisher.context("Keine Beschreibung vorhanden")?;
    schritt("prüft");
    let (mut abw, _) = loese(
        llm,
        &Pruefen {
            akte: o.akte,
            num_ctx,
            text: &e.text,
        },
        VERSUCHE,
    )?;
    // Was Code sicher feststellt, zählt auch dann, wenn das LLM es übersieht
    let b = befund(o.akte, &e.text);
    if !b.fehlend.is_empty() {
        abw.push(Abweichung {
            beschreibung: format!("Nicht genannt: {}.", b.fehlend.join(", ")),
            code: "Der Code liest, schreibt oder ruft diese Objekte auf.".into(),
        });
    }
    if abw.is_empty() {
        stimmt_noch(dir, o, &e.text, wann)?;
        return Ok("stimmt");
    }
    schritt("schreibt");
    let (f, _) = loese(
        llm,
        &Erstellen {
            akte: o.akte,
            num_ctx,
            wissen,
            alt: Some((&e.text, &abw)),
        },
        VERSUCHE,
    )?;
    ablegen(dir, o, vorschlag(f.text, f.gekuerzt, abw))?;
    Ok("vorschlag")
}

/// Auftrag im Hintergrund starten: `erstellen` oder `pruefen`.
pub fn starte(
    sh: &Arc<crate::Shared>,
    akte: Akte,
    quelle: String,
    dir: PathBuf,
    tat: &str,
    wann: String,
    projekt: &str,
) -> Result<()> {
    if !matches!(tat, "erstellen" | "pruefen") {
        bail!("Auftrag unbekannt");
    }
    // Die Konfiguration hier prüfen, damit der Fehler gleich beim Klick kommt
    let mut cfg = sh.cfg.llm.clone();
    cfg.fresh = true;
    let mut llm = LlmClient::new(&cfg)?;
    let k = (quelle.clone(), akte.id.clone());
    if !sh.auftraege.beginne(&k, tat, crate::now()) {
        bail!("Für dieses Objekt läuft schon ein Auftrag");
    }
    let (sh, tat) = (sh.clone(), tat.to_owned());
    let regeln = book::active();
    // Nur die Ordner, nicht andere Beschreibungen: sonst schreibt das LLM von sich selbst ab
    let w = maigrate_core::wissen::Wissen::laden(&crate::wiki::ordner_fuer(&sh, projekt));
    let (wissen, _) = w.fuer_llm(&akte.stichworte(), 3, 3000, maigrate_core::wissen::Ki::Chat);
    std::thread::spawn(move || {
        book::fuer_thread(Some(regeln));
        let o = Objekt {
            akte: &akte,
            quelle: &quelle,
        };
        let _reihe = sh.auftraege.reihe.lock().unwrap_or_else(|e| e.into_inner());
        let seit = crate::now();
        let schritt = |s: &str| {
            sh.auftraege.setze(
                &k,
                json!({"laeuft": true, "tat": tat, "schritt": s, "seit": seit}),
            )
        };
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            arbeite(
                &dir,
                &o,
                &mut llm,
                (&cfg.model, cfg.num_ctx, &wissen),
                &tat,
                &wann,
                &schritt,
            )
        }))
        .unwrap_or_else(|_| bail!("Interner Fehler"));
        let dauer = crate::now() - seit;
        sh.auftraege.setze(
            &k,
            match r {
                Ok(m) => json!({"laeuft": false, "tat": tat, "ergebnis": m, "dauer": dauer}),
                Err(e) => json!({"laeuft": false, "tat": tat, "fehler": format!("{e:#}")}),
            },
        );
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use maigrate_core::herkunft::herkunft;
    use maigrate_core::source::{Source, SourceFile};

    struct Fest(Vec<&'static str>);
    impl Antworter for Fest {
        fn frage(&mut self, _: &str, _: &str) -> Result<String> {
            Ok(self.0.remove(0).to_owned())
        }
    }

    fn akte(filter: &str) -> Akte {
        struct S(String);
        impl Source for S {
            fn lies(&self, _: fn(&str) -> bool) -> Result<Vec<SourceFile>> {
                Ok(vec![SourceFile {
                    path: "a.sql".into(),
                    text: self.0.clone(),
                    encoding: "UTF-8",
                }])
            }
            fn describe(&self) -> String {
                "Test".into()
            }
        }
        let s = S(format!(
            "USE DW;\nGO\nCREATE TABLE dbo.A (ID int);\nGO\nCREATE TABLE dbo.B (ID int);\nGO\n\
             CREATE PROCEDURE dbo.P AS INSERT INTO dbo.B (ID) SELECT ID FROM dbo.A {filter};\nGO\n"
        ));
        let tr = maigrate_core::translate(&s, &maigrate_core::Config::default()).unwrap();
        let h = herkunft(&tr, &s.files().unwrap(), &[]);
        Akte::neu(&h, "DW.DBO.P").unwrap()
    }

    const NEU: &str = r#"{"zweck":"Kopiert Zeilen.","ablauf":[],"verweise":{"E1":{"text":"Quelle"},"A1":{"text":"Ziel"}}}"#;
    const GUT: &str = r#"{"abweichungen":[]}"#;
    const SCHLECHT: &str =
        r#"{"abweichungen":[{"beschreibung":"Filter fehlt","code":"WHERE ID > 5"}]}"#;

    #[test]
    fn ablauf_erstellen_pruefen_uebernehmen() {
        let dir = std::env::temp_dir().join(format!("maigrate-beschr-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let alt = akte("");
        let o = Objekt {
            akte: &alt,
            quelle: "v1.zip",
        };
        let auf = Auftraege::default();
        let tu = |o: &Objekt, tat: &str, antworten: Vec<&'static str>| {
            arbeite(
                &dir,
                o,
                &mut Fest(antworten),
                ("m", 32768, ""),
                tat,
                "heute",
                &|_| {},
            )
            .unwrap()
        };
        let zeige = |o: &Objekt| ansicht(&dir, o, &auf, true).unwrap();
        assert!(zeige(&o)["eintrag"].is_null());
        assert_eq!(tu(&o, "erstellen", vec![NEU, SCHLECHT, NEU]), "erstellt");
        assert_eq!(zeige(&o)["stand"], "entwurf");
        // Von Hand ergänzt und geprüft
        let t = format!(
            "{}\n**Notiz**\nVon Hand.",
            zeige(&o)["eintrag"]["text"].as_str().unwrap()
        );
        assert!(speichern(&dir, &o, 99, &t, "x").is_err());
        let e = speichern(&dir, &o, 1, &t, "x").unwrap();
        als_geprueft(&dir, &o, e.version, "ich").unwrap();
        assert_eq!(zeige(&o)["stand"], "geprüft");
        assert_eq!(tu(&o, "pruefen", vec![GUT]), "stimmt");
        assert_eq!(zeige(&o)["stand"], "geprüft");
        // Neues Zip, gleicher Code: gleiche Beschreibung, nicht veraltet
        let gleich = Objekt {
            akte: &alt,
            quelle: "v2.zip",
        };
        assert_eq!(zeige(&gleich)["stand"], "geprüft");
        // Neues Zip, anderer Code: veraltet; die Prüfung macht einen Vorschlag, der Text bleibt
        let neu = akte("WHERE ID > 5");
        let n = Objekt {
            akte: &neu,
            quelle: "v3.zip",
        };
        assert_eq!(zeige(&n)["stand"], "veraltet");
        assert_eq!(
            zeige(&n)["geaendert"],
            json!({"code": true, "verweise": false})
        );
        assert_eq!(tu(&n, "pruefen", vec![SCHLECHT, NEU]), "vorschlag");
        let v = zeige(&n);
        assert!(v["eintrag"]["text"].as_str().unwrap().contains("Von Hand."));
        assert_eq!(
            v["eintrag"]["vorschlag"]["abweichungen"][0]["code"],
            "WHERE ID > 5"
        );
        let ver = v["eintrag"]["version"].as_u64().unwrap();
        let e = uebernehmen(&dir, &n, ver, "jetzt").unwrap();
        // Der eigene Abschnitt kommt mit
        assert!(!e.von_hand && e.text.ends_with("**Notiz**\nVon Hand.\n"));
        assert_eq!(zeige(&n)["stand"], "entwurf");
        // Zum alten Code gehört weiter der alte Text
        assert!(
            zeige(&o)["eintrag"]["text"]
                .as_str()
                .unwrap()
                .contains("Von Hand.")
        );
        assert!(zeige(&o)["eintrag"]["vorschlag"].is_null());
        // Neu schreiben über vorhandenem Text ist auch nur ein Vorschlag
        assert_eq!(tu(&o, "erstellen", vec![NEU, GUT]), "vorschlag");
        let ver = zeige(&o)["eintrag"]["version"].as_u64().unwrap();
        verwerfen(&dir, &o, ver).unwrap();
        assert!(zeige(&o)["eintrag"]["vorschlag"].is_null());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ein_auftrag_je_objekt() {
        let a = Auftraege::default();
        let k = ("q".to_owned(), "x".to_owned());
        assert!(a.beginne(&k, "erstellen", 1));
        assert!(!a.beginne(&k, "pruefen", 1));
        a.setze(&k, json!({"laeuft": false}));
        assert!(a.beginne(&k, "pruefen", 1));
    }
}
