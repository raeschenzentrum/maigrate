//! Anbindung an ein lokales LLM: Text rein, SQL raus. Das LLM ruft keine Tools auf.
//!
//! Zwei Schnittstellen: die native Ollama-API (`/api/chat`, Kontextgrösse einstellbar)
//! und die OpenAI-kompatible (`/v1/chat/completions`). Antworten werden zwischengespeichert:
//! gleiche Anfrage, gleiche Antwort, kein zweiter Aufruf.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Laufende Anfragen ans LLM in diesem Prozess und Ende der letzten (Unix-Sekunden).
static LAUFEN: AtomicUsize = AtomicUsize::new(0);
static LETZTE: AtomicU64 = AtomicU64::new(0);

fn jetzt() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Zählt eine Anfrage, solange sie läuft.
struct Laeuft;
impl Laeuft {
    fn neu() -> Self {
        LAUFEN.fetch_add(1, Ordering::Relaxed);
        Laeuft
    }
}
impl Drop for Laeuft {
    fn drop(&mut self) {
        LAUFEN.fetch_sub(1, Ordering::Relaxed);
        LETZTE.store(jetzt(), Ordering::Relaxed);
    }
}

/// Laufende Anfragen ans LLM und Sekunden seit der letzten; `None`, wenn es noch keine gab.
/// Die Kopfleiste fragt den Speicher nur dann oft ab, wenn das LLM arbeitet.
pub fn aktivitaet() -> (usize, Option<u64>) {
    let l = LETZTE.load(Ordering::Relaxed);
    (
        LAUFEN.load(Ordering::Relaxed),
        (l > 0).then(|| jetzt().saturating_sub(l)),
    )
}

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::config::Llm as LlmConfig;
use crate::rules::book::{active, fill};
use crate::wissen::{Ki, Wissen};

/// Was ein Aufruf ans LLM schickt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inhalt {
    /// Nur Code: Quell-SQL, Ziel-SQL, Fehlermeldungen, Objektnamen.
    Code,
    /// Tabelleninhalte (Zeilen, Werte, Stichproben). Nur mit `[llm] daten = true`.
    Daten,
}

pub struct LlmClient {
    cfg: LlmConfig,
    agent: ureq::Agent,
    cache: PathBuf,
    wissen: Wissen,
    /// Anzahl echter Aufrufe (ohne Cache).
    pub calls: usize,
}

impl LlmClient {
    pub fn new(cfg: &LlmConfig) -> Result<Self> {
        if cfg.url.is_empty() || cfg.model.is_empty() {
            bail!("LLM nicht konfiguriert: [llm] url und model setzen");
        }
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(cfg.timeout_secs)))
            .http_status_as_error(false)
            .build()
            .into();
        let cache = PathBuf::from(&cfg.cache_dir);
        std::fs::create_dir_all(&cache)
            .with_context(|| format!("Cache-Ordner {}", cache.display()))?;
        Ok(Self {
            cfg: cfg.clone(),
            agent,
            cache,
            wissen: laden(&cfg.wissen),
            calls: 0,
        })
    }

    pub fn model(&self) -> &str {
        &self.cfg.model
    }

    /// Kontext mit passenden Abschnitten aus Seiten mit `ki: übersetzen`. Gesucht wird nach den Gründen bzw. dem
    /// Fehler und nach den Functions im Quell-Code.
    fn mit_wissen(&self, context: &str, anlass: &str, source_sql: &str) -> String {
        let frage = format!("{anlass} {}", functions(source_sql));
        let (t, _) = self.wissen.fuer_llm(&frage, 3, 3500, Ki::Uebersetzen);
        if t.is_empty() {
            return context.to_owned();
        }
        format!(
            "{context}\n\nNotes from the project's knowledge base. They may not apply. The rules \
             above and the names in the pre-translated statement always win:\n{t}"
        )
    }

    /// Erste Übersetzung einer View.
    pub fn translate_view(
        &mut self,
        source_sql: &str,
        rule_sql: &str,
        reasons: &[String],
        context: &str,
    ) -> Result<String> {
        let reasons = reasons.join("; ");
        let context = &self.mit_wissen(context, &reasons, source_sql);
        let user = fill(
            &active().prompts.view_translate,
            &[
                ("source_sql", source_sql),
                ("rule_sql", rule_sql),
                ("reasons", &reasons),
                ("context", context),
            ],
        );
        self.complete(Inhalt::Code, &active().prompts.system, &user)
    }

    /// Reparatur nach einem Teradata-Fehler.
    pub fn repair_view(
        &mut self,
        source_sql: &str,
        failed_sql: &str,
        error: &str,
        context: &str,
    ) -> Result<String> {
        let context = &self.mit_wissen(context, error, source_sql);
        let user = fill(
            &active().prompts.view_repair,
            &[
                ("error", error),
                ("failed_sql", failed_sql),
                ("source_sql", source_sql),
                ("context", context),
            ],
        );
        self.complete(Inhalt::Code, &active().prompts.system, &user)
    }

    /// Erste Übersetzung einer Procedure.
    pub fn translate_proc(
        &mut self,
        source_sql: &str,
        rule_sql: &str,
        reasons: &[String],
        context: &str,
    ) -> Result<String> {
        let reasons = reasons.join("; ");
        let context = &self.mit_wissen(context, &reasons, source_sql);
        let user = fill(
            &active().prompts.proc_translate,
            &[
                ("source_sql", source_sql),
                ("rule_sql", rule_sql),
                ("reasons", &reasons),
                ("context", context),
            ],
        );
        self.complete(Inhalt::Code, &active().prompts.proc_system, &user)
    }

    /// Reparatur einer Procedure nach einem Teradata-Fehler.
    pub fn repair_proc(
        &mut self,
        source_sql: &str,
        failed_sql: &str,
        error: &str,
        context: &str,
    ) -> Result<String> {
        let context = &self.mit_wissen(context, error, source_sql);
        let user = fill(
            &active().prompts.proc_repair,
            &[
                ("error", error),
                ("failed_sql", failed_sql),
                ("source_sql", source_sql),
                ("context", context),
            ],
        );
        self.complete(Inhalt::Code, &active().prompts.proc_system, &user)
    }

    /// Fachliche Prüfung: Quelle und Teradata-Fassung, Antwort als Text (`GLEICH` oder
    /// Zeilen `ABWEICHUNG: …`). Nur Code.
    pub fn review(&mut self, source_sql: &str, target_sql: &str) -> Result<String> {
        let user = fill(
            &active().prompts.review,
            &[("source_sql", source_sql), ("target_sql", target_sql)],
        );
        self.complete_raw(Inhalt::Code, "You review SQL translations.", &user, false)
    }

    /// Chat zu einem Lauf (C1): Antwort als Text. Nur Code (Status, Namen, Fehler).
    pub fn chat(&mut self, system: &str, user: &str) -> Result<String> {
        self.complete_raw(Inhalt::Code, system, user, false)
    }

    /// Freie Anfrage mit Inhaltsangabe, z. B. für Tests und Vergleich (T3/T4) oder den Chat.
    /// Mit `Inhalt::Daten` nur bei `[llm] daten = true`.
    pub fn ask(&mut self, inhalt: Inhalt, system: &str, user: &str) -> Result<String> {
        self.complete(inhalt, system, user)
    }

    fn complete(&mut self, inhalt: Inhalt, system: &str, user: &str) -> Result<String> {
        self.complete_raw(inhalt, system, user, true)
    }

    /// `sql`: Antwort auf den SQL-Block kürzen; sonst Text ohne Denkteil.
    fn complete_raw(
        &mut self,
        inhalt: Inhalt,
        system: &str,
        user: &str,
        sql: bool,
    ) -> Result<String> {
        // Sperre vor Cache und Netz: auch eine gespeicherte Antwort zu Daten gibt es dann nicht.
        if inhalt == Inhalt::Daten && !self.cfg.daten {
            bail!(
                "LLM-Aufruf mit Tabelleninhalten gesperrt ([llm] daten = false). \
                 Freigeben nur, wenn die Daten das LLM sehen dürfen."
            );
        }
        let key = format!(
            "{:016x}",
            fnv1a(&format!(
                "{}\u{0}{}\u{0}{}\u{0}{user}",
                self.cfg.api, self.cfg.model, system
            ))
        );
        let file = self.cache.join(format!("{key}.txt"));
        if !self.cfg.fresh
            && let Ok(hit) = std::fs::read_to_string(&file)
        {
            return Ok(hit);
        }
        let text = match self.cfg.api.as_str() {
            "ollama" => self.ollama(system, user)?,
            "openai" => self.openai(system, user)?,
            other => bail!("[llm] api = \"{other}\" unbekannt (ollama oder openai)"),
        };
        self.calls += 1;
        if !sql {
            let t = match text.rfind("</think>") {
                Some(i) => &text[i + 8..],
                None => &text[..],
            };
            let t = t.trim().to_owned();
            let _ = std::fs::write(&file, &t);
            return Ok(t);
        }
        let sql = extract_sql(&text);
        if sql.is_empty() {
            bail!(
                "LLM-Antwort ohne SQL: {}",
                text.chars().take(200).collect::<String>()
            );
        }
        let _ = std::fs::write(&file, &sql);
        Ok(sql)
    }

    fn post(&self, path: &str, body: Value) -> Result<Value> {
        let _laeuft = Laeuft::neu();
        let url = format!("{}{path}", self.cfg.url.trim_end_matches('/'));
        let mut req = self
            .agent
            .post(&url)
            .header("Content-Type", "application/json");
        if !self.cfg.api_key.is_empty() {
            req = req.header("Authorization", &format!("Bearer {}", self.cfg.api_key));
        }
        let mut resp = req
            .send(body.to_string())
            .with_context(|| format!("LLM nicht erreichbar: {url}"))?;
        let status = resp.status();
        let text = resp
            .body_mut()
            .read_to_string()
            .context("LLM-Antwort lesen")?;
        if !status.is_success() {
            bail!(
                "LLM antwortet mit HTTP {status}: {}",
                text.chars().take(300).collect::<String>()
            );
        }
        serde_json::from_str(&text).context("LLM-Antwort ist kein JSON")
    }

    fn ollama(&self, system: &str, user: &str) -> Result<String> {
        let v = self.post(
            "/api/chat",
            json!({
                "model": self.cfg.model,
                "stream": false,
                "think": self.cfg.think,
                "keep_alive": keep_alive(&self.cfg.keep_alive),
                "options": {"temperature": self.cfg.temperature, "num_ctx": self.cfg.num_ctx},
                "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}]
            }),
        )?;
        Ok(v["message"]["content"]
            .as_str()
            .unwrap_or_default()
            .to_owned())
    }

    fn openai(&self, system: &str, user: &str) -> Result<String> {
        let v = self.post(
            "/v1/chat/completions",
            json!({
                "model": self.cfg.model,
                "temperature": self.cfg.temperature,
                "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}]
            }),
        )?;
        Ok(v["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or_default()
            .to_owned())
    }
}

fn laden(ordner: &[String]) -> Wissen {
    let o: Vec<(String, PathBuf)> = ordner
        .iter()
        .map(|p| {
            let p = PathBuf::from(p);
            let n = p.file_name().unwrap_or_default().to_string_lossy();
            (n.into_owned(), p)
        })
        .collect();
    Wissen::laden(&o)
}

/// Namen vor einer Klammer, jeder einmal: `CONVERT DATEDIFF …`.
fn functions(sql: &str) -> String {
    let mut l: Vec<String> = Vec::new();
    let mut wort = String::new();
    for c in sql.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            wort.push(c.to_ascii_uppercase());
            continue;
        }
        if c == '(' && wort.len() > 2 && !l.contains(&wort) {
            l.push(wort.clone());
        }
        wort.clear();
    }
    l.join(" ")
}

/// Ollama will eine Zahl (Sekunden, `-1` = immer) oder eine Dauer wie `30m`.
/// Speicher des Modells laut Ollama (`/api/ps`): `bytes` gesamt, `vram` davon auf der GPU,
/// `kontext` in Tokens, `datei` Grösse des Modells auf der Platte. Ollama zählt Gewichte, die es
/// aus der Datei einblendet, nicht immer mit; dann ist `bytes` viel kleiner als `datei`. `Null` bei anderen Schnittstellen; `geladen: false`, wenn das Modell
/// gerade nicht im Speicher ist.
pub fn speicher(cfg: &LlmConfig) -> Result<Value> {
    if cfg.url.is_empty() || cfg.api != "ollama" {
        return Ok(Value::Null);
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(3)))
        .build()
        .into();
    let hole = |pfad: &str| -> Result<Value> {
        let url = format!("{}{pfad}", cfg.url.trim_end_matches('/'));
        let text = agent
            .get(&url)
            .call()
            .with_context(|| format!("LLM nicht erreichbar: {url}"))?
            .body_mut()
            .read_to_string()?;
        Ok(serde_json::from_str(&text)?)
    };
    let modell = |v: &Value| {
        v["models"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|m| m["name"] == cfg.model.as_str() || m["model"] == cfg.model.as_str())
            .cloned()
    };
    let datei = hole("/api/tags")
        .ok()
        .and_then(|v| modell(&v))
        .map_or(Value::Null, |m| m["size"].clone());
    let mut v = match modell(&hole("/api/ps")?) {
        Some(m) => json!({
            "geladen": true,
            "bytes": m["size"],
            "vram": m["size_vram"],
            "kontext": m["context_length"],
            "datei": datei,
        }),
        None => json!({"geladen": false, "datei": datei}),
    };
    // Ollama zählt auf manchen GPUs zu wenig; der echte Wert kommt vom Server selbst
    if !cfg.gpu_url.is_empty() {
        v["gpu"] = agent
            .get(&cfg.gpu_url)
            .call()
            .ok()
            .and_then(|mut r| r.body_mut().read_to_string().ok())
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map_or(Value::Null, |g| g["karten"].clone());
    }
    Ok(v)
}

fn keep_alive(v: &str) -> Value {
    match v.trim().parse::<i64>() {
        Ok(n) => json!(n),
        Err(_) => json!(v.trim()),
    }
}

/// SQL aus der Antwort: Denkteil weg, erster ```sql-Block, `;` am Ende weg.
pub fn extract_sql(text: &str) -> String {
    let t = match text.rfind("</think>") {
        Some(i) => &text[i + 8..],
        None => text,
    };
    let body = if let Some(i) = t.find("```") {
        let rest = &t[i + 3..];
        let rest = rest
            .strip_prefix("sql")
            .or_else(|| rest.strip_prefix("SQL"))
            .unwrap_or(rest);
        match rest.find("```") {
            Some(j) => &rest[..j],
            None => rest,
        }
    } else {
        t
    };
    body.trim().trim_end_matches(';').trim().to_owned()
}

/// Stabiler Hash für Cache-Dateinamen und Prüfsummen.
pub(crate) fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daten_gesperrt_ohne_freigabe() {
        let dir = std::env::temp_dir().join("maigrate-llm-sperre");
        let cfg = LlmConfig {
            url: "http://127.0.0.1:9".into(),
            model: "m".into(),
            cache_dir: dir.display().to_string(),
            ..Default::default()
        };
        let mut c = LlmClient::new(&cfg).unwrap();
        let e = c.ask(Inhalt::Daten, "s", "u").unwrap_err().to_string();
        assert!(e.contains("gesperrt"), "{e}");
        assert_eq!(c.calls, 0);
        // Mit Freigabe geht der Aufruf ans Netz (hier: nicht erreichbar)
        let mut c = LlmClient::new(&LlmConfig { daten: true, ..cfg }).unwrap();
        let e = c.ask(Inhalt::Daten, "s", "u").unwrap_err().to_string();
        assert!(!e.contains("gesperrt"), "{e}");
    }

    #[test]
    fn wissen_im_kontext() {
        let dir = std::env::temp_dir().join(format!("maigrate-llm-wissen-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("w")).unwrap();
        std::fs::write(
            dir.join("w/a.md"),
            "---\nki: übersetzen\n---\n# DATEDIFF\n\nDATEDIFF zählt Grenzen.\n",
        )
        .unwrap();
        let cfg = LlmConfig {
            url: "http://127.0.0.1:9".into(),
            model: "m".into(),
            cache_dir: dir.join("cache").display().to_string(),
            wissen: vec![dir.join("w").display().to_string()],
            ..Default::default()
        };
        let c = LlmClient::new(&cfg).unwrap();
        let k = c.mit_wissen("K", "", "SELECT Datediff(day, a, c) FROM t");
        assert!(k.starts_with("K\n") && k.contains("DATEDIFF zählt Grenzen."));
        assert_eq!(c.mit_wissen("K", "", "SELECT LEN(a)"), "K");
        assert_eq!(functions("LEN(LEN(y)), a.Upper(x)"), "LEN UPPER");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn sql_aus_antwort() {
        assert_eq!(
            extract_sql(
                "<think>hm</think>\nHier:\n```sql\nREPLACE VIEW a.b AS SELECT 1 FROM t;\n```\nfertig"
            ),
            "REPLACE VIEW a.b AS SELECT 1 FROM t"
        );
        assert_eq!(
            extract_sql("REPLACE VIEW a.b AS SELECT 1;"),
            "REPLACE VIEW a.b AS SELECT 1"
        );
        assert_ne!(fnv1a("a"), fnv1a("b"));
        assert_eq!(keep_alive("-1"), json!(-1));
        assert_eq!(keep_alive("30m"), json!("30m"));
    }
}
