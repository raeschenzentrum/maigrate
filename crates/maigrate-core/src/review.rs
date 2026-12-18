//! Fachliche Prüfung von Views und Procedures, die das LLM geschrieben hat (U14).
//!
//! Teradata prüft beim Anlegen nur Syntax und Namen. Ob das LLM die Logik behalten hat,
//! sieht Teradata nicht. Darum vergleicht mAIgrate die LLM-Fassung mit der Fassung nach
//! den Regeln. Die Regel-Fassung hat schon die Zielnamen und ist bis auf die Stellen,
//! die das LLM ändern musste, eine treue Übersetzung der Quelle.
//!
//! Verglichen wird ohne Daten, nur der Code:
//! - Spalten der View (Namen und Reihenfolge)
//! - verwendete Objekte (`DB.NAME` in den Zieldatenbanken)
//! - Text-Literale und Zahlen (ausser in Funktionen, die das LLM umschreiben muss)
//! - Bausteine der Abfrage: Joins je Art, `WHERE`, `GROUP BY`, `HAVING`, `UNION`/`UNION ALL`,
//!   `EXCEPT`/`INTERSECT`, `DISTINCT`, `EXISTS`
//!
//! Ein Befund heisst «prüfen», nicht «falsch». Die View ist eingespielt und läuft.

use std::collections::{BTreeMap, HashSet};

use crate::lexer::{TokKind, Token, lex};

/// Funktionen, deren Zahlen-Argumente das LLM umschreiben darf (Stile, Datumsteile).
const REWRITTEN: [&str; 10] = [
    "CONVERT",
    "TRY_CONVERT",
    "DATEADD",
    "DATEDIFF",
    "DATEPART",
    "DATENAME",
    "STR",
    "FORMAT",
    "CHAR",
    "NCHAR",
];

fn tokens(sql: &str) -> Vec<Token> {
    lex(sql).into_iter().flat_map(|b| b.tokens).collect()
}

fn up(t: &Token) -> String {
    t.text.to_uppercase()
}

/// Spaltennamen der äusseren Abfrage. `None`, wenn nicht sicher bestimmbar (z. B. `*`).
fn columns(t: &[Token]) -> Option<Vec<String>> {
    // Spaltenliste im Kopf: REPLACE VIEW x (a, b) AS
    let as_pos = t.iter().position(|x| x.is_kw("AS"))?;
    if let Some(open) = t[..as_pos].iter().position(|x| x.is_sym('(')) {
        let names: Vec<String> = t[open + 1..as_pos]
            .iter()
            .filter(|x| x.is_name())
            .map(up)
            .collect();
        if !names.is_empty() {
            return Some(names);
        }
    }
    // erstes SELECT auf Tiefe 0 nach einem allfälligen WITH … AS (…)
    let mut d = 0;
    let mut sel = None;
    for (i, x) in t.iter().enumerate().skip(as_pos + 1) {
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        } else if d == 0 && x.is_kw("SELECT") {
            sel = Some(i);
            break;
        }
    }
    let sel = sel?;
    let mut items: Vec<Vec<&Token>> = vec![vec![]];
    let mut d = 0;
    for x in &t[sel + 1..] {
        if d == 0 && (x.is_kw("FROM") || x.is_sym(';')) {
            break;
        }
        if x.is_sym('(') {
            d += 1;
        } else if x.is_sym(')') {
            d -= 1;
        }
        if d == 0 && x.is_sym(',') {
            items.push(vec![]);
        } else {
            items.last_mut().unwrap().push(x);
        }
    }
    let mut out = Vec::new();
    for it in items {
        // TOP n, DISTINCT am Anfang weglassen
        let mut it: &[&Token] = &it;
        while let Some(f) = it.first() {
            if f.is_kw("DISTINCT") || f.is_kw("ALL") {
                it = &it[1..];
            } else if f.is_kw("TOP") {
                it = &it[2.min(it.len())..];
                if it.first().is_some_and(|x| x.is_kw("PERCENT")) {
                    it = &it[1..];
                }
            } else {
                break;
            }
        }
        let last = it.last()?;
        if last.is_sym('*') {
            return None;
        }
        let n = it.len();
        // `… AS name`, `a.b`, `name` oder `ausdruck name` (Alias ohne AS)
        let plain = it.iter().enumerate().all(|(k, x)| {
            if k % 2 == 0 {
                x.is_name()
            } else {
                x.is_sym('.')
            }
        });
        let alias = n >= 2
            && (it[n - 2].is_kw("AS")
                || (!last.is_kw("END")
                    && (it[n - 2].kind != TokKind::Sym || it[n - 2].is_sym(')'))));
        if !(last.is_name() && (plain || alias)) {
            return None;
        }
        let name = up(last);
        out.push(name);
    }
    Some(out)
}

/// `DB.NAME` mit DB aus den Zieldatenbanken.
fn objects(t: &[Token], dbs: &HashSet<String>) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for i in 0..t.len().saturating_sub(2) {
        if t[i].is_name()
            && t[i + 1].is_sym('.')
            && t[i + 2].is_name()
            && dbs.contains(&up(&t[i]))
            && !(i > 0 && t[i - 1].is_sym('.'))
        {
            *m.entry(format!("{}.{}", up(&t[i]), up(&t[i + 2])))
                .or_default() += 1;
        }
    }
    m
}

/// Text-Literale und Zahlen; Zahlen in umzuschreibenden Funktionen zählen nicht.
fn literals(t: &[Token]) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    // Tiefe, ab der eine umzuschreibende Funktion offen ist
    let mut d = 0usize;
    let mut skip_from: Vec<usize> = Vec::new();
    for (i, x) in t.iter().enumerate() {
        if x.is_sym('(') {
            d += 1;
            if i > 0 && REWRITTEN.iter().any(|f| t[i - 1].is_kw(f)) {
                skip_from.push(d);
            }
        } else if x.is_sym(')') {
            if skip_from.last() == Some(&d) {
                skip_from.pop();
            }
            d = d.saturating_sub(1);
        } else if x.kind == TokKind::Str {
            *m.entry(format!("'{}'", x.text)).or_default() += 1;
        } else if x.kind == TokKind::Num && skip_from.is_empty() && x.text != "1.000000" {
            // Zahl normalisieren: 1.50 = 1.5
            let n = x
                .text
                .parse::<f64>()
                .map(|f| f.to_string())
                .unwrap_or(x.text.clone());
            *m.entry(n).or_default() += 1;
        }
    }
    m
}

/// Bausteine der Abfrage mit Anzahl.
fn shape(t: &[Token]) -> BTreeMap<&'static str, usize> {
    let mut m: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut add = |k: &'static str| *m.entry(k).or_default() += 1;
    for (i, x) in t.iter().enumerate() {
        let next = |k: &str| t.get(i + 1).is_some_and(|n| n.is_kw(k));
        if x.is_kw("JOIN") {
            let prev = |k: &str| {
                (i >= 1 && t[i - 1].is_kw(k))
                    || (i >= 2 && t[i - 2].is_kw(k) && t[i - 1].is_kw("OUTER"))
            };
            add(if prev("LEFT") {
                "LEFT JOIN"
            } else if prev("RIGHT") {
                "RIGHT JOIN"
            } else if prev("FULL") {
                "FULL JOIN"
            } else if prev("CROSS") {
                "CROSS JOIN"
            } else {
                "INNER JOIN"
            });
        } else if x.is_kw("APPLY") {
            add("APPLY");
        } else if x.is_kw("WHERE") {
            add("WHERE");
        } else if x.is_kw("GROUP") && next("BY") {
            add("GROUP BY");
        } else if x.is_kw("HAVING") {
            add("HAVING");
        } else if x.is_kw("UNION") {
            add(if next("ALL") { "UNION ALL" } else { "UNION" });
        } else if x.is_kw("EXCEPT") || x.is_kw("MINUS") {
            add("EXCEPT");
        } else if x.is_kw("INTERSECT") {
            add("INTERSECT");
        } else if x.is_kw("DISTINCT") {
            add("DISTINCT");
        } else if x.is_kw("EXISTS") {
            add("EXISTS");
        }
    }
    m
}

fn diff_counts<K: Ord + std::fmt::Display + Clone>(
    what: &str,
    a: &BTreeMap<K, usize>,
    b: &BTreeMap<K, usize>,
    only_missing: bool,
    out: &mut Vec<String>,
) {
    for (k, &n) in a {
        let m = b.get(k).copied().unwrap_or(0);
        if m < n {
            out.push(if m == 0 {
                format!("{what} {k} fehlt")
            } else {
                format!("{what} {k}: {m}× statt {n}×")
            });
        }
    }
    if only_missing {
        return;
    }
    for (k, &m) in b {
        if !a.contains_key(k) {
            out.push(format!("{what} {k} ist neu ({m}×)"));
        } else if m > a[k] {
            out.push(format!("{what} {k}: {m}× statt {}×", a[k]));
        }
    }
}

/// Vergleicht die LLM-Fassung mit der Regel-Fassung. `dbs`: Zieldatenbanken (gross).
/// Leer heisst: nichts aufgefallen.
/// `view`: Spalten vergleichen (bei Procedures nicht).
pub fn compare(rule_sql: &str, llm_sql: &str, dbs: &HashSet<String>, view: bool) -> Vec<String> {
    let (a, b) = (tokens(rule_sql), tokens(llm_sql));
    let mut out = Vec::new();
    if view && let (Some(ca), Some(cb)) = (columns(&a), columns(&b)) {
        if ca.len() != cb.len() {
            out.push(format!("Spalten: {} statt {}", cb.len(), ca.len()));
        } else {
            for (i, (x, y)) in ca.iter().zip(&cb).enumerate() {
                if x != y {
                    out.push(format!("Spalte {}: {y} statt {x}", i + 1));
                }
            }
        }
    }
    diff_counts(
        "Objekt",
        &objects(&a, dbs),
        &objects(&b, dbs),
        false,
        &mut out,
    );
    diff_counts("Literal", &literals(&a), &literals(&b), true, &mut out);
    diff_counts("Baustein", &shape(&a), &shape(&b), false, &mut out);
    out
}

/// Antwort des LLM auf die Prüf-Frage: Zeilen `ABWEICHUNG: …` sind Befunde.
pub fn parse_llm_review(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim().trim_start_matches(['-', '*', ' ']);
            let u = l.to_uppercase();
            ["ABWEICHUNG:", "DIFFERENCE:"]
                .iter()
                .find(|p| u.starts_with(*p))
                .map(|p| format!("LLM: {}", l[p.len()..].trim()))
        })
        .filter(|s| s.len() > 5)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dbs() -> HashSet<String> {
        ["MG_A", "MG_B"].iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn gleich_ohne_befund() {
        let r = "REPLACE VIEW MG_A.V AS SELECT a.K, a.S + 'x' AS T FROM MG_A.T a LEFT JOIN MG_B.U u ON u.K = a.K WHERE a.N > 5";
        let l = "REPLACE VIEW MG_A.V AS SELECT a.K, a.S || 'x' AS T FROM MG_A.T a LEFT OUTER JOIN MG_B.U u ON u.K = a.K WHERE a.N > 5";
        assert!(
            compare(r, l, &dbs(), true).is_empty(),
            "{:?}",
            compare(r, l, &dbs(), true)
        );
    }

    #[test]
    fn spalten_ohne_alias() {
        let t = tokens("REPLACE VIEW MG_A.V AS SELECT a.K, a.X + a.Y, COUNT(*) n FROM MG_A.T a");
        assert_eq!(columns(&t), None);
        let t = tokens(
            "REPLACE VIEW MG_A.V AS SELECT TOP 5 a.K, a.X + a.Y AS S, COUNT(*) n FROM MG_A.T a",
        );
        assert_eq!(columns(&t), Some(vec!["K".into(), "S".into(), "N".into()]));
    }

    #[test]
    fn befunde() {
        let r = "REPLACE VIEW MG_A.V AS SELECT a.K, CONVERT(varchar(10), a.D, 104) AS D FROM MG_A.T a \
                 LEFT JOIN MG_B.U u ON u.K = a.K WHERE a.N > 5 AND a.S = 'A' UNION ALL SELECT 1, 'x' FROM MG_A.T";
        let l = "REPLACE VIEW MG_A.V AS SELECT a.K, TO_CHAR(a.D, 'DD.MM.YYYY') AS Datum FROM MG_A.T a \
                 INNER JOIN MG_B.U u ON u.K = a.K WHERE a.N > 5 UNION SELECT 1, 'x' FROM MG_A.T";
        let b = compare(r, l, &dbs(), true);
        assert!(b.contains(&"Spalte 2: DATUM statt D".to_string()), "{b:?}");
        assert!(b.contains(&"Literal 'A' fehlt".to_string()), "{b:?}");
        assert!(b.contains(&"Baustein LEFT JOIN fehlt".to_string()), "{b:?}");
        assert!(
            b.contains(&"Baustein INNER JOIN ist neu (1×)".to_string()),
            "{b:?}"
        );
        assert!(b.contains(&"Baustein UNION ALL fehlt".to_string()), "{b:?}");
        // 104 ist Stil von CONVERT: kein Befund
        assert!(!b.iter().any(|x| x.contains("104")), "{b:?}");
    }

    #[test]
    fn llm_antwort() {
        let b = parse_llm_review("GLEICH\n");
        assert!(b.is_empty());
        let b = parse_llm_review(
            "- ABWEICHUNG: LEFT JOIN wurde INNER JOIN\nABWEICHUNG: Filter auf S fehlt",
        );
        assert_eq!(
            b,
            ["LLM: LEFT JOIN wurde INNER JOIN", "LLM: Filter auf S fehlt"]
        );
    }
}
