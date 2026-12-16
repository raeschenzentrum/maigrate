//! Stufe 3: Indizes, Constraints und Kommentare zu einer Tabelle.
//!
//! Jedes Teil wird ein eigenes Statement nach dem `CREATE TABLE`. So schlägt ein Teil
//! einzeln fehl, ohne die Tabelle mitzunehmen. Foreign Keys kommen zuletzt, weil die
//! Eltern-Tabelle bestehen muss.

use serde::Serialize;

use super::names::{ident, target_name};
use crate::lexer::{TokKind, lex};

/// Teradata erlaubt Kommentare bis 255 Zeichen.
pub const MAX_COMMENT: usize = 255;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "art")]
pub enum Extra {
    /// Secondary Index: USI oder NUSI.
    Index {
        name: String,
        unique: bool,
        columns: Vec<String>,
    },
    /// Unique Constraint (Teradata legt dafür einen USI an).
    Unique {
        name: String,
        columns: Vec<String>,
    },
    Check {
        name: Option<String>,
        expr: String,
    },
    TableComment {
        text: String,
    },
    ColumnComment {
        column: String,
        text: String,
    },
    /// Soft-RI: `REFERENCES WITH NO CHECK OPTION`.
    ForeignKey {
        name: String,
        columns: Vec<String>,
        parent_database: String,
        parent_table: String,
        parent_columns: Vec<String>,
    },
}

fn cols(c: &[String]) -> String {
    c.iter().map(|x| ident(x)).collect::<Vec<_>>().join(", ")
}

fn lit(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

impl Extra {
    pub fn is_fk(&self) -> bool {
        matches!(self, Extra::ForeignKey { .. })
    }

    /// Kurzbezeichnung für Berichte, z. B. `USI UX_01`.
    pub fn label(&self) -> String {
        match self {
            Extra::Index {
                name, unique: true, ..
            } => format!("USI {name}"),
            Extra::Index { name, .. } => format!("NUSI {name}"),
            Extra::Unique { name, .. } => format!("Unique {name}"),
            Extra::Check { name, .. } => format!("Check {}", name.as_deref().unwrap_or("")),
            Extra::TableComment { .. } => "Kommentar Tabelle".into(),
            Extra::ColumnComment { column, .. } => format!("Kommentar {column}"),
            Extra::ForeignKey { name, .. } => format!("Foreign Key {name}"),
        }
    }

    /// SQL ohne `;`. `parent` liefert Datenbank und Name der Eltern-Tabelle im Ziel
    /// (bei der Prüfung andere Namen als beim Einspielen).
    pub fn sql(
        &self,
        db: &str,
        table: &str,
        parent: &dyn Fn(&str, &str) -> (String, String),
    ) -> String {
        let t = format!("{}.{}", ident(db), ident(table));
        match self {
            Extra::Index {
                name,
                unique,
                columns,
            } => format!(
                "CREATE {}INDEX {} ({}) ON {t}",
                if *unique { "UNIQUE " } else { "" },
                ident(name),
                cols(columns)
            ),
            Extra::Unique { name, columns } => {
                format!(
                    "ALTER TABLE {t} ADD CONSTRAINT {} UNIQUE ({})",
                    ident(name),
                    cols(columns)
                )
            }
            Extra::Check { name, expr } => match name {
                Some(n) => format!("ALTER TABLE {t} ADD CONSTRAINT {} CHECK ({expr})", ident(n)),
                None => format!("ALTER TABLE {t} ADD CHECK ({expr})"),
            },
            Extra::TableComment { text } => format!("COMMENT ON TABLE {t} AS {}", lit(text)),
            Extra::ColumnComment { column, text } => {
                format!("COMMENT ON COLUMN {t}.{} AS {}", ident(column), lit(text))
            }
            Extra::ForeignKey {
                name,
                columns,
                parent_database,
                parent_table,
                parent_columns,
            } => {
                let (pd, pt) = parent(parent_database, parent_table);
                format!(
                    "ALTER TABLE {t} ADD CONSTRAINT {} FOREIGN KEY ({}) REFERENCES WITH NO CHECK OPTION {}.{} ({})",
                    ident(name),
                    cols(columns),
                    ident(&pd),
                    ident(&pt),
                    cols(parent_columns)
                )
            }
        }
    }
}

/// Name eines Index oder Constraints im Ziel: reservierte Wörter bekommen `_`.
pub fn object_name(name: &str) -> String {
    target_name(name).0
}

/// Kürzt einen Kommentar auf 255 Zeichen. Liefert Text und ob gekürzt wurde.
pub fn comment_text(text: &str) -> (String, bool) {
    let t = text.trim();
    if t.chars().count() > MAX_COMMENT {
        (t.chars().take(MAX_COMMENT).collect(), true)
    } else {
        (t.to_owned(), false)
    }
}

/// Übersetzt den Ausdruck eines Check Constraints regelbasiert.
/// `col` bildet Quellspalten auf Zielspalten ab. Funktionen gehen nicht über Regeln.
pub fn translate_check(expr: &str, col: &dyn Fn(&str) -> Option<String>) -> Result<String, String> {
    let toks: Vec<_> = lex(expr).into_iter().flat_map(|b| b.tokens).collect();
    let mut out: Vec<String> = Vec::new();
    let mut prev_op = false;
    for (i, t) in toks.iter().enumerate() {
        // `<>`, `>=`, `!=` kommen als einzelne Zeichen; wieder zusammenfügen
        let is_op = t.kind == TokKind::Sym && "<>=!".contains(t.text.as_str());
        if is_op && prev_op && t.text != "!" {
            let last = out.pop().unwrap_or_default();
            out.push(format!("{last}{}", t.text));
            continue;
        }
        prev_op = is_op;
        let next_paren = toks.get(i + 1).is_some_and(|n| n.is_sym('('));
        let s = match t.kind {
            TokKind::Str => lit(&t.text),
            TokKind::Ident => match col(&t.text) {
                Some(c) => ident(&c),
                None => return Err(format!("unbekannte Spalte {}", t.text)),
            },
            TokKind::Word => {
                if let Some(c) = col(&t.text) {
                    ident(&c)
                } else if next_paren && !t.is_kw("IN") {
                    return Err(format!("Funktion {} braucht Nacharbeit", t.text));
                } else {
                    t.text.to_uppercase()
                }
            }
            _ => t.text.clone(),
        };
        out.push(s);
    }
    // Aussere Klammer der Quelle weglassen, `CHECK (...)` setzt eine eigene.
    let mut s = out
        .join(" ")
        .replace("( ", "(")
        .replace(" )", ")")
        .replace(" ,", ",");
    while s.starts_with('(') && s.ends_with(')') && outer_paren(&s) {
        s = s[1..s.len() - 1].to_owned();
    }
    Ok(s)
}

fn outer_paren(s: &str) -> bool {
    let mut depth = 0;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 && i != s.len() - 1 {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(_: &str, _: &str) -> (String, String) {
        ("P".into(), "T".into())
    }

    #[test]
    fn sql_der_teile() {
        let i = Extra::Index {
            name: "UX_01".into(),
            unique: true,
            columns: vec!["A".into(), "B".into()],
        };
        assert_eq!(
            i.sql("D", "T", &same),
            "CREATE UNIQUE INDEX UX_01 (A, B) ON D.T"
        );
        let f = Extra::ForeignKey {
            name: "FK1".into(),
            columns: vec!["K".into()],
            parent_database: "X".into(),
            parent_table: "Y".into(),
            parent_columns: vec!["Id".into()],
        };
        assert_eq!(
            f.sql("D", "T", &same),
            "ALTER TABLE D.T ADD CONSTRAINT FK1 FOREIGN KEY (K) REFERENCES WITH NO CHECK OPTION P.T (Id)"
        );
        let c = Extra::ColumnComment {
            column: "Date_".into(),
            text: "it's".into(),
        };
        assert_eq!(
            c.sql("D", "T", &same),
            "COMMENT ON COLUMN D.T.Date_ AS 'it''s'"
        );
    }

    #[test]
    fn check_ausdruck() {
        let col = |c: &str| {
            ["Menge", "Date"]
                .iter()
                .find(|x| x.eq_ignore_ascii_case(c))
                .map(|x| {
                    if *x == "Date" {
                        "Date_".to_string()
                    } else {
                        x.to_string()
                    }
                })
        };
        assert_eq!(
            translate_check("([Menge] >= (0))", &col).unwrap(),
            "Menge >= (0)"
        );
        assert_eq!(
            translate_check("([Date] > '2000-01-01')", &col).unwrap(),
            "Date_ > '2000-01-01'"
        );
        assert_eq!(
            translate_check("([Menge] IN (1, 2))", &col).unwrap(),
            "Menge IN (1, 2)"
        );
        assert!(translate_check("(len([Menge]) > 0)", &col).is_err());
        assert_eq!(
            translate_check("([Menge]<>(5))", &col).unwrap(),
            "Menge <> (5)"
        );
    }

    #[test]
    fn kommentar_kuerzen() {
        let long = "x".repeat(300);
        let (t, cut) = comment_text(&long);
        assert_eq!(t.len(), 255);
        assert!(cut);
    }
}
