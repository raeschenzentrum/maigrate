//! Statische Prüfungen am Ziel-SQL, bevor es an Teradata geht.

/// Entfernt `--`-Kommentare ausserhalb von Strings und Bezeichnern.
pub fn strip_comments(sql: &str) -> String {
    let mut out = String::new();
    for line in sql.lines() {
        let mut in_str = false;
        let mut in_id = false;
        let mut cut = line.len();
        let b: Vec<char> = line.chars().collect();
        let mut byte = 0;
        for (i, &c) in b.iter().enumerate() {
            match c {
                '\'' if !in_id => in_str = !in_str,
                '"' if !in_str => in_id = !in_id,
                '-' if !in_str && !in_id && b.get(i + 1) == Some(&'-') => {
                    cut = byte;
                    break;
                }
                _ => {}
            }
            byte += c.len_utf8();
        }
        let kept = line[..cut].trim_end();
        if !kept.is_empty() {
            out.push_str(kept);
            out.push('\n');
        }
    }
    out
}

/// Liefert Befunde; leer heisst: darf gesendet werden.
pub fn lint(sql: &str) -> Vec<String> {
    let mut found = Vec::new();
    let up = sql.to_uppercase();
    if up.contains("CHARACTER SET LATIN") {
        found.push("CHARACTER SET LATIN ist nicht erlaubt, nur UNICODE".into());
    }
    if let Some(w) = bind_param(sql) {
        found.push(format!(
            "«:{w}» würde der MCP-Server (SQLAlchemy) als Bind-Parameter lesen"
        ));
    }
    found
}

/// Sucht `:wort` wie SQLAlchemy: nicht nach `:` oder Wortzeichen, auch in Strings.
fn bind_param(sql: &str) -> Option<String> {
    let c: Vec<char> = sql.chars().collect();
    for i in 0..c.len() {
        if c[i] != ':' {
            continue;
        }
        let prev_ok = i == 0 || !(c[i - 1] == ':' || c[i - 1].is_alphanumeric() || c[i - 1] == '_');
        let word: String = c[i + 1..]
            .iter()
            .take_while(|x| x.is_alphanumeric() || **x == '_')
            .collect();
        let next = c.get(i + 1 + word.chars().count());
        if prev_ok && !word.is_empty() && next != Some(&':') {
            return Some(word);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn findet_latin_und_bind() {
        assert!(lint("A VARCHAR(5) CHARACTER SET UNICODE").is_empty());
        assert_eq!(lint("A CHAR(1) CHARACTER SET LATIN").len(), 1);
        assert_eq!(lint("DEFAULT 'x :abc'").len(), 1);
        assert!(lint("DEFAULT 'a::b' x:y").is_empty());
    }

    #[test]
    fn kommentare_weg() {
        assert_eq!(
            strip_comments(
                "-- Quelle: x.sql:19\nCREATE TABLE a -- hinten\n( b CHAR(1) DEFAULT '--' )\n"
            ),
            "CREATE TABLE a\n( b CHAR(1) DEFAULT '--' )\n"
        );
    }
}
