//! Konfiguration aus `maigrate.toml`.
//!
//! Alle Felder haben Defaults. Ohne Datei gelten die Regeln aus dem Konzept.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[derive(Default)]
pub struct Config {
    pub target: Target,
    /// Typ-Mapping, übersteuert die eingebauten Regeln.
    /// Schlüssel: MS-SQL-Typ in Kleinbuchstaben. Wert: Teradata-Typ, `{1}` und `{2}` stehen für die Argumente.
    /// Beispiel: `"varchar(max)" = "CLOB CHARACTER SET UNICODE"`, `"money" = "DECIMAL(18,2)"`.
    pub types: BTreeMap<String, String>,
    /// Primary Index je Tabelle, übersteuert die Regel.
    /// Schlüssel: `Datenbank.Tabelle` (Quellnamen). Wert: Spalten; leere Liste = `NO PRIMARY INDEX`.
    pub primary_index: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Target {
    /// Eltern-Datenbank, unter der maigrate die Ziel-Datenbanken anlegt.
    pub parent_database: String,
    /// `PERM`-Platz je Ziel-Datenbank in Bytes.
    pub perm_space: u64,
    /// Collation der Quelle ohne Unterschied von Gross/Klein, wenn eine Spalte keine `COLLATE`-Angabe hat.
    pub default_case_insensitive: bool,
}

impl Default for Target {
    fn default() -> Self {
        Self {
            parent_database: "MAIGRATE".into(),
            perm_space: 1_000_000_000,
            default_case_insensitive: true,
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("Konfiguration lesen: {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("Konfiguration ungültig: {}", path.display()))
    }

    /// PI-Override für eine Tabelle, ohne Unterschied von Gross/Klein.
    pub fn pi_override(&self, database: &str, table: &str) -> Option<&Vec<String>> {
        let key = format!("{database}.{table}");
        self.primary_index
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(&key))
            .map(|(_, v)| v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_toml() {
        let c: Config = toml::from_str(
            "[target]\nparent_database = \"MIG\"\n[types]\n\"money\" = \"DECIMAL(18,2)\"\n\
             [primary_index]\n\"Db.T\" = [\"A\"]\n\"Db.U\" = []\n",
        )
        .unwrap();
        assert_eq!(c.target.parent_database, "MIG");
        assert_eq!(c.target.perm_space, 1_000_000_000);
        assert_eq!(c.pi_override("db", "t"), Some(&vec!["A".to_string()]));
        assert_eq!(c.pi_override("DB", "U"), Some(&vec![]));
    }
}
