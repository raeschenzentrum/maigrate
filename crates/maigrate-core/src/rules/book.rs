//! Regelwerk aus Dateien: `rules.toml`, `reserved_words.txt`, `prompts/*.txt`.
//!
//! Die eingebaute Fassung ist Rückfall. Dateien im Regel-Ordner überlagern sie:
//! `rules.toml` Schlüssel für Schlüssel, die Textdateien ganz.
//! Fest im Code bleibt: Text-Typen bekommen immer `CHARACTER SET UNICODE`.

use std::cell::Cell;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

/// Eingebaute Dateien: (relativer Pfad, Inhalt).
pub const BUILTIN: &[(&str, &str)] = &[
    ("rules.toml", include_str!("../../rules/rules.toml")),
    (
        "reserved_words.txt",
        include_str!("../../rules/reserved_words.txt"),
    ),
    (
        "prompts/system.txt",
        include_str!("../../rules/prompts/system.txt"),
    ),
    (
        "prompts/view_translate.txt",
        include_str!("../../rules/prompts/view_translate.txt"),
    ),
    (
        "prompts/view_repair.txt",
        include_str!("../../rules/prompts/view_repair.txt"),
    ),
    (
        "prompts/proc_system.txt",
        include_str!("../../rules/prompts/proc_system.txt"),
    ),
    (
        "prompts/proc_translate.txt",
        include_str!("../../rules/prompts/proc_translate.txt"),
    ),
    (
        "prompts/proc_repair.txt",
        include_str!("../../rules/prompts/proc_repair.txt"),
    ),
    (
        "prompts/review.txt",
        include_str!("../../rules/prompts/review.txt"),
    ),
    (
        "prompts/beschreibung_system.txt",
        include_str!("../../rules/prompts/beschreibung_system.txt"),
    ),
    (
        "prompts/beschreibung_erstellen.txt",
        include_str!("../../rules/prompts/beschreibung_erstellen.txt"),
    ),
    (
        "prompts/beschreibung_pruefen.txt",
        include_str!("../../rules/prompts/beschreibung_pruefen.txt"),
    ),
];

fn builtin(name: &str) -> &'static str {
    BUILTIN
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, t)| *t)
        .unwrap_or_default()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleFile {
    pub types: BTreeMap<String, TypeRule>,
    pub defaults: DefaultRules,
    pub collation: CollationRules,
    pub primary_index: PiRules,
    pub names: NameRules,
    pub view: ViewRuleFile,
    pub procedure: ProcRuleFile,
    /// Ersatz für Objekte, die im Export fehlen (U9). Schlüssel `DB.schema.NAME` oder `NAME`.
    #[serde(default)]
    pub missing: BTreeMap<String, MissingRule>,
}

/// Ersatz für ein fehlendes Objekt: ein anderes Objekt aus dem Bestand (`target`) oder,
/// für eine Function, ein Ausdruck statt des Aufrufs (`sql`, Argumente `{1}`, `{2}` …).
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct MissingRule {
    /// `DB.schema.NAME` eines Objekts aus dem Bestand.
    pub target: Option<String>,
    /// Teradata-Ausdruck statt des Function-Aufrufs.
    pub sql: Option<String>,
    /// Begründung, für den Bericht.
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct TypeRule {
    pub alias: Option<String>,
    pub sql: Option<String>,
    pub defaults: Vec<u32>,
    pub text: bool,
    pub max: Option<MaxRule>,
    pub clamp: Option<u32>,
    pub timestamp: bool,
    pub date: bool,
    pub lob: bool,
    pub bit_check: bool,
    pub note: Option<String>,
    pub warning: Option<String>,
    pub manual: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct MaxRule {
    pub sql: String,
    pub note: Option<String>,
    pub lob: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefaultRules {
    pub current_time: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollationRules {
    pub case_specific: Vec<String>,
    pub not_case_specific: Vec<String>,
    pub default_case_insensitive: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PiRule {
    PrimaryKey,
    UniqueConstraint,
    UniqueIndex,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PiRules {
    pub order: Vec<PiRule>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NameRules {
    pub reserved_suffix: String,
    pub max_length: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewRuleFile {
    pub table_hints: Vec<String>,
    pub drop_top_100_percent: bool,
    pub functions: BTreeMap<String, FunctionRule>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProcRuleFile {
    pub param_prefix: String,
    pub var_prefix: String,
    pub drop_set_options: Vec<String>,
    pub drop_print: bool,
    #[serde(default)]
    pub calls: BTreeMap<String, CallRule>,
}

/// Regel für den Aufruf einer anderen Procedure.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallRule {
    /// `drop` oder `call`
    pub action: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct FunctionRule {
    pub rename: Option<String>,
    pub template: Option<String>,
    pub args: Option<usize>,
    pub cases: Vec<FunctionCase>,
    pub llm: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FunctionCase {
    /// Argument ab 1.
    pub arg: usize,
    pub values: Vec<String>,
    pub template: String,
    /// Weitere Bedingungen, alle müssen passen (z. B. Typ und Stil bei `CONVERT`).
    #[serde(default)]
    pub and: Vec<FunctionCond>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FunctionCond {
    /// Argument ab 1.
    pub arg: usize,
    pub values: Vec<String>,
}

/// Prompts fürs LLM. Platzhalter: `{{name}}`.
#[derive(Debug, Clone)]
pub struct Prompts {
    pub system: String,
    pub view_translate: String,
    pub view_repair: String,
    pub proc_system: String,
    pub proc_translate: String,
    pub proc_repair: String,
    /// Fachliche Prüfung einer LLM-Fassung gegen die Quelle (U14).
    pub review: String,
    /// Beschreibung je Objekt (F22): Rolle, erstellen, prüfen.
    pub beschreibung_system: String,
    pub beschreibung_erstellen: String,
    pub beschreibung_pruefen: String,
}

/// Das geladene Regelwerk.
#[derive(Debug, Clone)]
pub struct RuleBook {
    pub file: RuleFile,
    pub reserved: HashSet<String>,
    pub prompts: Prompts,
    /// Woher die Regeln kommen, für Bericht und Konsole.
    pub source: String,
}

impl RuleBook {
    /// Nur die eingebaute Fassung.
    pub fn builtin() -> Self {
        Self::load(None).expect("eingebaute Regeln sind gültig")
    }

    /// Eingebaute Fassung, überlagert mit den Dateien aus `dir` (falls vorhanden).
    pub fn load(dir: Option<&Path>) -> Result<Self> {
        let mut used: Vec<String> = Vec::new();
        let read = |name: &str, used: &mut Vec<String>| -> Result<Option<String>> {
            let Some(d) = dir else { return Ok(None) };
            let p: PathBuf = d.join(name);
            if p.exists() {
                used.push(name.to_owned());
                return Ok(Some(
                    std::fs::read_to_string(&p)
                        .with_context(|| format!("Regeldatei lesen: {}", p.display()))?,
                ));
            }
            Ok(None)
        };

        let mut table: toml::Table =
            toml::from_str(builtin("rules.toml")).context("eingebaute rules.toml")?;
        if let Some(text) = read("rules.toml", &mut used)? {
            let over: toml::Table = toml::from_str(&text).context("rules.toml ungültig")?;
            merge(&mut table, over);
        }
        let file: RuleFile = table
            .try_into()
            .context("rules.toml passt nicht zum erwarteten Aufbau")?;
        validate(&file)?;

        let words = read("reserved_words.txt", &mut used)?
            .unwrap_or_else(|| builtin("reserved_words.txt").to_owned());
        let reserved = words
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(str::to_uppercase)
            .collect();
        let prompt = |name: &str, used: &mut Vec<String>| -> Result<String> {
            Ok(read(name, used)?
                .unwrap_or_else(|| builtin(name).to_owned())
                .trim_end()
                .to_owned())
        };
        let prompts = Prompts {
            system: prompt("prompts/system.txt", &mut used)?,
            view_translate: prompt("prompts/view_translate.txt", &mut used)?,
            view_repair: prompt("prompts/view_repair.txt", &mut used)?,
            proc_system: prompt("prompts/proc_system.txt", &mut used)?,
            proc_translate: prompt("prompts/proc_translate.txt", &mut used)?,
            proc_repair: prompt("prompts/proc_repair.txt", &mut used)?,
            review: prompt("prompts/review.txt", &mut used)?,
            beschreibung_system: prompt("prompts/beschreibung_system.txt", &mut used)?,
            beschreibung_erstellen: prompt("prompts/beschreibung_erstellen.txt", &mut used)?,
            beschreibung_pruefen: prompt("prompts/beschreibung_pruefen.txt", &mut used)?,
        };
        let source = match (dir, used.is_empty()) {
            (Some(d), false) => format!("{} ({}), Rest eingebaut", d.display(), used.join(", ")),
            _ => "eingebaut".into(),
        };
        Ok(Self {
            file,
            reserved,
            prompts,
            source,
        })
    }

    pub fn type_rule(&self, name: &str) -> Option<&TypeRule> {
        let mut r = self.file.types.get(name)?;
        // Aliasse höchstens ein paar Stufen tief
        for _ in 0..5 {
            match &r.alias {
                Some(a) => r = self.file.types.get(a)?,
                None => return Some(r),
            }
        }
        None
    }

    /// Ersatz-Regel für ein fehlendes Objekt: zuerst `DB.schema.NAME`, dann `NAME`.
    pub fn missing_rule(&self, db: &str, schema: &str, name: &str) -> Option<&MissingRule> {
        let full = format!("{db}.{schema}.{name}");
        let m = &self.file.missing;
        m.iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(&full))
            .or_else(|| m.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)))
            .map(|(_, v)| v)
    }

    pub fn call_rule(&self, name: &str) -> Option<&CallRule> {
        self.file
            .procedure
            .calls
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v)
    }

    pub fn function(&self, name: &str) -> Option<&FunctionRule> {
        self.file
            .view
            .functions
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v)
    }
}

/// Fest: kein CHARACTER SET und kein LATIN im Regelwerk (ausser `LATIN_TO_UNICODE` in Funktionen).
fn validate(f: &RuleFile) -> Result<()> {
    for (name, t) in &f.types {
        let texts = [t.sql.as_deref(), t.max.as_ref().map(|m| m.sql.as_str())];
        for s in texts.into_iter().flatten() {
            let u = s.to_uppercase();
            if u.contains("LATIN") {
                bail!("rules.toml, types.{name}: LATIN ist nicht erlaubt; Text ist immer UNICODE");
            }
            if u.contains("CHARACTER SET") {
                bail!(
                    "rules.toml, types.{name}: CHARACTER SET setzt maigrate selbst (immer UNICODE); «text = true» verwenden"
                );
            }
        }
        if let Some(a) = &t.alias
            && !f.types.contains_key(a)
        {
            bail!("rules.toml, types.{name}: alias «{a}» gibt es nicht");
        }
    }
    for (name, r) in &f.view.functions {
        for s in r.template.iter().chain(r.cases.iter().map(|c| &c.template)) {
            // Erlaubt ist nur die Umwandlung nach UNICODE (`TRANSLATE(… USING LATIN_TO_UNICODE)`)
            if s.to_uppercase()
                .replace("LATIN_TO_UNICODE", "")
                .contains("LATIN")
            {
                bail!("rules.toml, view.functions.{name}: LATIN ist nicht erlaubt");
            }
        }
    }
    for (name, c) in &f.procedure.calls {
        if c.action != "drop" && c.action != "call" {
            bail!("rules.toml, procedure.calls.{name}: action muss «drop» oder «call» sein");
        }
    }
    if f.names.max_length == 0 || f.names.max_length > 128 {
        bail!("rules.toml, names.max_length: Teradata erlaubt 1 bis 128");
    }
    Ok(())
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

/// Setzt `{{name}}` in einer Vorlage.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut s = template.to_owned();
    for (k, v) in values {
        s = s.replace(&format!("{{{{{k}}}}}"), v);
    }
    s
}

// Das aktive Regelwerk. Neu laden (C2: Entscheid aus dem Chat) ersetzt den Verweis; die
// alte Fassung bleibt im Speicher, weil laufende Übersetzungen sie noch lesen können.
// Das kostet je Neuladen einige KB und kommt selten vor.
static ACTIVE: RwLock<Option<&'static RuleBook>> = RwLock::new(None);

thread_local! {
    /// Regelwerk nur für diesen Thread (Projekte im Dienst); geht dem gemeinsamen vor.
    static EIGENES: Cell<Option<&'static RuleBook>> = const { Cell::new(None) };
}

/// Regelwerk für diesen Thread setzen; `None` heisst wieder das gemeinsame. Wer selber Threads
/// startet, gibt [`active`] an sie weiter.
pub fn fuer_thread(r: Option<&'static RuleBook>) {
    EIGENES.with(|e| e.set(r));
}

/// Setzt das Regelwerk. Ein zweiter Aufruf ersetzt es (für neue Übersetzungen). Hat der
/// Thread ein eigenes, ersetzt der Aufruf nur dieses.
pub fn install(r: RuleBook) -> Result<()> {
    let r: &'static RuleBook = Box::leak(Box::new(r));
    if EIGENES.with(Cell::get).is_some() {
        fuer_thread(Some(r));
    } else {
        *ACTIVE.write().unwrap() = Some(r);
    }
    Ok(())
}

/// Das aktive Regelwerk; ohne `install` die eingebaute Fassung.
pub fn active() -> &'static RuleBook {
    if let Some(r) = EIGENES.with(Cell::get) {
        return r;
    }
    if let Some(r) = *ACTIVE.read().unwrap() {
        return r;
    }
    let mut w = ACTIVE.write().unwrap();
    w.get_or_insert_with(|| Box::leak(Box::new(RuleBook::builtin())))
}

/// Setzt oder ersetzt einen Abschnitt in `<dir>/rules.toml` (C2), z. B.
/// `[procedure.calls.NAME]` mit `body` = Zeilen `schluessel = wert`. Kommentare und alles
/// andere in der Datei bleiben. Davor kommt `comment` als Kommentarzeile. Ist die Datei
/// danach ungültig, bleibt die alte Fassung. Lädt das Regelwerk neu.
pub fn set_rule_block(dir: &Path, header: &str, body: &str, comment: &str) -> Result<()> {
    std::fs::create_dir_all(dir).with_context(|| format!("Regel-Ordner {}", dir.display()))?;
    let p = dir.join("rules.toml");
    let old = std::fs::read_to_string(&p).unwrap_or_default();
    let head = format!("[{header}]");
    let lines: Vec<&str> = old.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.trim().eq_ignore_ascii_case(&head));
    let block = format!(
        "# {}\n{head}\n{}\n",
        comment.replace('\n', " "),
        body.trim_end()
    );
    let new = match start {
        Some(s) => {
            // Ende: nächste Kopfzeile; Kommentare direkt davor gehören zum nächsten Abschnitt
            let mut e = lines[s + 1..]
                .iter()
                .position(|l| l.trim_start().starts_with('['))
                .map(|k| s + 1 + k)
                .unwrap_or(lines.len());
            while e > s + 1
                && (lines[e - 1].trim().starts_with('#') || lines[e - 1].trim().is_empty())
            {
                e -= 1;
            }
            let mut out: Vec<String> = lines[..s].iter().map(|l| l.to_string()).collect();
            out.push(block.trim_end().to_owned());
            out.extend(lines[e..].iter().map(|l| l.to_string()));
            out.join("\n") + "\n"
        }
        None => {
            let mut s = old.clone();
            if !s.is_empty() && !s.ends_with("\n\n") {
                s.push_str(if s.ends_with('\n') { "\n" } else { "\n\n" });
            }
            s + &block
        }
    };
    std::fs::write(&p, &new).with_context(|| format!("{} schreiben", p.display()))?;
    match RuleBook::load(Some(dir)) {
        Ok(rb) => install(rb),
        Err(e) => {
            let _ = std::fs::write(&p, &old);
            Err(e.context("Regel nicht übernommen, Datei unverändert"))
        }
    }
}

/// Schreibt die eingebaute Fassung in einen Ordner.
pub fn export(dir: &Path, force: bool) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for (name, _) in BUILTIN {
        let p = dir.join(name);
        if p.exists() && !force {
            bail!("{} besteht schon; --force zum Überschreiben", p.display());
        }
        out.push(p);
    }
    for (p, (_, text)) in out.iter().zip(BUILTIN) {
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(p, text)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn regel_block_setzen() {
        let d = std::env::temp_dir().join(format!("maigrate-regeln-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            d.join("rules.toml"),
            "# Kopf bleibt\n[procedure.calls.ZZ_A]\naction = \"drop\"\nnote = \"vorläufig\"\n\n# zu B\n[procedure.calls.ZZ_B]\naction = \"drop\"\n",
        )
        .unwrap();
        set_rule_block(
            &d,
            "procedure.calls.ZZ_A",
            "action = \"call\"\n",
            "Entscheid",
        )
        .unwrap();
        set_rule_block(&d, "missing.\"ZZ_F\"", "sql = \"0\"\n", "Ersatz").unwrap();
        let t = std::fs::read_to_string(d.join("rules.toml")).unwrap();
        assert!(
            t.starts_with(
                "# Kopf bleibt\n# Entscheid\n[procedure.calls.ZZ_A]\naction = \"call\"\n"
            ),
            "{t}"
        );
        assert!(t.contains("# zu B\n[procedure.calls.ZZ_B]"), "{t}");
        assert!(!t.contains("vorläufig"), "{t}");
        assert!(
            t.ends_with("# Ersatz\n[missing.\"ZZ_F\"]\nsql = \"0\"\n"),
            "{t}"
        );
        assert_eq!(active().call_rule("ZZ_A").unwrap().action, "call");
        // ungültig: Datei bleibt
        assert!(set_rule_block(&d, "procedure.calls.ZZ_C", "falsch = 1\n", "x").is_err());
        assert_eq!(std::fs::read_to_string(d.join("rules.toml")).unwrap(), t);
        let _ = std::fs::remove_dir_all(&d);
    }

    use super::*;

    #[test]
    fn regelwerk_je_thread() {
        let mut r = RuleBook::builtin();
        r.source = "nur hier".into();
        let r: &'static RuleBook = Box::leak(Box::new(r));
        fuer_thread(Some(r));
        assert_eq!(active().source, "nur hier");
        let s = std::thread::spawn(|| active().source.clone());
        assert_ne!(s.join().unwrap(), "nur hier");
        fuer_thread(None);
        assert_ne!(active().source, "nur hier");
    }

    #[test]
    fn eingebaut_gueltig() {
        let r = RuleBook::builtin();
        assert_eq!(
            r.type_rule("nvarchar").unwrap().sql.as_deref(),
            Some("VARCHAR({1})")
        );
        assert!(r.reserved.contains("DATE"));
        assert!(r.prompts.system.starts_with("You translate"));
        assert_eq!(r.source, "eingebaut");
    }

    #[test]
    fn ueberlagern_und_latin_verboten() {
        let dir = std::env::temp_dir().join(format!("maigrate-rules-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("prompts")).unwrap();
        std::fs::write(dir.join("rules.toml"), "[types.money]\nsql = \"DECIMAL(18,2)\"\n[names]\nreserved_suffix = \"_X\"\nmax_length = 128\n").unwrap();
        std::fs::write(dir.join("prompts/system.txt"), "Sei kurz.\n").unwrap();
        let r = RuleBook::load(Some(&dir)).unwrap();
        assert_eq!(
            r.type_rule("money").unwrap().sql.as_deref(),
            Some("DECIMAL(18,2)")
        );
        assert_eq!(r.type_rule("bit").unwrap().sql.as_deref(), Some("BYTEINT"));
        assert_eq!(r.file.names.reserved_suffix, "_X");
        assert_eq!(r.prompts.system, "Sei kurz.");
        assert!(r.source.contains("rules.toml"));

        std::fs::write(
            dir.join("rules.toml"),
            "[types.char]\nsql = \"CHAR({1}) CHARACTER SET LATIN\"\n",
        )
        .unwrap();
        assert!(
            RuleBook::load(Some(&dir))
                .unwrap_err()
                .to_string()
                .contains("LATIN")
        );
        std::fs::write(
            dir.join("rules.toml"),
            "[types.char]\nsql = \"CHAR({1}) CHARACTER SET UNICODE\"\n",
        )
        .unwrap();
        assert!(RuleBook::load(Some(&dir)).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn vorlage_fuellen() {
        assert_eq!(
            fill("A {{x}} B {{y}}", &[("x", "1"), ("y", "2")]),
            "A 1 B 2"
        );
    }
}
