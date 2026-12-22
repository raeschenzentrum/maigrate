//! Beschreibung eines Objekts in einfacher Sprache, geschrieben vom LLM.
//!
//! Was sicher ist, kommt aus der Lineage ([`crate::herkunft`]): Ein- und Ausgänge, Aufrufe,
//! Aufrufer. Das LLM erklärt nur, wofür sie da sind. Die Namen setzt mAIgrate selbst in den
//! Text ein, das LLM arbeitet mit Kürzeln (E1, A1, R1). Danach prüft Code, ob ein Verweis
//! fehlt oder ein Name vorkommt, den es im Code nicht gibt.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use serde::Serialize;
use serde_json::Value;

use crate::aufgabe::{Aufgabe, Gelesen, json_objekt};
use crate::herkunft::{Herkunft, Kante};
use crate::lexer::{TokKind, lex};
use crate::llm::fnv1a;
use crate::rules::book::{active, fill};

/// Ein Objekt, auf das der Code verweist.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Bezug {
    /// `E1`, `A1`, `R1`; bei Aufrufern leer.
    pub kuerzel: String,
    pub id: String,
    pub name: String,
    pub db: String,
    pub art: String,
    /// Nicht im Export.
    pub fehlt: bool,
}

/// Alles, was mAIgrate sicher über ein Objekt weiss.
#[derive(Debug, Clone, Serialize)]
pub struct Akte {
    pub id: String,
    pub name: String,
    pub db: String,
    pub art: String,
    pub dynamisch: bool,
    pub eingaenge: Vec<Bezug>,
    pub ausgaenge: Vec<Bezug>,
    pub aufrufe: Vec<Bezug>,
    pub aufrufer: Vec<Bezug>,
    #[serde(skip)]
    pub code: String,
    /// Text aus der Datei mit Kommentaren, fürs LLM.
    #[serde(skip)]
    original: Option<String>,
    /// Definitionen der beteiligten Tabellen, gekürzt.
    #[serde(skip)]
    tabellen: Vec<(String, String)>,
}

/// Prüfsummen zum Stand der Beschreibung.
#[derive(Debug, Clone, Serialize, serde::Deserialize, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Summen {
    /// Code ohne Kommentare, Leerraum und Gross/Klein von Schlüsselwörtern.
    pub code: String,
    /// Ein- und Ausgänge, Aufrufe und Aufrufer.
    pub verweise: String,
}

impl Akte {
    /// Namen für die Suche im Wissen: das Objekt und alles, worauf es verweist.
    pub fn stichworte(&self) -> String {
        let mut v = vec![self.name.clone(), self.db.clone()];
        for l in [&self.eingaenge, &self.ausgaenge, &self.aufrufe] {
            v.extend(namen(l));
        }
        v.join(" ")
    }

    /// Akte zu einem Objekt der Quelle; `None`, wenn es fehlt oder keinen Code hat.
    pub fn neu(h: &Herkunft, id: &str) -> Option<Self> {
        let i = h.knoten.iter().position(|k| k.id == id && !k.fehlt)?;
        let k = &h.knoten[i];
        let code = h
            .code
            .get(id)
            .filter(|c| !c.trim().is_empty())?
            .trim()
            .to_owned();
        let liste = |prefix: &str, wahl: &dyn Fn(usize, usize, Kante) -> Option<usize>| {
            let mut v: BTreeSet<(String, usize)> = BTreeSet::new();
            for &(a, b, e) in &h.kanten {
                if let Some(x) = wahl(a, b, e) {
                    v.insert((h.knoten[x].id.clone(), x));
                }
            }
            v.into_iter()
                .enumerate()
                .map(|(n, (_, x))| {
                    let o = &h.knoten[x];
                    Bezug {
                        kuerzel: if prefix.is_empty() {
                            String::new()
                        } else {
                            format!("{prefix}{}", n + 1)
                        },
                        id: o.id.clone(),
                        name: o.name.clone(),
                        db: o.db.clone(),
                        art: o.art.clone(),
                        fehlt: o.fehlt,
                    }
                })
                .collect::<Vec<_>>()
        };
        let liest = |e| matches!(e, Kante::Liest | Kante::Function);
        let eingaenge = liste("E", &|a, b, e| (b == i && liest(e)).then_some(a));
        let ausgaenge = liste("A", &|a, b, e| {
            (a == i && e == Kante::Schreibt).then_some(b)
        });
        // Bei Tabellen sind die Lader die Eingänge
        let eingaenge = if k.art == "Tabelle" {
            liste("E", &|a, b, e| {
                (b == i && e == Kante::Schreibt).then_some(a)
            })
        } else {
            eingaenge
        };
        let aufrufe = liste("R", &|a, b, e| (a == i && e == Kante::Ruft).then_some(b));
        // Wer es aufruft, bei Tabellen, Views und Functions: wer es liest
        let aufrufer = liste("", &|a, b, e| {
            if b == i && e == Kante::Ruft {
                Some(a)
            } else {
                (a == i && liest(e)).then_some(b)
            }
        });
        let mut tabellen = Vec::new();
        for b in ausgaenge.iter().chain(&eingaenge) {
            if b.art == "Tabelle"
                && !b.fehlt
                && !tabellen.iter().any(|(n, _)| *n == b.id)
                && let Some(c) = h.code.get(&b.id)
            {
                tabellen.push((b.id.clone(), kurz_ddl(c, &code)));
            }
        }
        // Bei einer Tabelle sagt erst der Code der Lader, was hineinkommt
        if k.art == "Tabelle" {
            for b in eingaenge.iter().take(12) {
                if let Some(c) = h.original.get(&b.id).or_else(|| h.code.get(&b.id)) {
                    let a = auszug(c, &k.name);
                    if !a.is_empty() {
                        tabellen.push((b.id.clone(), format!("Auszug aus `{}`:\n{a}", b.name)));
                    }
                }
            }
        }
        Some(Self {
            id: id.to_owned(),
            name: k.name.clone(),
            db: k.db.clone(),
            art: k.art.clone(),
            dynamisch: k.dynamisch,
            eingaenge,
            ausgaenge,
            aufrufe,
            aufrufer,
            code,
            original: h.original.get(id).cloned(),
            tabellen,
        })
    }

    pub fn summen(&self) -> Summen {
        let mut v = String::new();
        for (t, l) in [
            ("E", &self.eingaenge),
            ("A", &self.ausgaenge),
            ("R", &self.aufrufe),
            ("W", &self.aufrufer),
        ] {
            for b in l {
                let _ = writeln!(v, "{t} {}", b.id);
            }
        }
        Summen {
            code: format!("{:016x}", fnv1a(&normal(&self.code))),
            verweise: format!("{:016x}", fnv1a(&v)),
        }
    }

    /// Verweise mit Kürzel (E, A, R).
    fn mit_kuerzel(&self) -> impl Iterator<Item = &Bezug> {
        self.eingaenge
            .iter()
            .chain(&self.ausgaenge)
            .chain(&self.aufrufe)
    }

    /// Objekte, die Eingang und Ausgang sind.
    fn beides(&self) -> Vec<&Bezug> {
        self.ausgaenge
            .iter()
            .filter(|a| self.eingaenge.iter().any(|e| e.id == a.id))
            .collect()
    }

    fn verweise_text(&self) -> String {
        let mut t = String::new();
        let tabelle = self.art == "Tabelle";
        for (titel, l) in [
            (
                if tabelle {
                    "Geladen durch"
                } else {
                    "Eingänge (gelesen)"
                },
                &self.eingaenge,
            ),
            ("Ausgänge (geschrieben)", &self.ausgaenge),
            ("Ruft auf", &self.aufrufe),
        ] {
            if l.is_empty() {
                if !tabelle {
                    let _ = writeln!(t, "{titel}: keine");
                }
                continue;
            }
            let _ = writeln!(t, "{titel}:");
            for b in l {
                let _ = writeln!(
                    t,
                    "- {}: {} `{}` in {}{}",
                    b.kuerzel,
                    b.art,
                    b.name,
                    b.db,
                    if b.fehlt {
                        " (Definition nicht bekannt)"
                    } else {
                        ""
                    }
                );
            }
        }
        // Steht nicht im Code des Objekts; ohne diese Liste hält die Prüfung es für erfunden
        let w: Vec<String> = self
            .aufrufer
            .iter()
            .take(MAX_AUFRUFER)
            .map(|b| format!("`{}`", b.name))
            .collect();
        let _ = writeln!(
            t,
            "Aufgerufen oder gelesen von (aus dem Code anderer Objekte, sicher): {}{}",
            if w.is_empty() {
                "keinem Objekt im Zip".into()
            } else {
                w.join(", ")
            },
            if self.aufrufer.len() > MAX_AUFRUFER {
                " und weiteren"
            } else {
                ""
            }
        );
        let b = self.beides();
        if !b.is_empty() {
            let n: Vec<String> = b.iter().map(|b| format!("`{}`", b.name)).collect();
            let _ = writeln!(t, "Eingang und Ausgang zugleich: {}", n.join(", "));
        }
        if self.dynamisch {
            t.push_str(
                "Achtung: Das Objekt enthält dynamisches SQL. Verweise darin sind hier nicht aufgeführt.\n",
            );
        }
        t
    }

    /// Code und Tabellen, so dass die Anfrage in den Kontext passt. `true`: Code gekürzt.
    fn passend(&self, zeichen: usize) -> (String, String, bool) {
        let platz = zeichen.max(4000);
        // Mit Kommentaren, wenn es passt; sonst zählt der Code mehr
        if let Some(o) = &self.original
            && !o.is_empty()
            && o.chars().count() <= platz
        {
            let t = self.tabellen_text(platz - o.chars().count());
            return (o.clone(), t, false);
        }
        // Zu lang: erst gleich gebaute Zeilen zusammenfassen (U35, Strategie 3), dann kürzen
        let roh = if self.code.chars().count() > platz {
            // Mit Kommentaren, wenn es so passt; sie erklären oft, was der Code nicht zeigt
            let quelle = self.original.as_deref().unwrap_or(&self.code);
            let mit = verdichte(quelle, true);
            if mit.chars().count() <= platz {
                mit
            } else {
                verdichte(quelle, false)
            }
        } else {
            self.code.clone()
        };
        let gekuerzt = roh.chars().count() > platz;
        let code = if gekuerzt {
            let c: String = roh.chars().take(platz).collect();
            format!("{c}\n-- … ab hier gekürzt, der Rest des Codes fehlt")
        } else {
            roh
        };
        let t = self.tabellen_text(platz.saturating_sub(code.chars().count()));
        (code, t, gekuerzt)
    }

    /// Definitionen der Tabellen, soweit sie in `rest` Zeichen passen.
    fn tabellen_text(&self, mut rest: usize) -> String {
        let mut t = String::new();
        for (_, d) in &self.tabellen {
            let n = d.chars().count() + 1;
            if n > rest {
                continue;
            }
            rest -= n;
            t.push_str(d);
            t.push('\n');
        }
        if t.is_empty() {
            t.push_str("keine\n");
        }
        t
    }
}

/// Stellen in `code`, die `name` nennen, mit den Zeilen danach; höchstens 900 Zeichen.
fn auszug(code: &str, name: &str) -> String {
    let l: Vec<&str> = code.lines().collect();
    let gross = name.to_uppercase();
    let mut t = String::new();
    let mut ab = 0;
    for (i, z) in l.iter().enumerate() {
        if i < ab || !enthaelt_wort(&z.to_uppercase(), &gross) {
            continue;
        }
        let (von, bis) = (i.saturating_sub(1).max(ab), (i + 7).min(l.len()));
        for z in &l[von..bis] {
            if t.chars().count() + z.chars().count() > 900 {
                return t;
            }
            t.push_str(z.trim_end());
            t.push('\n');
        }
        t.push_str("…\n");
        ab = bis;
    }
    t
}

/// Hat der Text «ueber» statt «über»? Das LLM lässt Umlaute manchmal weg.
fn ohne_umlaute(text: &str) -> bool {
    // Namen in Backticks zählen nicht
    let t: String = text
        .split('`')
        .step_by(2)
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    [
        " fuer ",
        "ueber",
        "fuehr",
        "fuell",
        "schluessel",
        "laedt",
        "waere",
        "moegl",
        "pruef",
        "eingefueg",
        "zurueck",
        "loesch",
        "eintraeg",
    ]
    .iter()
    .any(|w| t.contains(w))
}

/// Code ohne Kommentare und Leerraum; Wörter gross, denn T-SQL unterscheidet sie nicht.
fn normal(code: &str) -> String {
    let mut t = String::new();
    for b in lex(code) {
        for k in b.tokens {
            match k.kind {
                TokKind::Word | TokKind::Ident => t.push_str(&k.text.to_uppercase()),
                TokKind::Str => {
                    t.push('\'');
                    t.push_str(&k.text);
                }
                _ => t.push_str(&k.text),
            }
            t.push('\u{1}');
        }
        t.push('\u{2}');
    }
    t
}

/// `CREATE TABLE` ohne Leerraum und Kommentare, nur der erste Batch. Bei langen Definitionen
/// nur die Spalten, die `code` nennt, höchstens 1800 Zeichen.
fn kurz_ddl(ddl: &str, code: &str) -> String {
    let ohne: String = ddl
        .lines()
        .map(|l| l.split("--").next().unwrap_or_default().trim())
        .take_while(|l| !l.eq_ignore_ascii_case("GO"))
        .collect::<Vec<_>>()
        .join(" ");
    let t = ohne.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() <= 1800 {
        return t;
    }
    let Some((kopf, rumpf)) = t.split_once('(') else {
        return t.chars().take(1800).collect::<String>() + " …";
    };
    // Spalten an Kommas ausserhalb von Klammern trennen
    let (mut tiefe, mut spalten) = (0i32, vec![String::new()]);
    for c in rumpf.chars() {
        match c {
            '(' => tiefe += 1,
            ')' => tiefe -= 1,
            ',' if tiefe == 0 => {
                spalten.push(String::new());
                continue;
            }
            _ => {}
        }
        if tiefe < 0 {
            break;
        }
        spalten.last_mut().unwrap().push(c);
    }
    let code = glatt(&code.to_uppercase());
    let alle = spalten.len();
    let mut laenge = 0;
    spalten.retain(|s| {
        let s = s.trim();
        let name = match s.strip_prefix('[') {
            Some(r) => r.split(']').next(),
            None => s.split(' ').next(),
        };
        let da = laenge < 1800 && enthaelt_wort(&code, &name.unwrap_or_default().to_uppercase());
        laenge += if da { s.len() } else { 0 };
        da
    });
    format!(
        "{}({}) -- und {} weitere Spalten, die der Code nicht nennt",
        kopf,
        spalten.join(","),
        alle - spalten.len()
    )
}

/// Zeichen je Token, vorsichtig geschätzt. Gemessen bei langem SQL: 2,4 bis 2,5, bei kurzem 3,3
/// (U35).
const ZEICHEN_JE_TOKEN: f64 = 2.2;
/// Tokens für die Antwort. Beim zweiten Versuch steht auch die erste Antwort im Prompt.
const ANTWORT_TOKENS: usize = 6000;

/// Wie viele Zeichen Code und Tabellen Platz haben neben `fest` Zeichen für alles andere
/// (Anweisungen, Verweise, Wissen, bisheriger Text). `anteil` wie bei [`Aufgabe::anfrage`].
fn platz(num_ctx: u32, fest: usize, anteil: f64) -> usize {
    let alles = (num_ctx as usize).saturating_sub(ANTWORT_TOKENS) as f64 * ZEICHEN_JE_TOKEN;
    // 200 Zeichen für den Hinweis auf die Kürzung und die Namen im Kopf der Anfrage
    ((alles - fest as f64 - 200.0).max(0.0) * anteil) as usize
}

/// Code mit gleich gebauten Zeilen zusammengefasst (U35, Strategie 3). Leerzeilen und
/// Trennlinien aus `-` fallen weg, andere Kommentarzeilen nur ohne `kommentare`.
///
/// Wiederholt sich ein Block von 1 bis 8 Zeilen mindestens dreimal, die sich nur in Namen,
/// Zahlen und Strings unterscheiden, bleiben die ersten zwei Wiederholungen ganz. Von den
/// übrigen steht je eine Kommentarzeile mit den Werten, die sich ändern. So sieht das LLM
/// alle Tabellen und Spalten, aber nicht jedes Mal den gleichen Rahmen.
pub fn verdichte(code: &str, kommentare: bool) -> String {
    let zeilen: Vec<&str> = code
        .lines()
        .map(str::trim_end)
        .filter(|z| {
            let t = z.trim_start();
            let strich = t.chars().all(|c| c == '-');
            !t.is_empty() && !strich && (kommentare || !t.starts_with("--"))
        })
        .collect();
    let formen: Vec<(String, Vec<String>)> = zeilen.iter().map(|z| form(z)).collect();
    let mut aus = String::new();
    let mut i = 0;
    while i < zeilen.len() {
        // Längster Gewinn: Blocklänge k mit r Wiederholungen
        let mut best = (0usize, 0usize);
        for k in 1..=8 {
            let mut r = 1;
            while i + (r + 1) * k <= zeilen.len()
                && (0..k).all(|j| formen[i + r * k + j].0 == formen[i + j].0)
            {
                r += 1;
            }
            if r >= 3 && (r - 2) * k > best.0.saturating_sub(2) * best.1 {
                best = (r, k);
            }
        }
        let (r, k) = best;
        if r < 3 {
            aus.push_str(zeilen[i]);
            aus.push('\n');
            i += 1;
            continue;
        }
        for z in &zeilen[i..i + 2 * k] {
            aus.push_str(z);
            aus.push('\n');
        }
        // Werte je Wiederholung; was in allen gleich ist, fällt weg
        let werte: Vec<Vec<&str>> = (0..r)
            .map(|n| {
                (0..k)
                    .flat_map(|j| formen[i + n * k + j].1.iter().map(String::as_str))
                    .collect()
            })
            .collect();
        let anders: Vec<usize> = (0..werte[0].len())
            .filter(|&p| werte.iter().any(|w| w[p] != werte[0][p]))
            .collect();
        let _ = writeln!(
            aus,
            "-- [mAIgrate] Hier folgen im Code {} weitere Wiederholungen dieses Blocks. Sie sind echter Code, nicht auskommentiert. Um Platz zu sparen, steht je Wiederholung nur eine Zeile mit den Werten, die sich ändern:",
            r - 2
        );
        for w in &werte[2..] {
            let v: Vec<&str> = anders.iter().map(|&p| w[p]).collect();
            let _ = writeln!(aus, "--   {}", v.join(" | "));
        }
        i += r * k;
    }
    aus
}

/// Form einer Zeile: Namen, Zahlen und Strings durch Platzhalter ersetzt, dazu die Werte.
/// Als Name gilt, was in `[...]` steht oder `_` oder eine Ziffer enthält.
fn form(z: &str) -> (String, Vec<String>) {
    let c: Vec<char> = z.chars().collect();
    let (mut f, mut w) = (String::new(), Vec::new());
    let mut i = 0;
    while i < c.len() {
        let x = c[i];
        let ende = |zu: char, i: usize| c[i + 1..].iter().position(|&y| y == zu).map(|p| i + 1 + p);
        if (x == '[' || x == '\'')
            && let Some(e) = ende(if x == '[' { ']' } else { '\'' }, i)
        {
            f.push(x);
            f.push('?');
            // Namen ohne Klammern, Strings mit Anführungszeichen
            let von = if x == '[' { i + 1 } else { i };
            let bis = if x == '[' { e } else { e + 1 };
            w.push(c[von..bis].iter().collect());
            i = e + 1;
        } else if x.is_alphanumeric() || x == '_' || x == '@' || x == '#' {
            let a = i;
            while i < c.len() && (c[i].is_alphanumeric() || matches!(c[i], '_' | '@' | '#')) {
                i += 1;
            }
            let t: String = c[a..i].iter().collect();
            if t.contains('_') || t.chars().any(|y| y.is_ascii_digit()) {
                f.push('?');
                w.push(t);
            } else {
                f.push_str(&t.to_uppercase());
            }
        } else {
            if !x.is_whitespace() {
                f.push(x);
            }
            i += 1;
        }
    }
    (f, w)
}

/// Was an einer Beschreibung auffällt, per Code geprüft.
#[derive(Debug, Clone, Serialize, serde::Deserialize, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Befund {
    /// Ein- und Ausgänge aus dem Code, die der Text nicht nennt.
    pub fehlend: Vec<String>,
    /// Namen in `Backticks`, die weder im Code noch in den Verweisen vorkommen.
    pub unbekannt: Vec<String>,
}

impl Befund {
    pub fn leer(&self) -> bool {
        self.fehlend.is_empty() && self.unbekannt.is_empty()
    }
}

/// Text gegen die Akte prüfen. Gilt auch für von Hand geänderte Texte.
pub fn befund(a: &Akte, text: &str) -> Befund {
    let gross = text.to_uppercase();
    let mut f = Befund::default();
    for b in a.mit_kuerzel() {
        if !enthaelt_wort(&gross, &b.name.to_uppercase()) && !f.fehlend.contains(&b.name) {
            f.fehlend.push(b.name.clone());
        }
    }
    let mut bekannt = a.code.to_uppercase();
    if let Some(o) = &a.original {
        bekannt.push(' ');
        bekannt.push_str(&o.to_uppercase());
    }
    for b in a.mit_kuerzel().chain(&a.aufrufer) {
        let _ = write!(bekannt, " {} {}", b.id.to_uppercase(), b.db.to_uppercase());
    }
    for (_, d) in &a.tabellen {
        bekannt.push(' ');
        bekannt.push_str(&d.to_uppercase());
    }
    let _ = write!(bekannt, " {} {}", a.id.to_uppercase(), a.db.to_uppercase());
    let bekannt = glatt(&bekannt);
    // Jedes zweite Stück zwischen Backticks ist ein Name
    let dicht = |t: &str| t.split_whitespace().collect::<String>();
    let bekannt_dicht = dicht(&bekannt);
    for n in text.lines().flat_map(|z| z.split('`').skip(1).step_by(2)) {
        let n = n.trim();
        if n.is_empty() {
            continue;
        }
        let g = glatt(&n.to_uppercase());
        // Ausdrücke auch mit anderem Leerraum
        let da = bekannt.contains(&g)
            || (g.contains([' ', '(', '=', '<', '>']) && bekannt_dicht.contains(&dicht(&g)))
            || g.split('.').all(|t| {
                !t.trim().is_empty() && enthaelt_wort(&bekannt, t.trim().trim_end_matches("()"))
            });
        if !da && !f.unbekannt.iter().any(|x| x == n) {
            f.unbekannt.push(n.to_owned());
        }
    }
    f
}

/// Ohne eckige Klammern, Leerraum vereinheitlicht.
fn glatt(t: &str) -> String {
    t.replace(['[', ']', '"'], "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// `wort` als ganzes Wort: `CITY` steckt nicht in `CITY_STAGING`.
fn enthaelt_wort(text: &str, wort: &str) -> bool {
    let rand =
        |c: Option<char>| c.is_none_or(|c| !(c.is_alphanumeric() || matches!(c, '_' | '$' | '#')));
    !wort.is_empty()
        && text.match_indices(wort).any(|(i, _)| {
            rand(text[..i].chars().next_back()) && rand(text[i + wort.len()..].chars().next())
        })
}

/// Fertige Beschreibung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fassung {
    /// Markdown.
    pub text: String,
    /// Das LLM hat nicht den ganzen Code gesehen.
    pub gekuerzt: bool,
}

/// Aufgabe: Beschreibung schreiben. Mit `alt` eine neue Fassung auf Grund der Abweichungen.
pub struct Erstellen<'a> {
    pub akte: &'a Akte,
    pub num_ctx: u32,
    /// Bisheriger Text und was daran nicht stimmt.
    pub alt: Option<(&'a str, &'a [Abweichung])>,
    /// Passende Abschnitte aus dem Wissen, leer wenn es keine gibt.
    pub wissen: &'a str,
}

impl Aufgabe for Erstellen<'_> {
    type Ergebnis = Fassung;

    fn system(&self) -> String {
        active().prompts.beschreibung_system.clone()
    }

    fn anfrage(&self, anteil: f64) -> String {
        self.eingabe(anteil).0
    }

    fn lies(&self, antwort: &str, anteil: f64) -> Gelesen<Fassung> {
        let v = match json_objekt(antwort) {
            Ok(v) => v,
            Err(e) => return Gelesen::Mangel(e, None),
        };
        self.lies_json(&v, anteil)
    }
}

impl Erstellen<'_> {
    /// Anfrage und ob der Code darin gekürzt ist.
    fn eingabe(&self, anteil: f64) -> (String, bool) {
        let a = self.akte;
        let alt = self.alt.map_or(String::new(), |(t, abw)| {
            let l: Vec<String> = abw
                .iter()
                .map(|x| format!("- {} Im Code: {}", x.beschreibung, x.code))
                .collect();
            format!(
                "\nEs gibt schon eine Beschreibung. Übernimm die Aussagen, die zum Code passen, möglichst wörtlich, auch Ergänzungen von Hand. Ändere nur, was nicht stimmt oder fehlt.\n<<<\n{t}\n>>>\nBekannte Abweichungen:\n{}\n",
                l.join("\n")
            )
        });
        let alt = if self.wissen.is_empty() {
            alt
        } else {
            format!(
                "\nNotizen aus dem Projekt, sie können helfen, Namen und Begriffe zu verstehen. Was nicht zu diesem Objekt gehört, lass weg. Der Code hat immer recht.\n<<<\n{}\n>>>\n{alt}",
                self.wissen
            )
        };
        let p = &active().prompts;
        let verweise = a.verweise_text();
        let fest = [
            p.beschreibung_system.as_str(),
            &p.beschreibung_erstellen,
            &verweise,
            &alt,
        ]
        .iter()
        .map(|t| t.chars().count())
        .sum();
        let (code, tabellen, gekuerzt) = a.passend(platz(self.num_ctx, fest, anteil));
        let text = fill(
            &p.beschreibung_erstellen,
            &[
                ("art", &a.art),
                ("name", &a.name),
                ("db", &a.db),
                ("verweise", &verweise),
                ("tabellen", &tabellen),
                ("code", &code),
                ("zusatz", &alt),
            ],
        );
        (text, gekuerzt)
    }

    fn lies_json(&self, v: &Value, anteil: f64) -> Gelesen<Fassung> {
        let v = v.clone();
        if satz(&v["zweck"]).is_empty() {
            return Gelesen::Mangel("\"zweck\" fehlt.".into(), None);
        }
        let mut mangel = Vec::new();
        let ohne: Vec<&str> = self
            .akte
            .mit_kuerzel()
            .filter(|b| satz(&v["verweise"][&b.kuerzel]["text"]).is_empty())
            .map(|b| b.kuerzel.as_str())
            .collect();
        if !ohne.is_empty() {
            mangel.push(format!("Unter \"verweise\" fehlt: {}.", ohne.join(", ")));
        }
        let fehlt: Vec<String> = self
            .akte
            .beides()
            .iter()
            .filter(|b| beides_text(&v, b).is_empty())
            .map(|b| format!("\"{}\"", b.name))
            .collect();
        if !fehlt.is_empty() {
            mangel.push(format!("Unter \"beides\" fehlt: {}.", fehlt.join(", ")));
        }
        let text = markdown(self.akte, &v);
        let b = befund(self.akte, &text);
        if ohne_umlaute(&text) {
            mangel.push("Schreib ä, ö und ü, nicht ae, oe und ue.".into());
        }
        if !b.unbekannt.is_empty() {
            mangel.push(format!(
                "Diese Namen in Backticks gibt es weder im Code noch in den Tabellen: {}.",
                b.unbekannt.join(", ")
            ));
        }
        let f = Fassung {
            text,
            gekuerzt: self.eingabe(anteil).1,
        };
        if mangel.is_empty() {
            Gelesen::Gut(f)
        } else {
            Gelesen::Mangel(mangel.join(" "), Some(f))
        }
    }
}

/// Was an der Beschreibung nicht zum Code passt.
#[derive(Debug, Clone, Serialize, serde::Deserialize, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Abweichung {
    pub beschreibung: String,
    pub code: String,
}

/// Aufgabe: stimmt die Beschreibung noch? Leere Liste heisst ja.
pub struct Pruefen<'a> {
    pub akte: &'a Akte,
    pub num_ctx: u32,
    pub text: &'a str,
}

impl Aufgabe for Pruefen<'_> {
    type Ergebnis = Vec<Abweichung>;

    fn system(&self) -> String {
        active().prompts.beschreibung_system.clone()
    }

    fn anfrage(&self, anteil: f64) -> String {
        let a = self.akte;
        let p = &active().prompts;
        let verweise = a.verweise_text();
        let fest = [
            p.beschreibung_system.as_str(),
            &p.beschreibung_pruefen,
            &verweise,
            self.text,
        ]
        .iter()
        .map(|t| t.chars().count())
        .sum();
        let (code, tabellen, _) = a.passend(platz(self.num_ctx, fest, anteil));
        fill(
            &p.beschreibung_pruefen,
            &[
                ("art", &a.art),
                ("name", &a.name),
                ("db", &a.db),
                ("verweise", &verweise),
                ("tabellen", &tabellen),
                ("code", &code),
                ("beschreibung", self.text),
            ],
        )
    }

    fn lies(&self, antwort: &str, _: f64) -> Gelesen<Vec<Abweichung>> {
        let v = match json_objekt(antwort) {
            Ok(v) => v,
            Err(e) => return Gelesen::Mangel(e, None),
        };
        let Some(l) = v["abweichungen"].as_array() else {
            return Gelesen::Mangel("\"abweichungen\" fehlt.".into(), None);
        };
        Gelesen::Gut(
            l.iter()
                .map(|x| Abweichung {
                    beschreibung: ohne_kuerzel(self.akte, &satz(&x["beschreibung"])),
                    code: ohne_kuerzel(self.akte, &satz(&x["code"])),
                })
                .filter(|x| !x.beschreibung.is_empty() || !x.code.is_empty())
                .collect(),
        )
    }
}

/// Text aus der Antwort: eine Zeile, nie ß, Backticks immer paarweise.
fn satz(v: &Value) -> String {
    let mut t = v
        .as_str()
        .unwrap_or_default()
        .replace('ß', "ss")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if t.matches('`').count() % 2 == 1
        && let Some(i) = t.rfind('`')
    {
        t.remove(i);
    }
    t
}

/// Kürzel durch den Namen ersetzen: `E1` ist nur für die Antwort da. Steht der Name schon
/// davor, fällt das Kürzel weg: «`City` (E1)».
fn ohne_kuerzel(a: &Akte, text: &str) -> String {
    let mut t = String::new();
    let mut rest = text;
    // Klammern, die nur Kürzel enthalten
    while let Some(i) = rest.find('(') {
        let Some(j) = rest[i..].find(')') else { break };
        let innen = &rest[i + 1..i + j];
        let nur = !innen.is_empty()
            && innen
                .split(['/', ',', ' '])
                .all(|x| x.is_empty() || x == "und" || a.mit_kuerzel().any(|b| b.kuerzel == x));
        if nur {
            t.push_str(rest[..i].trim_end());
        } else {
            t.push_str(&rest[..i + j + 1]);
        }
        rest = &rest[i + j + 1..];
    }
    t.push_str(rest);
    let mut out = String::new();
    let mut wort = String::new();
    // Nur ausserhalb von Backticks: `E1` kann im Code ein Alias sein
    let mut im_namen = false;
    for c in t.chars().chain(['\0']) {
        if c.is_alphanumeric() || c == '_' {
            wort.push(c);
            continue;
        }
        match a.mit_kuerzel().find(|b| !im_namen && b.kuerzel == wort) {
            Some(b) => {
                let _ = write!(out, "`{}`", b.name);
            }
            None => out.push_str(&wort),
        }
        wort.clear();
        if c == '`' {
            im_namen = !im_namen;
        }
        if c != '\0' {
            out.push(c);
        }
    }
    out
}

fn art_text(art: &str) -> &str {
    if art == "Paket" { "SSIS-Paket" } else { art }
}

fn beides_text(v: &Value, b: &Bezug) -> String {
    v["beides"]
        .as_object()
        .and_then(|m| {
            m.iter().find(|(k, _)| {
                glatt(&k.replace('`', ""))
                    .rsplit('.')
                    .next()
                    .is_some_and(|k| k.eq_ignore_ascii_case(&b.name))
            })
        })
        .map(|(_, t)| satz(t))
        .unwrap_or_default()
}

/// Höchstens so viele Aufrufer mit Namen.
const MAX_AUFRUFER: usize = 15;

fn markdown(a: &Akte, v: &Value) -> String {
    let satz = |v: &Value| ohne_kuerzel(a, &satz(v));
    let mut t = format!("**Zweck**\n{}\n", satz(&v["zweck"]));
    let punkte = |x: &Value| -> Vec<String> {
        x.as_array()
            .into_iter()
            .flatten()
            .map(satz)
            .filter(|s| !s.is_empty())
            .collect()
    };
    let ablauf = punkte(&v["ablauf"]);
    if !ablauf.is_empty() && a.art != "Tabelle" {
        t.push_str("\n**Ablauf**\n");
        for (n, s) in ablauf.iter().enumerate() {
            let _ = writeln!(t, "{}. {s}", n + 1);
        }
    }
    let ergebnis = satz(&v["ergebnis"]);
    if !ergebnis.is_empty() && matches!(a.art.as_str(), "View" | "Function") {
        let _ = write!(t, "\n**Ergebnis**\n{ergebnis}\n");
    }
    let tabelle = a.art == "Tabelle";
    for (titel, l) in [
        (
            if tabelle {
                "Geladen durch"
            } else {
                "Eingänge"
            },
            &a.eingaenge,
        ),
        ("Ausgänge", &a.ausgaenge),
        ("Ruft auf", &a.aufrufe),
    ] {
        if l.is_empty() {
            continue;
        }
        let _ = write!(t, "\n**{titel}**\n");
        for b in l {
            let x = &v["verweise"][&b.kuerzel];
            let rolle = match satz(&x["rolle"]).to_lowercase().as_str() {
                _ if tabelle || b.kuerzel.starts_with('R') => "",
                "fachlich" => ", fachliche Daten",
                "ladesteuerung" => ", Ladesteuerung",
                "referenz" => ", Referenz",
                _ => "",
            };
            let erklaerung = satz(&x["text"]);
            let _ = writeln!(
                t,
                "- `{}` ({}, {}{rolle}{}): {}",
                b.name,
                art_text(&b.art),
                b.db,
                if b.fehlt { ", fehlt im Zip" } else { "" },
                if erklaerung.is_empty() {
                    "keine Erklärung vom LLM"
                } else {
                    &erklaerung
                }
            );
        }
        if titel == "Eingänge" {
            let z = satz(&v["zusammenhang"]);
            if !z.is_empty() {
                let _ = write!(t, "\n**Wie die Eingänge zusammenhängen**\n{z}\n");
            }
        }
    }
    let beides = a.beides();
    if !beides.is_empty() {
        t.push_str("\n**Eingang und Ausgang zugleich**\n");
        for b in beides {
            let e = ohne_kuerzel(a, &beides_text(v, b));
            let _ = writeln!(
                t,
                "- `{}`: {}",
                b.name,
                if e.is_empty() {
                    "wird gelesen und geschrieben."
                } else {
                    &e
                }
            );
        }
    }
    // Fakten aus der Lineage, ohne LLM
    let _ = write!(
        t,
        "\n**{}**\n",
        match a.art.as_str() {
            "Tabelle" | "View" => "Gelesen von",
            "Function" => "Benutzt von",
            _ => "Aufgerufen von",
        }
    );
    if a.aufrufer.is_empty() {
        t.push_str("Im Zip von keinem Objekt.\n");
    }
    for b in a.aufrufer.iter().take(MAX_AUFRUFER) {
        let _ = writeln!(t, "- `{}` ({}, {})", b.name, art_text(&b.art), b.db);
    }
    if a.aufrufer.len() > MAX_AUFRUFER {
        let _ = writeln!(t, "- und {} weitere", a.aufrufer.len() - MAX_AUFRUFER);
    }
    let mut unsicher = punkte(&v["unsicher"]);
    if a.dynamisch {
        unsicher.push("Das Objekt enthält dynamisches SQL. Ein- und Ausgänge darin fehlen.".into());
    }
    if !unsicher.is_empty() {
        t.push_str("\n**Unsicher**\n");
        for s in unsicher {
            let _ = writeln!(t, "- {s}");
        }
    }
    t
}

/// Titel, die mAIgrate selbst schreibt.
const TITEL: [&str; 13] = [
    "Zweck",
    "Ablauf",
    "Ergebnis",
    "Eingänge",
    "Geladen durch",
    "Wie die Eingänge zusammenhängen",
    "Ausgänge",
    "Ruft auf",
    "Eingang und Ausgang zugleich",
    "Gelesen von",
    "Benutzt von",
    "Aufgerufen von",
    "Unsicher",
];

/// Abschnitte mit eigenem Titel, von Hand ergänzt. Sie kommen unverändert in eine neue Fassung.
pub fn eigene_abschnitte(text: &str) -> String {
    let mut t = String::new();
    let mut eigen = false;
    for z in text.lines() {
        let titel = z
            .trim()
            .strip_prefix("**")
            .and_then(|x| x.strip_suffix("**"))
            .filter(|x| !x.contains("**"));
        if let Some(x) = titel {
            eigen = !TITEL.contains(&x.trim());
            if eigen {
                t.push('\n');
            }
        }
        if eigen {
            t.push_str(z);
            t.push('\n');
        }
    }
    t
}

/// Kurze Liste für Meldungen: gleiche Namen nur einmal, sortiert.
pub fn namen(l: &[Bezug]) -> Vec<String> {
    l.iter()
        .map(|b| (b.name.clone(), ()))
        .collect::<BTreeMap<_, _>>()
        .into_keys()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aufgabe::{loese, tests::Fest};
    use crate::source::{Source, SourceFile};

    const SQL: &str = "USE DW;\nGO\nCREATE TABLE dbo.KUNDE (ID int, BIS date);\nGO\n\
        CREATE TABLE dbo.KUNDE_STG (ID int);\nGO\n\
        CREATE PROCEDURE dbo.LADE_KUNDE AS\n-- schliesst alte Zeilen\n\
        UPDATE k SET BIS = GETDATE() FROM dbo.KUNDE AS k JOIN dbo.KUNDE_STG AS s ON s.ID = k.ID;\n\
        INSERT INTO dbo.KUNDE (ID) SELECT ID FROM dbo.KUNDE_STG;\nGO\n\
        CREATE PROCEDURE dbo.ALLES AS EXEC dbo.LADE_KUNDE;\nGO\n";

    fn akte(sql: &str) -> Akte {
        struct S(String);
        impl Source for S {
            fn lies(&self, _: fn(&str) -> bool) -> anyhow::Result<Vec<SourceFile>> {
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
        let s = S(sql.into());
        let tr = crate::pipeline::translate(&s, &crate::Config::default()).unwrap();
        let h = crate::herkunft::herkunft(&tr, &s.files().unwrap(), &[]);
        Akte::neu(&h, "DW.DBO.LADE_KUNDE").unwrap()
    }

    const ANTWORT: &str = r#"{"zweck":"Lädt Kunden.","ablauf":["Alte Zeilen schliessen","Neue einfügen"],
        "zusammenhang":"Verbunden über `ID`.","verweise":{
        "E1":{"rolle":"fachlich","text":"Sucht gleiche `ID`."},"E2":{"rolle":"fachlich","text":"Neue Zeilen."},
        "A1":{"rolle":"fachlich","text":"Setzt `BIS` und fügt Zeilen ein, heißt historisiert."}},
        "beides":{"KUNDE":"Zuerst gelesen, dann geschrieben."},"unsicher":[]}"#;

    #[test]
    fn akte_aus_lineage() {
        let a = akte(SQL);
        assert_eq!(namen(&a.eingaenge), ["KUNDE", "KUNDE_STG"]);
        assert_eq!(namen(&a.ausgaenge), ["KUNDE"]);
        assert_eq!(namen(&a.aufrufer), ["ALLES"]);
        // Kommentar und Leerraum ändern die Prüfsumme nicht, ein Filter schon
        let b = akte(&SQL.replace("-- schliesst alte Zeilen\n", "\n\n  "));
        assert_eq!(a.summen(), b.summen());
        let c = akte(&SQL.replace("s.ID = k.ID", "s.ID = k.ID AND k.BIS IS NULL"));
        assert_ne!(a.summen().code, c.summen().code);
        assert_eq!(a.summen().verweise, c.summen().verweise);
        let d = akte(&SQL.replace("EXEC dbo.LADE_KUNDE", "SELECT 1"));
        assert_eq!(a.summen().code, d.summen().code);
        assert_ne!(a.summen().verweise, d.summen().verweise);
    }

    #[test]
    fn beschreibung_schreiben() {
        let a = akte(SQL);
        let auf = Erstellen {
            akte: &a,
            num_ctx: 32768,
            alt: None,
            wissen: "",
        };
        assert!(auf.anfrage(1.0).contains("E2: Tabelle `KUNDE_STG`"));
        // Kommentare des Autors sieht das LLM, in die Prüfsumme gehen sie nicht ein
        assert!(auf.anfrage(1.0).contains("schliesst alte Zeilen"));
        assert!(auf.anfrage(1.0).contains("sicher): `ALLES`"));
        // Erste Antwort ohne A1 und mit erfundener Spalte: zweiter Versuch
        let schlecht = ANTWORT
            .replace("\"A1\"", "\"A9\"")
            .replace("`BIS`", "`VON`");
        let mut f = Fest(vec![schlecht, ANTWORT.into()], vec![]);
        let (t, n) = loese(&mut f, &auf, 2).unwrap();
        assert_eq!(n, 2);
        assert!(f.1[1].contains("fehlt: A1"), "{}", f.1[1]);
        assert!(!t.gekuerzt);
        assert!(
            t.text
                .contains("- `KUNDE` (Tabelle, DW, fachliche Daten): Setzt `BIS`")
        );
        assert!(
            t.text.contains("heisst") && t.text.contains("**Aufgerufen von**\n- `ALLES`"),
            "{}",
            t.text
        );
        assert!(befund(&a, &t.text).leer());
    }

    #[test]
    fn kuerzel_werden_namen() {
        let a = akte(SQL);
        assert_eq!(
            ohne_kuerzel(
                &a,
                "`KUNDE` (E1/A1) wird aus E2 geladen, `E2` und E22 nicht (siehe E1)."
            ),
            "`KUNDE` wird aus `KUNDE_STG` geladen, `E2` und E22 nicht (siehe `KUNDE`)."
        );
    }

    #[test]
    fn lange_definition_mit_genannten_spalten() {
        let viele: Vec<String> = (0..200).map(|i| format!("[S{i}] decimal(5, 2)")).collect();
        let ddl = format!("CREATE TABLE dbo.T (\n{}\n) ON [X]", viele.join(",\n"));
        let k = kurz_ddl(&ddl, "SELECT t.S7, [S199] FROM dbo.T AS t");
        assert!(
            k.contains("[S7] decimal(5, 2)") && k.contains("[S199]"),
            "{k}"
        );
        assert!(k.contains("198 weitere") && !k.contains("[S70]"), "{k}");
    }

    #[test]
    fn eigene_abschnitte_bleiben() {
        let t = "**Zweck**\nA\n\n**Notiz**\nB\nC\n**Unsicher**\n- D\n";
        assert_eq!(eigene_abschnitte(t), "\n**Notiz**\nB\nC\n");
        // Alle Titel der eigenen Ausgabe sind bekannt
        let a = akte(SQL);
        let v: Value = serde_json::from_str(ANTWORT).unwrap();
        assert_eq!(eigene_abschnitte(&markdown(&a, &v)), "");
    }

    #[test]
    fn umlaute_und_auszug() {
        assert!(ohne_umlaute("Wird ueber den Schluessel geladen."));
        assert!(!ohne_umlaute("Wird über `KDUEBERSICHT` geladen."));
        let a = auszug("A\nB\nINSERT INTO KUNDE (X)\nSELECT 1\n", "Kunde");
        assert_eq!(a, "B\nINSERT INTO KUNDE (X)\nSELECT 1\n…\n");
    }

    #[test]
    fn befund_im_text() {
        let a = akte(SQL);
        let b = befund(
            &a,
            "Liest `dbo.KUNDE_STG` mit `k.ID` und `UMSATZ`, `GETDATE()`.",
        );
        assert_eq!(b.fehlend, ["KUNDE"]);
        assert_eq!(satz(&Value::from("a `B` c `D")), "a `B` c D");
        let c = befund(&a, "`KUNDE` offen: `KUNDE_STG\n`s.ID=k.ID` in `KUNDE`.");
        assert!(c.leer(), "{c:?}");
        assert_eq!(b.unbekannt, ["UMSATZ"]);
    }

    #[test]
    fn pruefen() {
        let a = akte(SQL);
        let p = Pruefen {
            akte: &a,
            num_ctx: 32768,
            text: "Lädt Kunden.",
        };
        let mut f = Fest(vec!["{\"abweichungen\":[]}".into()], vec![]);
        assert!(loese(&mut f, &p, 2).unwrap().0.is_empty());
        let mut f = Fest(
            vec!["{\"abweichungen\":[{\"beschreibung\":\"b\",\"code\":\"c\"}]}".into()],
            vec![],
        );
        assert_eq!(loese(&mut f, &p, 2).unwrap().0.len(), 1);
    }

    #[test]
    fn langer_code_wird_gekuerzt() {
        let mut a = akte(SQL);
        a.original = None;
        a.code = format!("{}\n{}", a.code, "SELECT 1;\n".repeat(2000));
        let (c, _, g) = a.passend(5000);
        assert!(g && c.contains("gekürzt") && c.chars().count() < 5100);
    }

    #[test]
    fn gleich_gebaute_zeilen_werden_verdichtet() {
        let mut c = String::from("-- Kopf\nALTER TABLE [dbo].[A_T] WITH NOCHECK ADD\n");
        for n in 0..50 {
            let _ = write!(
                c,
                ",CONSTRAINT [FK{n:04}_A_T]\nFOREIGN KEY([COL_{n}])\nREFERENCES [dbo].[RT_{n}] ([REF_{n}])\n---\n"
            );
        }
        c.push_str("SELECT 1;\n");
        let v = verdichte(&c, false);
        assert!(verdichte(&c, true).contains("-- Kopf"));
        assert!(
            v.contains("48 weitere Wiederholungen")
                && v.contains("RT_49")
                && v.contains("SELECT 1")
        );
        assert!(!v.contains("-- Kopf") && !v.contains("[dbo].[A_T] |"));
        assert!(v.len() * 3 < c.len() * 2, "{v}");
        // Kurzer Code bleibt, wie er ist
        assert_eq!(verdichte("SELECT a\nFROM b", true), "SELECT a\nFROM b\n");
    }

    #[test]
    fn prompt_passt_in_den_kontext() {
        // So lang wie die längste Procedure im Testbestand (U35)
        let mut a = akte(SQL);
        a.original = None;
        // Jede Zeile anders gebaut, damit nichts verdichtet wird
        a.code = (0..1500u32)
            .map(|n| {
                let w: Vec<&str> = (0..11)
                    .map(|b| if n >> b & 1 == 1 { "X" } else { "Y" })
                    .collect();
                format!("UPDATE dbo.KUNDE SET BIS = NULL WHERE {};\n", w.join(" "))
            })
            .collect();
        let auf = Erstellen {
            akte: &a,
            num_ctx: 32768,
            alt: None,
            wissen: "",
        };
        for anteil in [1.0, 0.5] {
            let (t, g) = auf.eingabe(anteil);
            let system = active().prompts.beschreibung_system.chars().count();
            let tokens = (t.chars().count() + system) as f64 / ZEICHEN_JE_TOKEN;
            assert!(g && tokens + ANTWORT_TOKENS as f64 <= 32768.0, "{tokens}");
        }
        assert!(auf.eingabe(0.5).0.len() < auf.eingabe(1.0).0.len());
    }
}
