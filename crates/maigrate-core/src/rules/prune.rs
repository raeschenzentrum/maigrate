//! Aufräumen einer fertigen Teradata-Procedure (U18).
//!
//! Fallen Aufrufe weg (z. B. ein Fehlerprotokoll), bleiben Reste stehen: Variablen, die nur
//! noch gesetzt werden, und Prüfungen am Schluss, die nur noch `LEAVE` machen. Beides wird
//! entfernt, bis nichts mehr wegfällt. Läuft auf dem SQL nach den Regeln und nach dem LLM.

/// Ein Statement zwischen zwei `;`.
struct Chunk {
    /// Beginn direkt nach dem vorherigen `;`.
    lead: usize,
    /// Beginn des eigentlichen Statements (nach Kommentaren, `REPLACE PROCEDURE … BEGIN`, Label).
    stmt: usize,
    /// Position nach dem `;`.
    end: usize,
}

/// Strings und Kommentare durch Leerzeichen ersetzen (gleiche Länge), damit Suchen nur Code treffen.
fn mask(sql: &str) -> String {
    let b = sql.as_bytes();
    let mut m = b.to_vec();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\'' {
            let mut j = i + 1;
            while j < b.len() {
                if b[j] == b'\'' {
                    if b.get(j + 1) == Some(&b'\'') {
                        j += 2;
                        continue;
                    }
                    break;
                }
                j += 1;
            }
            for x in m.iter_mut().take(j.min(b.len())).skip(i + 1) {
                *x = b' ';
            }
            i = j + 1;
        } else if b[i] == b'-' && b.get(i + 1) == Some(&b'-') {
            while i < b.len() && b[i] != b'\n' {
                m[i] = b' ';
                i += 1;
            }
        } else if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
            let end = sql[i + 2..]
                .find("*/")
                .map(|k| i + 2 + k + 2)
                .unwrap_or(b.len());
            for x in m.iter_mut().take(end).skip(i) {
                if *x != b'\n' {
                    *x = b' ';
                }
            }
            i = end;
        } else {
            i += 1;
        }
    }
    // nur ASCII ersetzt: bleibt gültiges UTF-8, weil Bytes ≥ 0x80 nur in Strings/Kommentaren
    // vorkommen oder unverändert bleiben
    String::from_utf8(m).unwrap_or_else(|_| sql.to_owned())
}

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c == b'#'
}

/// Wörter (Gross geschrieben) mit Position.
fn words(m: &str, from: usize, to: usize) -> Vec<(usize, String)> {
    let b = m.as_bytes();
    let mut out = Vec::new();
    let mut i = from;
    while i < to {
        if is_word(b[i]) {
            let s = i;
            while i < to && is_word(b[i]) {
                i += 1;
            }
            out.push((s, m[s..i].to_ascii_uppercase()));
        } else {
            i += 1;
        }
    }
    out
}

fn chunks(m: &str) -> Vec<Chunk> {
    let b = m.as_bytes();
    let mut out = Vec::new();
    let mut lead = 0;
    let mut d = 0i32;
    for (i, &c) in b.iter().enumerate() {
        match c {
            b'(' => d += 1,
            b')' => d -= 1,
            b';' if d == 0 => {
                out.push(Chunk {
                    lead,
                    stmt: stmt_start(m, lead, i),
                    end: i + 1,
                });
                lead = i + 1;
            }
            _ => {}
        }
    }
    out
}

/// Beginn des Statements: überspringt `REPLACE PROCEDURE … (…)`, ein Label `x:` und `BEGIN`.
fn stmt_start(m: &str, from: usize, to: usize) -> usize {
    let b = m.as_bytes();
    let skip_ws = |mut i: usize| {
        while i < to && b[i].is_ascii_whitespace() {
            i += 1;
        }
        i
    };
    let mut i = skip_ws(from);
    let w = words(m, i, to);
    if w.first()
        .is_some_and(|(_, x)| x == "REPLACE" || x == "CREATE")
        && w.get(1).is_some_and(|(_, x)| x == "PROCEDURE")
    {
        // Parameterliste überspringen
        let Some(open) = m[i..to].find('(').map(|k| i + k) else {
            return i;
        };
        let mut d = 0;
        let mut j = open;
        while j < to {
            match b[j] {
                b'(' => d += 1,
                b')' => {
                    d -= 1;
                    if d == 0 {
                        break;
                    }
                }
                _ => {}
            }
            j += 1;
        }
        i = skip_ws(j + 1);
    }
    // Label `x:` und `BEGIN`
    let w = words(m, i, to);
    let mut k = 0;
    if let Some((p, x)) = w.first() {
        let after = p + x.len();
        if *p == i && b.get(after) == Some(&b':') && w.get(1).is_some_and(|(_, y)| y == "BEGIN") {
            k = 1;
        }
    }
    if w.get(k).is_some_and(|(_, x)| x == "BEGIN") && w.get(k).is_some_and(|(p, _)| *p >= i) {
        // nur ein schlichtes BEGIN (kein BEGIN TRANSACTION)
        if !w
            .get(k + 1)
            .is_some_and(|(_, x)| x == "TRANSACTION" || x == "REQUEST")
        {
            i = skip_ws(w[k].0 + 5);
        }
    }
    i
}

/// Wörter des Statements ab `stmt`.
fn stmt_words(m: &str, c: &Chunk) -> Vec<(usize, String)> {
    words(m, c.stmt, c.end - 1)
}

/// Entfernt die Bereiche (Statement samt Einzug davor) aus dem Text.
fn cut(sql: &str, m: &str, cs: &[&Chunk]) -> String {
    let mut ranges: Vec<(usize, usize)> = cs
        .iter()
        .map(|c| {
            // ab dem letzten Zeilenumbruch vor dem Statement, falls davor nur Leerraum steht
            let line = m[..c.stmt].rfind('\n').unwrap_or(c.stmt);
            let start = if m[line..c.stmt].trim().is_empty() && line >= c.lead {
                line
            } else if c.stmt == c.lead || m[c.lead..c.stmt].trim().is_empty() {
                c.lead
            } else {
                c.stmt
            };
            (start, c.end)
        })
        .collect();
    ranges.sort();
    let mut out = String::with_capacity(sql.len());
    let mut pos = 0;
    for (s, e) in ranges {
        if s >= pos {
            out.push_str(&sql[pos..s]);
            pos = e;
        }
    }
    out.push_str(&sql[pos..]);
    out
}

/// `IF … THEN LEAVE l; [ELSEIF … THEN LEAVE l; | ELSE LEAVE l;] END IF;` direkt vor `END l;`.
fn dead_if(sql: &str) -> Option<(String, String)> {
    let m = mask(sql);
    let cs = chunks(&m);
    for i in 0..cs.len() {
        let w = stmt_words(&m, &cs[i]);
        if w.first().map(|x| x.1.as_str()) != Some("IF") {
            continue;
        }
        let leave_target = |w: &[(usize, String)]| -> Option<String> {
            let n = w.len();
            (n >= 2
                && w[n - 2].1 == "LEAVE"
                && (n < 3 || w[n - 3].1 == "THEN" || w[n - 3].1 == "ELSE"))
                .then(|| w[n - 1].1.clone())
        };
        let Some(label) = leave_target(&w) else {
            continue;
        };
        let mut j = i + 1;
        let mut ok = true;
        loop {
            let Some(c) = cs.get(j) else {
                ok = false;
                break;
            };
            let w = stmt_words(&m, c);
            match w.first().map(|x| x.1.as_str()) {
                Some("ELSEIF") | Some("ELSE") => {
                    if leave_target(&w).as_deref() != Some(label.as_str()) {
                        ok = false;
                        break;
                    }
                }
                Some("END") if w.len() == 2 && w[1].1 == "IF" => break,
                _ => {
                    ok = false;
                    break;
                }
            }
            j += 1;
        }
        if !ok {
            continue;
        }
        // danach muss das Ende des Blocks mit diesem Label folgen
        let next = cs.get(j + 1).map(|c| stmt_words(&m, c));
        let ends = next.is_some_and(|w| w.len() == 2 && w[0].1 == "END" && w[1].1 == label);
        if !ends {
            continue;
        }
        let rm: Vec<&Chunk> = cs[i..=j].iter().collect();
        return Some((
            cut(sql, &m, &rm),
            "Prüfung am Schluss ohne Wirkung entfernt (nur LEAVE)".into(),
        ));
    }
    None
}

/// Variable, die nur deklariert und mit `SET` gesetzt, aber nie gelesen wird.
fn unused_var(sql: &str) -> Option<(String, String)> {
    let m = mask(sql);
    let cs = chunks(&m);
    let all = words(&m, 0, m.len());
    for c in &cs {
        let w = stmt_words(&m, c);
        if w.first().map(|x| x.1.as_str()) != Some("DECLARE") {
            continue;
        }
        let Some((p, var)) = w.get(1) else { continue };
        if matches!(var.as_str(), "EXIT" | "CONTINUE" | "UNDO")
            || w.iter()
                .any(|x| x.1 == "CURSOR" || x.1 == "HANDLER" || x.1 == "CONDITION")
        {
            continue;
        }
        // DECLARE a, b INTEGER: nicht anfassen
        let after = m[p + var.len()..c.end].trim_start();
        if after.starts_with(',') {
            continue;
        }
        // Zuweisungen `SET var = …` als eigenes Statement
        let sets: Vec<&Chunk> = cs
            .iter()
            .filter(|s| {
                let w = stmt_words(&m, s);
                w.len() >= 2
                    && w[0].1 == "SET"
                    && w[1].1 == *var
                    && m[w[1].0 + var.len()..s.end].trim_start().starts_with('=')
            })
            .collect();
        let own: Vec<usize> = std::iter::once(*p)
            .chain(sets.iter().map(|s| stmt_words(&m, s)[1].0))
            .collect();
        let used = all.iter().any(|(q, x)| x == var && !own.contains(q));
        if used {
            continue;
        }
        let mut rm = vec![c];
        rm.extend(sets);
        let name = sql[*p..p + var.len()].to_owned();
        return Some((
            cut(sql, &m, &rm),
            format!("Variable {name} entfernt (wird nie gelesen)"),
        ));
    }
    None
}

/// Räumt auf, bis nichts mehr wegfällt. Gibt das SQL und die Hinweise zurück.
pub fn prune_proc(sql: &str) -> (String, Vec<String>) {
    let mut s = sql.to_owned();
    let mut notes = Vec::new();
    for _ in 0..200 {
        if let Some((t, n)) = dead_if(&s).or_else(|| unused_var(&s)) {
            s = t;
            notes.push(n);
        } else {
            break;
        }
    }
    (s, notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reste_nach_weggefallenem_protokoll() {
        let sql = "REPLACE PROCEDURE D.P ()\nmain: BEGIN\n  DECLARE v_ERROR_ID INTEGER;\n  DECLARE v_ROW_ANZ BIGINT;\n  DECLARE v_PF_NAME VARCHAR(75) CHARACTER SET UNICODE;\n  SET v_PF_NAME = '[P; v_ROW_ANZ]';\n  -- laden\n  INSERT INTO D.T SELECT r.* FROM D.V AS r;\n  SET v_ERROR_ID = 0;\n  SET v_ROW_ANZ = ACTIVITY_COUNT;\n  IF v_ERROR_ID <> 0 THEN\n    LEAVE main;\n  ELSEIF v_ROW_ANZ = 0 THEN\n    LEAVE main;\n  END IF;\nEND main;";
        let (r, notes) = prune_proc(sql);
        assert_eq!(
            r,
            "REPLACE PROCEDURE D.P ()\nmain: BEGIN\n  -- laden\n  INSERT INTO D.T SELECT r.* FROM D.V AS r;\nEND main;"
        );
        assert_eq!(notes.len(), 4);
    }

    #[test]
    fn gelesene_variablen_bleiben() {
        let sql = "REPLACE PROCEDURE D.P (IN p_x INTEGER)\nBEGIN\n  DECLARE v_a INTEGER;\n  DECLARE v_b INTEGER;\n  DECLARE EXIT HANDLER FOR SQLEXCEPTION SET v_b = 1;\n  SET v_a = p_x;\n  INSERT INTO D.T VALUES (v_a);\n  IF v_a > 0 THEN\n    LEAVE x;\n  END IF;\n  INSERT INTO D.T VALUES (1);\nEND;";
        let (r, notes) = prune_proc(sql);
        // v_b wird im Handler gesetzt (kein eigenes SET-Statement): bleibt
        assert_eq!(r, sql, "{notes:?}");
    }

    #[test]
    fn variable_am_anfang_des_blocks() {
        let sql =
            "REPLACE PROCEDURE D.P ()\nBEGIN\n  DECLARE v_x INTEGER;\n  DELETE FROM D.T ALL;\nEND;";
        let (r, _) = prune_proc(sql);
        assert_eq!(
            r,
            "REPLACE PROCEDURE D.P ()\nBEGIN\n  DELETE FROM D.T ALL;\nEND;"
        );
    }
}
