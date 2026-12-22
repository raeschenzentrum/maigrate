//! Konfiguration aus `maigrate.toml` und `maigrate.local.toml`.
//!
//! Alle Felder haben Defaults. Ohne Datei gelten die Regeln aus dem Konzept.
//! `maigrate.local.toml` ignoriert Git; dort stehen Endpunkte und Werte einer Umgebung.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub target: Target,
    pub mcp: Mcp,
    pub llm: Llm,
    pub rules: RulesDir,
    /// Welche Dateien der Quelle gelesen werden.
    pub source: SourceFilter,
    /// HTTP-Service und Web-Oberfläche (`maigrate serve`).
    pub server: Server,
    /// Typ-Mapping, übersteuert die eingebauten Regeln.
    /// Schlüssel: MS-SQL-Typ in Kleinbuchstaben. Wert: Teradata-Typ, `{1}` und `{2}` stehen für die Argumente.
    /// Beispiel: `"varchar(max)" = "CLOB CHARACTER SET UNICODE"`, `"money" = "DECIMAL(18,2)"`.
    pub types: BTreeMap<String, String>,
    /// Primary Index je Tabelle, übersteuert die Regel.
    /// Schlüssel: `Datenbank.Tabelle` (Quellnamen). Wert: Spalten; leere Liste = `NO PRIMARY INDEX`.
    pub primary_index: BTreeMap<String, Vec<String>>,
    /// Gezielter Lauf (C1, aus dem Chat), nicht aus der Datei.
    #[serde(skip)]
    pub gezielt: Gezielt,
    /// Auswahl beim Start: nur diese Datenbanken und Objektarten, nicht aus der Datei.
    #[serde(skip)]
    pub auswahl: Auswahl,
}

/// Auswahl beim Start eines Laufs. Übersetzt wird die ganze Quelle, weil Views und
/// Procedures die Tabellen anderer Datenbanken kennen müssen. Ergebnis, Bericht und
/// Einspielen enthalten danach nur die gewählten Objekte.
#[derive(Debug, Clone, Default)]
pub struct Auswahl {
    /// Quell-Datenbanken; leer = alle.
    pub datenbanken: Vec<String>,
    /// `Tabelle`, `View`, `Procedure`, `Function`, `Trigger`, `Synonym`, `Sequence`, `Skript`;
    /// leer = alle.
    pub arten: Vec<String>,
}

/// Gezielter Lauf: nur bestimmte Views und Procedures neu einspielen (C1).
#[derive(Debug, Clone, Default)]
pub struct Gezielt {
    /// Zielnamen `DB.NAME`; leer = kein gezielter Lauf.
    pub objekte: Vec<String>,
    /// Hinweis des Benutzers fürs LLM.
    pub hinweis: String,
    /// Auch Objekte, die über Regeln gehen, vom LLM übersetzen lassen.
    pub llm_erzwingen: bool,
}

/// HTTP-Service. Standard nur `127.0.0.1`: die Oberfläche zeigt Kunden-SQL.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Server {
    pub bind: String,
    pub port: u16,
    /// Ordner für die Läufe (je Lauf ein Unterordner mit Ergebnissen).
    pub jobs_dir: String,
    /// Zugangs-Token für die API; leer = ohne Anmeldung. Nur in `maigrate.local.toml`.
    pub token: String,
    /// Ordner, in denen die Oberfläche Zip-Dateien als Quelle anbietet (Unterordner bis Tiefe 3).
    /// Hochgeladene Zips liegen unter `<jobs_dir>/quellen`.
    pub quellen_ordner: Vec<String>,
    /// Grösste Zip-Datei beim Hochladen, in MB.
    pub max_upload_mb: u64,
    /// Ordner für die Todos der Anwendung. Andere Pfade setzt die Oberfläche.
    pub todos: String,
    /// Ordner für das Wissen der Anwendung (Markdown).
    pub wissen: String,
    /// Weitere Ordner mit Wissen, nur zum Lesen; gelten für alle Projekte.
    pub wissen_lesen: Vec<String>,
    /// Ordner, die `deploy/dienst.sh` zusätzlich in den Container einbindet, schreibbar.
    /// Nötig, wenn Todos oder Wissen ausserhalb des Programmordners liegen sollen.
    pub ordner: Vec<String>,
}

impl Default for Server {
    fn default() -> Self {
        Self {
            bind: "127.0.0.1".into(),
            port: 9030,
            jobs_dir: "maigrate-laeufe".into(),
            token: String::new(),
            quellen_ordner: Vec::new(),
            max_upload_mb: 500,
            todos: "docs/todos".into(),
            wissen: "docs/wissen".into(),
            wissen_lesen: Vec::new(),
            ordner: Vec::new(),
        }
    }
}

/// Teil der Quelle wählen. Muster gelten für den Pfad in der Quelle (mit `/`), ohne
/// Rücksicht auf Gross/klein. Ohne `*` und `?` ist ein Muster ein Ordner oder eine Datei
/// samt allem darunter, z. B. `1-Einzelobjekte/DB1`. Mit `*` (ohne `/`), `**` (alles) und `?`.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct SourceFilter {
    /// Nur diese Dateien; leer = alle.
    pub include: Vec<String>,
    /// Diese Dateien nicht, auch wenn `include` passt.
    pub exclude: Vec<String>,
    /// Nachlieferung (U9): weitere Zips oder Ordner mit Objekten, die im Export fehlen.
    /// Ihre Dateien kommen unter `zusatz/<name>/…` dazu; `include`/`exclude` gelten nicht.
    pub zusatz: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Target {
    /// Eltern-Datenbank, unter der maigrate die Ziel-Datenbanken anlegt.
    pub parent_database: String,
    /// Fehlt die Eltern-Datenbank, legt maigrate sie unter dieser Datenbank an.
    /// Leer: nicht anlegen, sondern abbrechen.
    pub parent_from: String,
    /// `PERM`-Platz der Eltern-Datenbank in Bytes, falls maigrate sie anlegt.
    pub parent_perm_space: u64,
    /// Präfix vor jedem Namen einer Ziel-Datenbank, z. B. `MG_`.
    pub database_prefix: String,
    /// `PERM`-Platz je Ziel-Datenbank in Bytes.
    pub perm_space: u64,
    /// Datenbank für die Prüfung (`maigrate check`), unter der Eltern-Datenbank.
    pub check_database: String,
    /// `PERM`-Platz der Prüf-Datenbank in Bytes.
    pub check_perm_space: u64,
    /// Nonunique Indizes (NUSI) anlegen. Standard: nein, sie kosten beim Laden und helfen selten.
    pub create_nusi: bool,
}

impl Default for Target {
    fn default() -> Self {
        Self {
            parent_database: "MAIGRATE".into(),
            parent_from: String::new(),
            parent_perm_space: 2_000_000_000,
            database_prefix: String::new(),
            perm_space: 100_000_000,
            check_database: "MAIGRATE_CHECK".into(),
            check_perm_space: 100_000_000,
            create_nusi: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Mcp {
    /// Endpunkt des Teradata-MCP-Servers (Streamable HTTP), z. B. `http://localhost:8001/mcp/`.
    pub url: String,
    /// Tool, das SQL ausführt.
    pub sql_tool: Option<String>,
    /// Wie viele Verbindungen Tabellen, Indizes und Constraints gleichzeitig senden.
    /// `1` = nacheinander. Views und Procedures gehen immer nacheinander (Abhängigkeiten, LLM).
    pub parallel: usize,
}

impl Default for Mcp {
    fn default() -> Self {
        Self {
            url: String::new(),
            sql_tool: None,
            parallel: 4,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RulesDir {
    /// Ordner mit rules.toml, reserved_words.txt und prompts/. Fehlt er, gelten die eingebauten Regeln.
    pub dir: String,
}

impl Default for RulesDir {
    fn default() -> Self {
        Self {
            dir: "rules".into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Llm {
    /// `ollama` (native API, Kontextgrösse einstellbar) oder `openai` (`/v1/chat/completions`).
    pub api: String,
    /// Basis-URL, z. B. `http://host:11434`. Leer: kein LLM, Views mit LLM-Bedarf bleiben offen.
    pub url: String,
    pub model: String,
    /// API-Key, falls der Endpunkt einen verlangt; wird als `Authorization: Bearer …` gesendet.
    /// Nur in `maigrate.local.toml` setzen, nie im Repo.
    pub api_key: String,
    pub temperature: f64,
    /// Kontextgrösse in Tokens (nur `ollama`).
    pub num_ctx: u32,
    /// Denkmodus des Modells (nur `ollama`). Aus ist schneller.
    pub think: bool,
    /// Wie lange Ollama das Modell nach dem Aufruf geladen hält (nur `ollama`).
    /// `-1` = immer, `0` = sofort entladen, sonst Dauer wie `30m`.
    pub keep_alive: String,
    pub timeout_secs: u64,
    /// Wie oft eine View nach einem Teradata-Fehler repariert wird.
    pub max_repairs: u32,
    /// Ordner für zwischengespeicherte Antworten.
    pub cache_dir: String,
    /// Darf das LLM Tabelleninhalte sehen (Tests, Vergleich, Chat)? Standard `false`:
    /// dann sperrt mAIgrate jeden solchen Aufruf. Code (DDL, Views, Procedures) geht immer.
    pub daten: bool,
    /// LLM-Fassungen von Views und Procedures nach dem Einspielen ein zweites Mal ans LLM
    /// geben: Ist sie fachlich gleich wie die Quelle? (U14). Nur Code. Standard `true`.
    pub review: bool,
    /// Gespeicherte Antworten nicht lesen (neu übersetzen auf Wunsch). Nicht aus der Datei.
    #[serde(skip)]
    pub fresh: bool,
    /// Ordner mit Markdown-Dateien; passende Abschnitte aus Seiten mit `ki: übersetzen` im Kopf
    /// gehen beim Übersetzen und Reparieren mit. Der Dienst setzt sie selbst (Anwendung und Projekt).
    pub wissen: Vec<String>,
    /// Dienst, der den Speicher der GPU auf dem LLM-Server meldet (`deploy/gpu_speicher.py`),
    /// z. B. `http://host:11435`. Leer: die Kopfleiste zeigt nur, was Ollama meldet.
    pub gpu_url: String,
}

impl Default for Llm {
    fn default() -> Self {
        Self {
            api: "ollama".into(),
            url: String::new(),
            model: String::new(),
            api_key: String::new(),
            temperature: 0.0,
            num_ctx: 32768,
            think: false,
            keep_alive: "-1".into(),
            timeout_secs: 600,
            max_repairs: 2,
            cache_dir: "target/llm-cache".into(),
            daten: false,
            review: true,
            fresh: false,
            wissen: Vec::new(),
            gpu_url: String::new(),
        }
    }
}

impl Mcp {
    pub fn sql_tool(&self) -> &str {
        self.sql_tool.as_deref().unwrap_or("base_readQuery")
    }
}

impl Config {
    /// Liest eine Datei.
    pub fn load(path: &Path) -> Result<Self> {
        Self::load_layered(&[path], &[])
    }

    /// Liest mehrere Dateien; spätere übersteuern frühere, Tabelle für Tabelle.
    /// `required` muss es geben, `optional` nur, falls vorhanden.
    pub fn load_layered(required: &[&Path], optional: &[&Path]) -> Result<Self> {
        let mut merged = toml::Table::new();
        for p in optional
            .iter()
            .filter(|p| p.exists())
            .chain(required.iter())
        {
            let text = std::fs::read_to_string(p)
                .with_context(|| format!("Konfiguration lesen: {}", p.display()))?;
            let t: toml::Table = toml::from_str(&text)
                .with_context(|| format!("Konfiguration ungültig: {}", p.display()))?;
            merge(&mut merged, t);
        }
        merged
            .try_into()
            .context("Konfiguration passt nicht zum erwarteten Aufbau")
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

fn merge(base: &mut toml::Table, over: toml::Table) {
    for (k, v) in over {
        match (base.get_mut(&k), v) {
            (Some(toml::Value::Table(b)), toml::Value::Table(o)) => merge(b, o),
            (_, v) => {
                base.insert(k, v);
            }
        }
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
        assert_eq!(c.target.perm_space, 100_000_000);
        assert_eq!(c.pi_override("db", "t"), Some(&vec!["A".to_string()]));
        assert_eq!(c.pi_override("DB", "U"), Some(&vec![]));
        assert_eq!(c.mcp.sql_tool(), "base_readQuery");
    }

    #[test]
    fn dateien_ueberlagern() {
        let dir = std::env::temp_dir().join(format!("maigrate-cfg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.toml");
        let b = dir.join("b.toml");
        std::fs::write(&a, "[target]\ndatabase_prefix = \"X_\"\nperm_space = 5\n").unwrap();
        std::fs::write(
            &b,
            "[target]\nperm_space = 7\n[mcp]\nurl = \"http://h/mcp/\"\n",
        )
        .unwrap();
        let c = Config::load_layered(&[&b], &[&a, &dir.join("fehlt.toml")]).unwrap();
        assert_eq!(c.target.database_prefix, "X_");
        assert_eq!(c.target.perm_space, 7);
        assert_eq!(c.mcp.url, "http://h/mcp/");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
