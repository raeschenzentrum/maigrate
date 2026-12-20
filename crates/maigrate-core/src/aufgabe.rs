//! Eine Aufgabe fürs LLM: eigener Prompt, eigene Eingaben, eigene Prüfung der Antwort.
//!
//! Das LLM steuert nichts. mAIgrate stellt die Frage, liest die Antwort mit Code und schickt
//! sie höchstens mit dem Mangel nochmals zurück. Erste Aufgabe: die Beschreibung eines
//! Objekts ([`crate::beschreibung`]).

use anyhow::{Result, bail};
use serde_json::Value;

use crate::llm::LlmClient;

/// Antwort nach der Prüfung mit Code.
pub enum Gelesen<T> {
    Gut(T),
    /// Was fehlt oder falsch ist; dazu das Ergebnis, falls es trotzdem brauchbar ist.
    Mangel(String, Option<T>),
}

pub trait Aufgabe {
    type Ergebnis;
    fn system(&self) -> String;
    fn anfrage(&self) -> String;
    fn lies(&self, antwort: &str) -> Gelesen<Self::Ergebnis>;
}

/// Wer Fragen beantwortet: der LLM-Zugang, in Tests eine feste Antwort.
pub trait Antworter {
    fn frage(&mut self, system: &str, text: &str) -> Result<String>;
}

impl Antworter for LlmClient {
    fn frage(&mut self, system: &str, text: &str) -> Result<String> {
        self.chat(system, text)
    }
}

/// Aufgabe lösen, höchstens `versuche` Aufrufe. Bleibt am Schluss ein Mangel, gilt das letzte
/// brauchbare Ergebnis; ohne eines ist es ein Fehler.
pub fn loese<A: Aufgabe>(
    llm: &mut dyn Antworter,
    a: &A,
    versuche: usize,
) -> Result<(A::Ergebnis, usize)> {
    let (system, anfrage) = (a.system(), a.anfrage());
    let mut text = anfrage.clone();
    let mut brauchbar = None;
    let mut mangel = String::new();
    for n in 1..=versuche.max(1) {
        let antwort = llm.frage(&system, &text)?;
        match a.lies(&antwort) {
            Gelesen::Gut(e) => return Ok((e, n)),
            Gelesen::Mangel(m, e) => {
                text = format!(
                    "{anfrage}\n\nDeine letzte Antwort war:\n{antwort}\n\nDaran stimmt nicht: {m}\nGib die ganze Antwort nochmals, korrigiert."
                );
                mangel = m;
                brauchbar = e.or(brauchbar);
            }
        }
    }
    match brauchbar {
        Some(e) => Ok((e, versuche)),
        None => bail!("Antwort des LLM nicht brauchbar: {mangel}"),
    }
}

/// JSON-Objekt aus einer Antwort, auch mit Text oder ``` darum.
pub fn json_objekt(antwort: &str) -> Result<Value, String> {
    let (Some(a), Some(b)) = (antwort.find('{'), antwort.rfind('}')) else {
        return Err("Die Antwort enthält kein JSON-Objekt.".into());
    };
    if b < a {
        return Err("Die Antwort enthält kein JSON-Objekt.".into());
    }
    serde_json::from_str(&antwort[a..=b]).map_err(|e| format!("Das JSON ist ungültig: {e}"))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Gibt die Antworten der Reihe nach und merkt sich die Fragen.
    pub(crate) struct Fest(pub Vec<String>, pub Vec<String>);
    impl Antworter for Fest {
        fn frage(&mut self, _: &str, text: &str) -> Result<String> {
            self.1.push(text.to_owned());
            Ok(self.0.remove(0))
        }
    }

    struct Zahl;
    impl Aufgabe for Zahl {
        type Ergebnis = i64;
        fn system(&self) -> String {
            String::new()
        }
        fn anfrage(&self) -> String {
            "Zahl über 5?".into()
        }
        fn lies(&self, a: &str) -> Gelesen<i64> {
            match json_objekt(a).map(|v| v["n"].as_i64().unwrap_or(0)) {
                Ok(n) if n > 5 => Gelesen::Gut(n),
                Ok(n) => Gelesen::Mangel(format!("{n} ist zu klein"), Some(n)),
                Err(e) => Gelesen::Mangel(e, None),
            }
        }
    }

    #[test]
    fn zweiter_versuch_mit_mangel() {
        let mut f = Fest(vec!["{\"n\":3}".into(), "Gern: {\"n\":7}".into()], vec![]);
        assert_eq!(loese(&mut f, &Zahl, 2).unwrap(), (7, 2));
        assert!(f.1[1].contains("3 ist zu klein"));
        // Das brauchbare Ergebnis aus dem ersten Versuch bleibt
        let mut f = Fest(vec!["{\"n\":3}".into(), "nein".into()], vec![]);
        assert_eq!(loese(&mut f, &Zahl, 2).unwrap().0, 3);
        let mut f = Fest(vec!["nein".into()], vec![]);
        assert!(loese(&mut f, &Zahl, 1).is_err());
    }
}
