//! Wissen aus Markdown-Ordnern: Regeln, Beschreibungen, Besonderheiten.
//!
//! Das LLM bekommt nie den ganzen Ordner, sondern nur die Abschnitte, die zur Frage passen.
//! Die Auswahl rechnet mAIgrate selbst (Stichwortsuche nach BM25), ohne LLM und ohne Index auf
//! der Platte: Änderungen an den Dateien gelten sofort.
//!
//! Wofür das LLM eine Datei bekommt, steht in ihrem Kopf ([`Ki`]): ohne Angabe für Chat und
//! Beschreibungen, mit `ki: übersetzen` auch beim Übersetzen und Reparieren, mit `ki: nein` nie.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Längere Abschnitte werden an Absätzen geteilt.
const MAX_ABSCHNITT: usize = 1800;

/// Wofür das LLM eine Datei bekommt.
///
/// Beim Übersetzen nur auf ausdrücklichen Wunsch: Im Test (2026-12-20, drei Views) ersetzte
/// das LLM mit allgemeinen Texten im Prompt Werte durch `NULL`, statt sie zu übersetzen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ki {
    Nein,
    Chat,
    Uebersetzen,
}

impl Ki {
    /// Aus dem Text einer Datei.
    pub fn aus(text: &str) -> Self {
        match feld(kopf(text).0, "ki")
            .map(|v| v.to_lowercase())
            .as_deref()
        {
            Some("nein" | "no" | "false" | "aus") => Ki::Nein,
            Some("übersetzen" | "uebersetzen" | "translate") => Ki::Uebersetzen,
            _ => Ki::Chat,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Ki::Nein => "nein",
            Ki::Chat => "ja",
            Ki::Uebersetzen => "übersetzen",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Abschnitt {
    /// Bereich, z. B. «Anwendung» oder der Name des Projekts.
    pub bereich: String,
    /// Pfad im Ordner des Bereichs.
    pub pfad: String,
    /// Titel der Datei.
    pub titel: String,
    /// Überschriften über dem Text, z. B. `Tabellen › Primary Index`.
    pub ort: String,
    pub text: String,
    pub ki: Ki,
    worte: HashMap<String, usize>,
    laenge: usize,
}

#[derive(Default)]
pub struct Wissen {
    abschnitte: Vec<Abschnitt>,
}

/// Kopf (`---` … `---`) und Text einer Markdown-Datei.
pub fn kopf(text: &str) -> (&str, &str) {
    let t = text.strip_prefix('\u{feff}').unwrap_or(text);
    let Some(rest) = t
        .strip_prefix("---\n")
        .or_else(|| t.strip_prefix("---\r\n"))
    else {
        return ("", t);
    };
    let mut pos = 0;
    for z in rest.split_inclusive('\n') {
        if z.trim_end() == "---" {
            return (&rest[..pos], &rest[pos + z.len()..]);
        }
        pos += z.len();
    }
    ("", t)
}

/// Einfacher Wert aus dem Kopf, ohne Anführungszeichen.
pub fn feld(kopf: &str, name: &str) -> Option<String> {
    kopf.lines().find_map(|z| {
        let (k, v) = z.split_once(':')?;
        if k != name {
            return None;
        }
        let v = v.trim();
        let v = if v.len() >= 2 && v.starts_with('"') && v.ends_with('"') {
            v[1..v.len() - 1]
                .replace("\\\"", "\"")
                .replace("\\\\", "\\")
        } else if v.len() >= 2 && v.starts_with('\'') && v.ends_with('\'') {
            v[1..v.len() - 1].replace("''", "'")
        } else {
            v.to_owned()
        };
        Some(v).filter(|v| !v.is_empty())
    })
}

/// Titel: `titel` im Kopf, erste Überschrift, sonst der Dateiname.
pub fn titel(text: &str, pfad: &str) -> String {
    let (k, body) = kopf(text);
    feld(k, "titel")
        .or_else(|| feld(k, "title"))
        .or_else(|| {
            body.lines()
                .find_map(|z| z.strip_prefix("# "))
                .map(|z| z.trim().to_owned())
        })
        .unwrap_or_else(|| {
            let n = pfad.rsplit('/').next().unwrap_or(pfad);
            n.strip_suffix(".md").unwrap_or(n).to_owned()
        })
}

/// Markdown-Dateien eines Ordners, sortiert. Ohne Verstecktes und ohne Verweise (Symlinks),
/// damit nichts ausserhalb des Ordners sichtbar wird.
pub fn dateien(ordner: &Path) -> Vec<String> {
    fn geh(d: &Path, vor: &str, tiefe: usize, out: &mut Vec<String>) {
        let Ok(l) = std::fs::read_dir(d) else { return };
        for e in l.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let Ok(art) = e.file_type() else { continue };
            if n.starts_with('.') || art.is_symlink() {
                continue;
            }
            if art.is_dir() && tiefe < 8 {
                geh(&e.path(), &format!("{vor}{n}/"), tiefe + 1, out);
            } else if art.is_file() && n.to_lowercase().ends_with(".md") {
                out.push(format!("{vor}{n}"));
            }
        }
    }
    let mut out = Vec::new();
    geh(ordner, "", 0, &mut out);
    out.sort();
    out
}

const FUELL: &[&str] = &[
    "der", "die", "das", "den", "dem", "des", "ein", "eine", "einen", "einer", "und", "oder",
    "ist", "sind", "wird", "werden", "wie", "was", "wo", "warum", "welche", "welcher", "welches",
    "von", "vom", "zu", "zum", "zur", "in", "im", "auf", "an", "am", "mit", "für", "nicht", "auch",
    "es", "ich", "du", "kann", "gibt", "hat", "bei", "aus", "als", "nach", "dann", "nur", "the",
    "is", "are", "of", "to", "and", "or", "for", "with", "not", "this", "that", "as", "select",
    "from", "where", "sql", "teradata",
];

fn worte(t: &str) -> impl Iterator<Item = String> + '_ {
    t.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| w.chars().count() > 1)
        .map(|w| w.to_lowercase())
        .filter(|w| !FUELL.contains(&w.as_str()))
}

impl Wissen {
    /// Ordner mit Markdown-Dateien: `(Bereich, Ordner)`.
    pub fn laden(ordner: &[(String, PathBuf)]) -> Self {
        let mut w = Self::default();
        for (bereich, o) in ordner {
            for p in dateien(o) {
                if let Ok(b) = std::fs::read(o.join(&p)) {
                    w.dazu(bereich, &p, &String::from_utf8_lossy(&b));
                }
            }
        }
        w
    }

    /// Ein Dokument aufnehmen, zerlegt nach Überschriften.
    pub fn dazu(&mut self, bereich: &str, pfad: &str, text: &str) {
        let (_, body) = kopf(text);
        let ki = Ki::aus(text);
        let t = titel(text, pfad);
        let mut stufen: Vec<(usize, String)> = Vec::new();
        let mut puffer = String::new();
        let mut code = false;
        for z in body.lines() {
            if z.trim_start().starts_with("```") {
                code = !code;
            }
            let n = z.chars().take_while(|c| *c == '#').count();
            if !code && (1..=6).contains(&n) && z[n..].starts_with(' ') {
                self.stueck(bereich, pfad, &t, &stufen, &mut puffer, ki);
                stufen.retain(|(s, _)| *s < n);
                stufen.push((n, z[n..].trim().to_owned()));
                continue;
            }
            // Zu lang: am nächsten Absatz oder Listenpunkt teilen
            if !code
                && puffer.len() > MAX_ABSCHNITT
                && (z.trim().is_empty() || z.starts_with("- ") || z.starts_with('|'))
            {
                self.stueck(bereich, pfad, &t, &stufen, &mut puffer, ki);
            }
            puffer.push_str(z);
            puffer.push('\n');
        }
        self.stueck(bereich, pfad, &t, &stufen, &mut puffer, ki);
    }

    fn stueck(
        &mut self,
        bereich: &str,
        pfad: &str,
        titel: &str,
        stufen: &[(usize, String)],
        puffer: &mut String,
        ki: Ki,
    ) {
        let text = std::mem::take(puffer).trim().to_owned();
        if text.is_empty() {
            return;
        }
        let ort: Vec<&str> = stufen
            .iter()
            .map(|(_, t)| t.as_str())
            .filter(|t| *t != titel)
            .collect();
        let ort = ort.join(" › ");
        let mut w: HashMap<String, usize> = HashMap::new();
        let mut laenge = 0;
        for x in worte(&text) {
            *w.entry(x).or_default() += 1;
            laenge += 1;
        }
        // Titel und Überschriften sagen mehr aus als der Text
        for x in worte(titel).chain(worte(&ort)) {
            *w.entry(x).or_default() += 3;
        }
        self.abschnitte.push(Abschnitt {
            bereich: bereich.to_owned(),
            pfad: pfad.to_owned(),
            titel: titel.to_owned(),
            ort,
            text,
            ki,
            worte: w,
            laenge,
        });
    }

    /// Passende Abschnitte, beste zuerst, nur aus Dateien mit mindestens der Freigabe `ki`.
    pub fn suche(&self, frage: &str, anzahl: usize, ki: Ki) -> Vec<&Abschnitt> {
        let f: HashSet<String> = worte(frage).collect();
        let l: Vec<&Abschnitt> = self.abschnitte.iter().filter(|a| a.ki >= ki).collect();
        if f.is_empty() || l.is_empty() {
            return Vec::new();
        }
        let n = l.len() as f64;
        let schnitt = l.iter().map(|a| a.laenge).sum::<usize>() as f64 / n;
        let idf: HashMap<&String, f64> = f
            .iter()
            .map(|w| {
                let df = l.iter().filter(|a| a.worte.contains_key(w)).count() as f64;
                (w, (1.0 + (n - df + 0.5) / (df + 0.5)).ln())
            })
            .collect();
        let mut r: Vec<(f64, &Abschnitt)> = l
            .into_iter()
            .filter_map(|a| {
                let p: f64 = f
                    .iter()
                    .filter_map(|w| {
                        let tf = *a.worte.get(w)? as f64;
                        let norm = 1.2 * (0.25 + 0.75 * a.laenge as f64 / schnitt.max(1.0));
                        Some(idf[w] * tf * 2.2 / (tf + norm))
                    })
                    .sum();
                (p > 0.0).then_some((p, a))
            })
            .collect();
        r.sort_by(|a, b| b.0.total_cmp(&a.0));
        // Was viel schlechter passt als der beste Treffer, lenkt nur ab
        let grenze = r.first().map_or(0.0, |x| x.0 * 0.45);
        r.into_iter()
            .take_while(|x| x.0 >= grenze)
            .take(anzahl)
            .map(|x| x.1)
            .collect()
    }

    /// Treffer als Text fürs LLM, höchstens `platz` Zeichen. Dazu die benutzten Abschnitte.
    pub fn fuer_llm(
        &self,
        frage: &str,
        anzahl: usize,
        platz: usize,
        ki: Ki,
    ) -> (String, Vec<&Abschnitt>) {
        let mut text = String::new();
        let mut benutzt = Vec::new();
        let mut rest = platz;
        for a in self.suche(frage, anzahl, ki) {
            let mut s = format!("[{}]\n", fundstelle(a));
            if rest < s.chars().count() + 200 {
                break;
            }
            let frei = rest - s.chars().count();
            if a.text.chars().count() > frei {
                s.extend(a.text.chars().take(frei.saturating_sub(2)));
                s.push('…');
            } else {
                s.push_str(&a.text);
            }
            rest = rest.saturating_sub(s.chars().count() + 2);
            text.push_str(&s);
            text.push_str("\n\n");
            benutzt.push(a);
        }
        (text.trim_end().to_owned(), benutzt)
    }
}

pub fn fundstelle(a: &Abschnitt) -> String {
    let mut s = format!("{} › {}", a.bereich, a.titel);
    if !a.ort.is_empty() {
        s.push_str(" › ");
        s.push_str(&a.ort);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "---\ntitel: \"Teradata \\\"kurz\\\"\"\n---\n# Teradata\n\nAllgemeines.\n\n## Primary Index\n\nDer Primary Index verteilt die Zeilen auf die AMPs.\n\n## Text\n\nCHARINDEX wird POSITION.\n```sql\n# kein Titel\n```\n";

    #[test]
    fn zerlegt_und_findet() {
        let mut w = Wissen::default();
        w.dazu("Anwendung", "td.md", DOC);
        w.dazu("Projekt", "x.md", "---\nki: nein\n---\nCHARINDEX geheim");
        let r = w.suche("Was wird aus CHARINDEX?", 5, Ki::Chat);
        assert_eq!(r.len(), 1);
        assert_eq!(
            fundstelle(r[0]),
            "Anwendung › Teradata \"kurz\" › Teradata › Text"
        );
        assert!(r[0].text.contains("# kein Titel"));
        assert_eq!(w.suche("CHARINDEX", 5, Ki::Nein).len(), 2);
        assert!(w.suche("CHARINDEX", 5, Ki::Uebersetzen).is_empty());
        w.dazu("P", "y.md", "---\nki: übersetzen\n---\nCHARINDEX");
        assert_eq!(w.suche("CHARINDEX", 5, Ki::Uebersetzen).len(), 1);
        assert!(w.suche("Warum ist das so", 5, Ki::Chat).is_empty());
        let (t, b) = w.fuer_llm("Primary Index verteilt", 3, 1000, Ki::Chat);
        assert!(t.starts_with("[Anwendung › ") && t.contains("AMPs"));
        assert_eq!(b.len(), 1);
    }

    #[test]
    fn kopf_und_titel() {
        assert_eq!(kopf("ohne"), ("", "ohne"));
        assert_eq!(kopf("---\na: 1\n---\nText"), ("a: 1\n", "Text"));
        assert_eq!(kopf("---\nnie zu"), ("", "---\nnie zu"));
        assert_eq!(titel("# Hallo\n", "a.md"), "Hallo");
        assert_eq!(titel("x", "b/a.md"), "a");
        assert_eq!(feld("a: 'it''s'\nb:\n", "a").as_deref(), Some("it's"));
        assert_eq!(feld("a: 1\nb:\n", "b"), None);
    }
}
