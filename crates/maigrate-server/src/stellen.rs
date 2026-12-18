//! Code zu einer Rückfrage (U9, U16): alle Stellen, an denen ein fehlendes Objekt gebraucht
//! wird, als Ausschnitt MS SQL neben Teradata.
//!
//! Die MS-SQL-Seite ist genau: die Zeilen mit dem Aufruf oder dem Namen. Die Teradata-Seite
//! ist nur ungefähr. mAIgrate schreibt das Objekt neu, und ein weggelassener Aufruf hinterlässt
//! keine Spur. Die Stelle wird darum über die Anweisungen davor gesucht: Die Teradata-Zeile, die
//! mit den Namen der Zeilen davor am besten übereinstimmt, ist der Anker. Bis zu ihrem `;` gilt
//! die Anweisung davor, dahinter läge der Aufruf. Wo nichts passt, gibt es keine Markierung.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde_json::{Value, json};

/// Zeilen vor und nach der Stelle im Ausschnitt.
const RAND: usize = 5;
/// Zeilen vor der Stelle, deren Namen den Anker in Teradata bestimmen.
const KONTEXT: usize = 12;

const KW: &[&str] = &[
    "SELECT",
    "FROM",
    "WHERE",
    "AND",
    "INSERT",
    "INTO",
    "UPDATE",
    "SET",
    "DELETE",
    "BEGIN",
    "END",
    "ELSE",
    "JOIN",
    "LEFT",
    "INNER",
    "OUTER",
    "NULL",
    "NOT",
    "EXEC",
    "EXECUTE",
    "RETURN",
    "DECLARE",
    "CALL",
    "THEN",
    "WHEN",
    "CASE",
    "CAST",
    "VALUES",
    "COUNT",
    "DBO",
    "TOP",
    "GROUP",
    "ORDER",
    "WITH",
    "NOLOCK",
    "TABLE",
    "VIEW",
    "PROCEDURE",
    "REPLACE",
    "CREATE",
    "ERROR",
    "ROWCOUNT",
    "VARCHAR",
    "INTEGER",
    "INT",
    "CHAR",
    "DATE",
    "UNION",
    "ALL",
    "DISTINCT",
    "OR",
    "LEAVE",
    "WHILE",
    "FOR",
    "TRUNCATE",
    "COMMIT",
    "TRANSACTION",
    "TRAN",
    "ACTIVITY_COUNT",
];

/// Namen einer Zeile, gross, ohne Präfixe `MG_`, `V_`, `P_` und `@`.
fn words(l: &str) -> HashSet<String> {
    let l = l.split("--").next().unwrap_or("");
    l.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| w.len() >= 3 && !w.chars().all(|c| c.is_ascii_digit()))
        .map(|w| {
            let u = w.to_uppercase();
            let u = u.strip_prefix("MG_").unwrap_or(&u).to_owned();
            match u.strip_prefix("V_").or_else(|| u.strip_prefix("P_")) {
                Some(r) if r.len() >= 3 => r.to_owned(),
                _ => u,
            }
        })
        .filter(|w| !KW.contains(&w.as_str()))
        .collect()
}

/// Steht `name` als ganzes Wort in `line` (ohne Gross-/Kleinschreibung)?
fn has_word(line: &str, name: &str) -> bool {
    let u = line.to_uppercase();
    let n = name.to_uppercase();
    let wc = |c: char| c.is_alphanumeric() || c == '_';
    let mut from = 0;
    while let Some(p) = u[from..].find(&n) {
        let a = from + p;
        let e = a + n.len();
        let ok_a = u[..a].chars().last().is_none_or(|c| !wc(c));
        let ok_e = u[e..].chars().next().is_none_or(|c| !wc(c));
        if ok_a && ok_e {
            return true;
        }
        from = a + n.len();
    }
    false
}

/// Zeile ohne Text in Hochkommas und ohne Kommentar: Ein Name in einem String ist keine
/// Verwendung (z. B. `SET @TAB_NAME = 'T'` vor einem Aufruf).
fn code_only(line: &str) -> String {
    let mut out = String::new();
    let mut q = false;
    let mut prev = ' ';
    for c in line.chars() {
        if c == '\'' {
            q = !q;
        } else if !q {
            if c == '-' && prev == '-' {
                out.pop();
                break;
            }
            out.push(c);
        }
        prev = c;
    }
    out
}

/// Ist die Zeile ein `EXEC`-Aufruf von `name`?
fn is_exec(line: &str, name: &str) -> bool {
    let u = line.to_uppercase();
    has_word(line, name) && (has_word(&u, "EXEC") || has_word(&u, "EXECUTE"))
}

/// Ende des Aufrufs: Folgezeilen mit Argumenten gehören dazu (wie in `missing::exec_sites`).
fn exec_end(lines: &[&str], i: usize) -> usize {
    let mut k = i;
    while k + 1 < lines.len() && k < i + 10 {
        let cur = lines[k].trim_end();
        let n = lines[k + 1].trim_start();
        let weiter = !cur.contains(';')
            && (cur.ends_with(',')
                || n.starts_with(['@', '\'', ',', '('])
                || n.starts_with("N'")
                || n.starts_with(|c: char| c.is_ascii_digit()))
            && !n.starts_with("--");
        if !weiter {
            break;
        }
        k += 1;
    }
    k
}

/// Anker in Teradata: Index der Zeile, nach der die Stelle läge.
/// `weg`: Zeilen der Quelle, die in Teradata fehlen (andere Aufrufe desselben Namens). Sie
/// zählen nicht, sonst zieht z. B. ihr Datenbankname den Anker auf eine falsche Zeile.
fn anker(src: &[&str], at: usize, tgt: &[&str], weg: &HashSet<usize>) -> Option<usize> {
    let ctx: Vec<(usize, HashSet<String>)> = (1..=KONTEXT.min(at))
        .filter(|k| !weg.contains(&(at - k)))
        .map(|k| (KONTEXT + 1 - k, words(src[at - k])))
        .collect();
    let mut best = (0, 0);
    for (i, l) in tgt.iter().enumerate() {
        let w = words(l);
        let s: usize = ctx
            .iter()
            .map(|(g, c)| g * c.intersection(&w).count())
            .sum();
        if s > 0 && s >= best.0 {
            best = (s, i);
        }
    }
    if best.0 == 0 {
        return None;
    }
    // bis zum Ende der Anweisung
    let mut j = best.1;
    while j + 1 < tgt.len() && j < best.1 + 30 && !tgt[j].contains(';') {
        j += 1;
    }
    Some(j)
}

/// Ausschnitt `[a, b]` mit Rand; `mark` relativ zum Ausschnitt.
fn snippet(lines: &[&str], a: usize, b: usize) -> Value {
    let s = a.saturating_sub(RAND);
    let e = (b + RAND + 1).min(lines.len());
    json!({
        "start": s + 1,
        "zeilen": lines[s..e],
        "mark": [a - s, b - s],
    })
}

/// Argumente eines `EXEC`-Aufrufs als Teradata-Argumente (Vorschau).
fn call_args(stmt: &str, name: &str, tgt: &str) -> String {
    let u = stmt.to_uppercase();
    let Some(p) = u.find(&name.to_uppercase()) else {
        return String::new();
    };
    let rest = stmt[p + name.len()..].trim_start_matches([']', ' ']).trim();
    let rest = rest.trim_end_matches(';');
    let tu = tgt.to_uppercase();
    let mut out = Vec::new();
    let mut depth = 0;
    let mut cur = String::new();
    let mut flush = |c: &mut String| {
        let a = c.trim();
        if !a.is_empty() {
            let a = a.trim_end_matches(" OUTPUT").trim_end_matches(" output");
            let a = if let Some(v) = a.strip_prefix("@@") {
                v.to_uppercase()
            } else if let Some(v) = a.strip_prefix('@') {
                if tu.contains(&format!("P_{}", v.to_uppercase())) {
                    format!("p_{v}")
                } else {
                    format!("v_{v}")
                }
            } else if let Some(v) = a.strip_prefix("N'") {
                format!("'{v}")
            } else {
                a.to_owned()
            };
            out.push(a);
        }
        c.clear();
    };
    let mut q = false;
    for ch in rest.chars() {
        match ch {
            '\'' => {
                q = !q;
                cur.push(ch);
            }
            '(' if !q => {
                depth += 1;
                cur.push(ch);
            }
            ')' if !q => {
                depth -= 1;
                cur.push(ch);
            }
            ',' if !q && depth == 0 => flush(&mut cur),
            _ => cur.push(ch),
        }
    }
    flush(&mut cur);
    out.join(", ")
}

/// Ein Objekt aus dem Bericht, in dem die Stelle liegen kann.
struct Obj<'a> {
    objekt: String,
    db: String,
    typ: &'static str,
    src: String,
    tgt: String,
    missing: Vec<&'a str>,
}

fn objects<'a>(b: &'a Value, quelle: &Path, need_scripts: bool) -> Vec<Obj<'a>> {
    let mut out = Vec::new();
    for (key, typ) in [("procs", "Procedure"), ("views", "View")] {
        for p in b[key].as_array().into_iter().flatten() {
            let db = p["source_database"].as_str().unwrap_or_default();
            out.push(Obj {
                objekt: format!("{db}.{}", p["source_name"].as_str().unwrap_or_default()),
                db: db.to_owned(),
                typ,
                src: p["source_sql"].as_str().unwrap_or_default().to_owned(),
                tgt: p["sql"].as_str().unwrap_or_default().to_owned(),
                missing: p["missing"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|x| x.as_str())
                    .collect(),
            });
        }
    }
    let scripts = b["scripts"].as_array().map_or(0, |a| a.len());
    if !need_scripts || scripts == 0 {
        return out;
    }
    // Skripte haben keinen Quelltext im Bericht: aus der Quelle lesen
    let files: HashMap<String, String> = maigrate_core::source::open(quelle)
        .and_then(|s| s.files())
        .map(|v| v.into_iter().map(|f| (f.path, f.text)).collect())
        .unwrap_or_default();
    for s in b["scripts"].as_array().into_iter().flatten() {
        let file = s["file"].as_str().unwrap_or_default();
        let Some(text) = files.get(file) else {
            continue;
        };
        let tgt: Vec<String> = s["batches"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|b| {
                b["sql"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|x| x.as_str().map(str::to_owned))
                    .collect::<Vec<_>>()
            })
            .collect();
        let missing: Vec<&str> = s["batches"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|b| b["missing"].as_array().into_iter().flatten())
            .filter_map(|x| x.as_str())
            .collect();
        out.push(Obj {
            objekt: file.rsplit('/').next().unwrap_or(file).to_owned(),
            db: s["database"]
                .as_str()
                .unwrap_or_default()
                .trim_start_matches("MG_")
                .to_owned(),
            typ: "Skript",
            src: text.clone(),
            tgt: tgt.join("\n"),
            missing,
        });
    }
    out
}

/// Zieldatenbank zu einer Quelldatenbank, aus dem Bericht.
fn target_db(b: &Value, db: &str) -> String {
    b["databases"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|d| {
            d["source"]
                .as_str()
                .is_some_and(|s| s.eq_ignore_ascii_case(db))
        })
        .and_then(|d| d["name"].as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("MG_{db}"))
}

/// Alle Stellen zu einer Rückfrage. `art`: `aufruf` (Procedure, `name` ohne Datenbank) oder
/// `fehlt` (Function, Tabelle oder View, `name` als `DB.schema.NAME`).
pub fn stellen(bericht: &Value, quelle: &Path, art: &str, name: &str) -> Value {
    let aufruf = art == "aufruf";
    let short = name.rsplit('.').next().unwrap_or(name);
    let mut out = Vec::new();
    let mut ziel_db: Option<String> = None;
    for o in objects(bericht, quelle, true) {
        if !has_word(&o.src, short) {
            continue;
        }
        if !aufruf {
            // Tabellen und Views: nur, wo sie als fehlend gemeldet sind (Kurzname kann
            // in mehreren Datenbanken vorkommen)
            let gemeldet = o
                .missing
                .iter()
                .any(|m| m.to_uppercase().starts_with(&name.to_uppercase()));
            if !gemeldet && !o.missing.iter().any(|m| has_word(m, short)) {
                continue;
            }
        }
        let src: Vec<&str> = o.src.lines().collect();
        let tgt: Vec<&str> = o.tgt.lines().collect();
        // Teradata-Zeilen mit dem Namen: die n-te Stelle der Quelle gehört zur n-ten
        let tpos: Vec<usize> = (0..tgt.len())
            .filter(|&k| has_word(&code_only(tgt[k]), short))
            .collect();
        let mut weg: HashSet<usize> = HashSet::new();
        if aufruf {
            for k in 0..src.len() {
                if is_exec(src[k], short) {
                    weg.extend(k..=exec_end(&src, k));
                }
            }
        }
        let mut n_hit = 0;
        let mut i = 0;
        while i < src.len() {
            let l = src[i];
            let hit = if aufruf {
                is_exec(l, short)
            } else {
                has_word(&code_only(l), short)
            };
            if !hit {
                i += 1;
                continue;
            }
            let e = if aufruf { exec_end(&src, i) } else { i };
            let stmt: String = src[i..=e]
                .iter()
                .map(|x| x.trim())
                .collect::<Vec<_>>()
                .join(" ");
            // Teradata: genau, wenn der Name dort steht, sonst Anker
            let genau = tpos.get(n_hit.min(tpos.len().saturating_sub(1))).copied();
            n_hit += 1;
            let (ziel, genau_b) = match genau {
                Some(k) => (snippet(&tgt, k, k), true),
                _ => match anker(&src, i, &tgt, &weg) {
                    Some(k) => {
                        let s = k.saturating_sub(RAND);
                        let e2 = (k + RAND + 1).min(tgt.len());
                        (
                            json!({"start": s + 1, "zeilen": tgt[s..e2], "anker": k - s}),
                            false,
                        )
                    }
                    None => (
                        json!({"start": 1, "zeilen": tgt[..tgt.len().min(2 * RAND + 1)]}),
                        false,
                    ),
                },
            };
            let mut st = json!({
                "objekt": o.objekt,
                "db": o.db,
                "typ": o.typ,
                "quelle": snippet(&src, i, e),
                "ziel": ziel,
                "genau": genau_b,
            });
            if aufruf {
                // Datenbank des Aufgerufenen aus dem Aufruf, sonst die des Aufrufers
                let parts: Vec<String> = stmt
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or("")
                    .replace(['[', ']'], "")
                    .split('.')
                    .map(str::to_owned)
                    .collect();
                let db = if parts.len() >= 3 && !parts[0].is_empty() {
                    parts[0].clone()
                } else {
                    o.db.clone()
                };
                let tdb = target_db(bericht, &db);
                ziel_db.get_or_insert(tdb.clone());
                st["call"] = json!(format!(
                    "CALL {tdb}.{short}({});",
                    call_args(&stmt, short, &o.tgt)
                ));
            }
            out.push(st);
            i = e + 1;
        }
    }
    let mut dbs: Vec<String> = out
        .iter()
        .filter_map(|s| s["db"].as_str().map(str::to_owned))
        .collect();
    dbs.sort();
    dbs.dedup();
    json!({
        "name": name,
        "art": art,
        "gesamt": out.len(),
        "objekte": out.iter().map(|s| s["objekt"].as_str().unwrap_or_default()).collect::<HashSet<_>>().len(),
        "datenbanken": dbs,
        "stellen": out,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stellen_finden() {
        let src = "CREATE PROCEDURE dbo.P AS\nINSERT INTO dbo.T_ZIEL\nSELECT * FROM dbo.V_QUELLE\nIF (@ERR <> 0)\nBEGIN\nEXECUTE [ADM].[dbo].[ZP_LOG]\n@ERR, @ROW_ANZ, 'INSERT'\nRETURN(-1)\nEND";
        let tgt = "REPLACE PROCEDURE MG_X.P ()\nBEGIN\n  INSERT INTO MG_X.T_ZIEL\n    SELECT * FROM MG_X.V_QUELLE;\nEND;";
        let b = json!({
            "procs": [{"source_database": "X", "source_name": "P", "source_sql": src, "sql": tgt, "missing": []}],
            "databases": [{"source": "ADM", "name": "MG_ADM"}],
        });
        let v = stellen(&b, Path::new("/gibt/es/nicht"), "aufruf", "ZP_LOG");
        assert_eq!(v["gesamt"], 1);
        let s = &v["stellen"][0];
        // EXECUTE-Zeile und Argumentzeile markiert
        let m = &s["quelle"]["mark"];
        assert_eq!(m[1].as_u64().unwrap() - m[0].as_u64().unwrap(), 1);
        // Anker nach dem INSERT … ;
        let z = &s["ziel"];
        let k = z["anker"].as_u64().unwrap() as usize;
        assert!(z["zeilen"][k].as_str().unwrap().contains("V_QUELLE;"));
        assert_eq!(s["call"], "CALL MG_ADM.ZP_LOG(v_ERR, v_ROW_ANZ, 'INSERT');");
        assert_eq!(s["genau"], false);
    }

    #[test]
    fn anker_ohne_andere_aufrufe() {
        // Zweiter Aufruf: der erste fehlt in Teradata und darf den Anker nicht über seinen
        // Datenbanknamen auf die Zeile mit ADM ziehen
        let src = "CREATE PROCEDURE dbo.P AS\nSET @D = [ADM].[dbo].[F] ()\nINSERT INTO dbo.T_ZIEL\nSELECT * FROM dbo.V_QUELLE\nIF (@ERR <> 0)\nBEGIN\nEXECUTE [ADM].[dbo].[ZP_LOG] @ERR\nRETURN(-1)\nEND\nELSE IF (@N = 0)\nBEGIN\nEXECUTE [ADM].[dbo].[ZP_LOG] @ERR\nRETURN(-2)\nEND";
        let tgt = "REPLACE PROCEDURE MG_X.P ()\nBEGIN\n  SET v_D = ADM.dbo.F ();\n  INSERT INTO MG_X.T_ZIEL\n    SELECT * FROM MG_X.V_QUELLE;\nEND;";
        let b = json!({
            "procs": [{"source_database": "X", "source_name": "P", "source_sql": src, "sql": tgt, "missing": []}],
        });
        let v = stellen(&b, Path::new("/gibt/es/nicht"), "aufruf", "ZP_LOG");
        assert_eq!(v["gesamt"], 2);
        for s in v["stellen"].as_array().unwrap() {
            let z = &s["ziel"];
            let k = z["anker"].as_u64().unwrap() as usize;
            assert!(
                z["zeilen"][k].as_str().unwrap().contains("V_QUELLE;"),
                "{z}"
            );
        }
    }
}
