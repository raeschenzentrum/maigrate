//! SQL auf Teradata ausführen, unabhängig vom Transportweg.
//!
//! [`Executor`] ist die Schnittstelle. [`crate::mcp::McpExecutor`] spricht den MCP-Server an.
//! Tests nutzen eine eigene Umsetzung ohne Teradata.

use std::collections::BTreeMap;

/// Eine Ergebniszeile: Spaltenname → Wert als Text (`None` bei NULL).
pub type Row = BTreeMap<String, Option<String>>;

/// Fehler, den Teradata für ein Statement meldet.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TdError {
    /// Teradata-Fehlernummer, z. B. 3706.
    pub code: Option<u32>,
    pub message: String,
}

impl std::fmt::Display for TdError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.code {
            Some(c) => write!(f, "[{c}] {}", self.message),
            None => write!(f, "{}", self.message),
        }
    }
}

impl TdError {
    /// Liest Nummer und Text aus einer Treibermeldung wie
    /// `… [Teradata Database] [Error 3706] Syntax error: …  at gosqldriver/…`.
    pub fn from_driver_text(text: &str) -> Self {
        if let Some(i) = text.find("[Error ") {
            let rest = &text[i + 7..];
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            let after = rest[digits.len()..].trim_start_matches(']').trim_start();
            let end = after
                .find(" at gosqldriver")
                .or_else(|| after.find('\n'))
                .unwrap_or(after.len());
            return TdError {
                code: digits.parse().ok(),
                message: after[..end].trim().to_owned(),
            };
        }
        TdError {
            code: None,
            message: text.trim().chars().take(500).collect(),
        }
    }
}

/// Führt SQL aus. `Err` heisst: Teradata hat das Statement abgelehnt.
/// Transportfehler (Server nicht erreichbar) brechen über `anyhow` ab.
pub trait Executor {
    fn exec(&mut self, sql: &str) -> anyhow::Result<Result<Vec<Row>, TdError>>;
    /// Eine weitere, unabhängige Verbindung zum selben Ziel, für paralleles Senden.
    /// `None`: geht nicht, dann sendet maigrate nacheinander.
    fn fork(&self) -> anyhow::Result<Option<Box<dyn Executor + Send>>> {
        Ok(None)
    }
}

/// SQL-String-Literal.
pub fn lit(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_fehlernummer() {
        let e = TdError::from_driver_text(
            "Error: (teradatasql.OperationalError) [Version 20.0.0.40] [Session 1000] [Teradata Database] \
             [Error 5784] Illegal usage of Identity Column a.  at gosqldriver/teradatasql.formatError",
        );
        assert_eq!(e.code, Some(5784));
        assert_eq!(e.message, "Illegal usage of Identity Column a.");
        assert_eq!(TdError::from_driver_text("kaputt").code, None);
    }
}
