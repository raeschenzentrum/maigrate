//! Fortschritt während `check` und `deploy`.
//!
//! Die Bibliothek meldet Ereignisse, das Frontend entscheidet, was es zeigt:
//! die CLI als Zeilen in der Konsole, später der HTTP-Service als JSON-Strom.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    /// Ein neuer Abschnitt beginnt, z. B. `Tabellen` mit 603 Objekten.
    Phase { name: String, total: usize },
    /// Arbeit an einem Objekt läuft und kann dauern, z. B. ein LLM-Aufruf.
    Working {
        phase: String,
        object: String,
        what: String,
    },
    /// Ein Objekt ist fertig.
    Done {
        phase: String,
        object: String,
        /// Laufende Nummer ab 1 im Abschnitt.
        index: usize,
        total: usize,
        ok: bool,
        /// Nicht gesendet (Objekt fehlt, LLM nicht konfiguriert …); `detail` nennt den Grund.
        skipped: bool,
        /// z. B. `llm, 2 Versuche` oder die Fehlermeldung.
        detail: Option<String>,
        /// Sekunden für dieses Objekt.
        secs: f64,
    },
}

/// Empfänger der Ereignisse.
pub trait Progress {
    fn event(&mut self, e: &Event);
}

/// Meldet nichts.
pub struct Silent;

impl Progress for Silent {
    fn event(&mut self, _: &Event) {}
}

impl<F: FnMut(&Event)> Progress for F {
    fn event(&mut self, e: &Event) {
        self(e)
    }
}

/// Zählt innerhalb eines Abschnitts mit und misst die Zeit je Objekt.
pub(crate) struct Tracker {
    phase: String,
    total: usize,
    index: usize,
    started: std::time::Instant,
}

impl Tracker {
    pub(crate) fn start(p: &mut dyn Progress, name: &str, total: usize) -> Self {
        p.event(&Event::Phase {
            name: name.into(),
            total,
        });
        Self {
            phase: name.into(),
            total,
            index: 0,
            started: std::time::Instant::now(),
        }
    }

    /// Beginn der Arbeit an einem Objekt: setzt die Zeitmessung zurück.
    pub(crate) fn begin(&mut self) {
        self.started = std::time::Instant::now();
    }

    pub(crate) fn working(&self, p: &mut dyn Progress, object: &str, what: &str) {
        p.event(&Event::Working {
            phase: self.phase.clone(),
            object: object.into(),
            what: what.into(),
        });
    }

    pub(crate) fn done(
        &mut self,
        p: &mut dyn Progress,
        object: &str,
        ok: bool,
        detail: Option<String>,
    ) {
        self.finish(p, object, ok, false, detail);
    }

    /// Objekt nicht gesendet, mit Grund.
    pub(crate) fn skipped(&mut self, p: &mut dyn Progress, object: &str, reason: String) {
        self.finish(p, object, false, true, Some(reason));
    }

    fn finish(
        &mut self,
        p: &mut dyn Progress,
        object: &str,
        ok: bool,
        skipped: bool,
        detail: Option<String>,
    ) {
        self.index += 1;
        p.event(&Event::Done {
            phase: self.phase.clone(),
            object: object.into(),
            index: self.index,
            total: self.total,
            ok,
            skipped,
            detail,
            secs: self.started.elapsed().as_secs_f64(),
        });
        self.started = std::time::Instant::now();
    }
}
