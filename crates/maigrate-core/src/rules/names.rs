//! Namensregeln für Teradata.

use std::collections::HashSet;
use std::sync::OnceLock;

/// Teradata erlaubt Namen bis 128 Zeichen.
pub const MAX_NAME_LEN: usize = 128;

fn reserved() -> &'static HashSet<String> {
    static SET: OnceLock<HashSet<String>> = OnceLock::new();
    SET.get_or_init(|| {
        include_str!("reserved_words.txt")
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(str::to_uppercase)
            .collect()
    })
}

pub fn is_reserved(name: &str) -> bool {
    reserved().contains(&name.to_uppercase())
}

/// Zielname nach den Regeln: reservierte Wörter bekommen `_` am Ende.
/// Liefert den Namen und, falls geändert, den Grund.
pub fn target_name(name: &str) -> (String, Option<String>) {
    if is_reserved(name) {
        (
            format!("{name}_"),
            Some(format!(
                "{} ist in Teradata reserviert",
                name.to_uppercase()
            )),
        )
    } else {
        (name.to_owned(), None)
    }
}

/// Prüft die Länge; liefert eine Fehlermeldung bei zu langen Namen.
pub fn check_length(name: &str) -> Option<String> {
    let n = name.chars().count();
    (n > MAX_NAME_LEN).then(|| format!("Name {name} hat {n} Zeichen, erlaubt sind {MAX_NAME_LEN}"))
}

/// Gibt einen Namen für Teradata-SQL aus. Anführungszeichen nur, wo nötig.
pub fn ident(name: &str) -> String {
    let plain = name
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '#'))
        && !is_reserved(name);
    if plain {
        name.to_owned()
    } else {
        format!("\"{}\"", name.replace('"', "\"\""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reservierte_woerter() {
        assert_eq!(target_name("Date").0, "Date_");
        assert_eq!(target_name("TITLE").0, "TITLE_");
        assert_eq!(target_name("KUNDE_ID"), ("KUNDE_ID".into(), None));
    }

    #[test]
    fn anfuehrungszeichen_nur_wo_noetig() {
        assert_eq!(ident("ABC_1"), "ABC_1");
        assert_eq!(ident("1abc"), "\"1abc\"");
        assert_eq!(ident("a b"), "\"a b\"");
        assert_eq!(ident("Grösse"), "\"Grösse\"");
    }
}
