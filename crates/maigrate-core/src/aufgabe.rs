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
    /// `anteil`: wie viel vom Platz für Code die Anfrage nutzt; 1, nach einem zu langen Prompt
    /// die Hälfte, dann ein Viertel.
    fn anfrage(&self, anteil: f64) -> String;
    fn lies(&self, antwort: &str, anteil: f64) -> Gelesen<Self::Ergebnis>;
}

/// Lehnt das LLM den Prompt ab, weil er länger ist als sein Kontext? Ollama, vLLM und
/// OpenAI melden das verschieden.
pub fn zu_lang(e: &anyhow::Error) -> bool {
    let t = format!("{e:#}").to_lowercase();
    [
        "context length",
        "context_length",
        "maximum context",
        "context window",
        "prompt is too long",
        "too many tokens",
    ]
    .iter()
    .any(|x| t.contains(x))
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

/// Aufgabe lösen, höchstens `versuche` Antworten. Bleibt am Schluss ein Mangel, gilt das letzte
/// brauchbare Ergebnis; ohne eines ist es ein Fehler. Ist der Prompt zu lang für das Modell,
/// fragt mAIgrate mit halb so viel Code noch einmal, höchstens zweimal (U35).
pub fn loese<A: Aufgabe>(
    llm: &mut dyn Antworter,
    a: &A,
    versuche: usize,
) -> Result<(A::Ergebnis, usize)> {
    let system = a.system();
    let mut anteil = 1.0;
    let mut anfrage = a.anfrage(anteil);
    let mut text = anfrage.clone();
    let mut brauchbar = None;
    let mut mangel = String::new();
    let mut n = 0;
    while n < versuche.max(1) {
        let antwort = match llm.frage(&system, &text) {
            Ok(x) => x,
            Err(e) if zu_lang(&e) && anteil > 0.3 => {
                anteil /= 2.0;
                anfrage = a.anfrage(anteil);
                text = anfrage.clone();
                continue;
            }
            Err(e) if zu_lang(&e) => bail!(
                "Das Objekt ist zu lang für das Modell, auch mit einem Viertel des Codes. \
                 Abhilfe: mehr Kontext einstellen ([llm] num_ctx) oder ein Modell mit mehr Kontext. \
                 Meldung des LLM: {e:#}"
            ),
            Err(e) => return Err(e),
        };
        n += 1;
        match a.lies(&antwort, anteil) {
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
        Some(e) => Ok((e, n)),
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
        fn anfrage(&self, _: f64) -> String {
            "Zahl über 5?".into()
        }
        fn lies(&self, a: &str, _: f64) -> Gelesen<i64> {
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

    /// Anfrage so lang wie der Anteil, Antwort mit dem Anteil.
    struct Lang;
    impl Aufgabe for Lang {
        type Ergebnis = f64;
        fn system(&self) -> String {
            String::new()
        }
        fn anfrage(&self, anteil: f64) -> String {
            "x".repeat((1000.0 * anteil) as usize)
        }
        fn lies(&self, _: &str, anteil: f64) -> Gelesen<f64> {
            Gelesen::Gut(anteil)
        }
    }

    /// Lehnt Fragen über `0` Zeichen ab wie Ollama.
    struct Klein(usize, usize);
    impl Antworter for Klein {
        fn frage(&mut self, _: &str, text: &str) -> Result<String> {
            self.1 += 1;
            if text.len() > self.0 {
                bail!(
                    "LLM antwortet mit HTTP 400 Bad Request: the prompt is longer than the context length currently available to the model"
                );
            }
            Ok("ok".into())
        }
    }

    #[test]
    fn zu_lang_mit_weniger_code() {
        let mut k = Klein(600, 0);
        assert_eq!(loese(&mut k, &Lang, 2).unwrap(), (0.5, 1));
        let mut k = Klein(300, 0);
        assert_eq!(loese(&mut k, &Lang, 2).unwrap().0, 0.25);
        assert_eq!(k.1, 3);
        let mut k = Klein(100, 0);
        let e = loese(&mut k, &Lang, 2).unwrap_err().to_string();
        assert!(e.contains("zu lang") && e.contains("num_ctx"), "{e}");
        assert_eq!(k.1, 3);
    }
}
