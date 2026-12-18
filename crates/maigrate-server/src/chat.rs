//! Chat zu einem Lauf (C1) und Entscheide in die lokalen Regeln (C2).
//!
//! Drei Teile:
//! - **Rückfragen:** mAIgrate stellt sie selbst, aus Regeln und Ergebnissen des Laufs
//!   (vorläufig weggelassene Aufrufe, fehlende Procedures und Functions, LLM-Fassungen mit
//!   Befund, Objekte mit Fehler). Jede hat Antworten als Knöpfe.
//! - **Fragen an mAIgrate:** freier Text. «status» beantwortet mAIgrate selbst, den Rest das
//!   LLM mit dem Stand des Laufs. Das LLM schlägt Aktionen nur vor.
//! - **Aktionen:** laufen erst auf Klick. Regel-Entscheide schreibt mAIgrate in die lokale
//!   `rules.toml` und lädt die Regeln neu; der nächste Lauf kennt sie. Neu übersetzen startet
//!   einen gezielten Lauf nur für die gewählten Objekte.
//!
//! Ans LLM geht nur Code: Status, Objektnamen, Fehlermeldungen, Fragen. Keine Tabelleninhalte.

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Result, bail};
use maigrate_core::llm::LlmClient;
use maigrate_core::rules::book;
use serde_json::{Value, json};

use super::{Job, JobRequest, Shared, now};

/// Verlauf und erledigte Rückfragen eines Laufs, in `<lauf>/chat.json`.
fn load(sh: &Shared, id: u64) -> Value {
    std::fs::read_to_string(sh.job_dir(id).join("chat.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({"verlauf": [], "erledigt": []}))
}

fn store(sh: &Shared, id: u64, v: &Value) {
    let _ = std::fs::write(
        sh.job_dir(id).join("chat.json"),
        serde_json::to_string_pretty(v).unwrap_or_default(),
    );
}

fn push(sh: &Shared, id: u64, entry: Value) {
    let mut c = load(sh, id);
    if let Some(a) = c["verlauf"].as_array_mut() {
        a.push(entry);
    }
    store(sh, id, &c);
}

fn result_json(sh: &Shared, id: u64, name: &str) -> Option<Value> {
    let p = sh.job_dir(id).join("ergebnis").join(name);
    serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()
}

/// Name für einen Regel-Schlüssel: nur Zeichen, die in Objektnamen vorkommen.
fn safe_name(n: &str) -> Option<&str> {
    let ok = !n.is_empty()
        && n.len() <= 200
        && n.chars()
            .all(|c| c.is_alphanumeric() || "_.$#@ -".contains(c));
    ok.then_some(n)
}

fn toml_str(s: &str) -> String {
    toml::Value::String(s.to_owned()).to_string()
}

fn vorlaeufig(note: &str) -> bool {
    let n = note.to_lowercase();
    n.contains("vorläufig") || n.contains("entscheid offen")
}

/// Rückfragen zu einem Lauf, ohne die erledigten.
pub fn fragen(sh: &Shared, job: &Job) -> Vec<Value> {
    let rb = book::active();
    let mut out: Vec<Value> = Vec::new();
    // 1. Aufrufe, die vorläufig wegfallen
    for (name, r) in &rb.file.procedure.calls {
        let note = r.note.clone().unwrap_or_default();
        if r.action == "drop" && vorlaeufig(&note) {
            out.push(json!({
                "id": format!("call:{}", name.to_uppercase()),
                "art": "aufruf",
                "titel": format!("Aufruf {name}"),
                "text": format!("Wird vorläufig weggelassen: {note}. Wie entscheidest Du?"),
                "optionen": [
                    {"label": "Weglassen bestätigen", "aktion": {"art": "regel_call", "name": name, "action": "drop"}, "eingabe": "note"},
                    {"label": "Nachliefern", "aktion": {"art": "regel_call", "name": name, "action": "call", "note": "wird nachgeliefert"}},
                ],
            }));
        }
    }
    // 2. Fehlende Objekte aus dem Lauf, nach Wirkung
    if let Some(Value::Array(miss)) = result_json(sh, job.id, "fehlende_objekte.json") {
        let mut n_func = 0;
        let mut n_tab = 0;
        for m in &miss {
            let name = m["name"].as_str().unwrap_or_default();
            let short = name.rsplit('.').next().unwrap_or(name);
            let art = m["art"].as_str().unwrap_or_default();
            let parts: Vec<&str> = name.split('.').collect();
            let (db, sch) = (
                parts.first().copied().unwrap_or(""),
                parts.get(1).copied().unwrap_or("dbo"),
            );
            let frei = m["frei"].as_u64().unwrap_or(0);
            let gesamt = m["gesamt"].as_u64().unwrap_or(0);
            let wirkung = format!(
                "Brauchen {gesamt} Objekte, {frei} davon nur dieses.{}",
                if m["db_im_export"].as_bool() == Some(false) {
                    " Die ganze Datenbank fehlt im Export."
                } else {
                    ""
                }
            );
            match art {
                "Procedure" => {
                    if rb.call_rule(short).is_some() {
                        continue;
                    }
                    out.push(json!({
                        "id": format!("call:{}", short.to_uppercase()),
                        "art": "aufruf",
                        "titel": format!("Procedure {name} fehlt"),
                        "text": format!("{wirkung} Aufruf weglassen oder Procedure nachliefern?"),
                        "optionen": [
                            {"label": "Aufruf weglassen", "aktion": {"art": "regel_call", "name": short, "action": "drop"}, "eingabe": "note"},
                            {"label": "Nachliefern", "aktion": {"art": "regel_call", "name": short, "action": "call", "note": "wird nachgeliefert"}},
                        ],
                    }));
                }
                "Function" | "Tabelle/View" => {
                    let func = art == "Function";
                    if (func && n_func >= 10) || (!func && n_tab >= 5) || frei == 0 {
                        continue;
                    }
                    if rb.missing_rule(db, sch, short).is_some() {
                        continue;
                    }
                    if func {
                        n_func += 1;
                    } else {
                        n_tab += 1;
                    }
                    let (feld, label) = if func {
                        ("sql", "Ersatz-Ausdruck (Teradata, Argumente {1}, {2})")
                    } else {
                        ("target", "Ersatz-Objekt aus dem Bestand (DB.dbo.NAME)")
                    };
                    out.push(json!({
                        "id": format!("missing:{}", name.to_uppercase()),
                        "art": "fehlt",
                        "titel": format!("{} {name} fehlt", if func { "Function" } else { "Tabelle oder View" }),
                        "text": format!("{wirkung} Nachliefern (--zusatz) oder ersetzen?"),
                        "optionen": [
                            {"label": "Ersetzen", "aktion": {"art": "regel_missing", "name": name}, "eingabe": feld, "eingabe_label": label},
                            {"label": "Wird nachgeliefert", "aktion": {"art": "regel_missing", "name": name, "note": "wird nachgeliefert"}},
                        ],
                    }));
                }
                _ => {}
            }
        }
    }
    // 3. Eingespielte LLM-Fassungen mit Befund, 4. Objekte mit Fehler
    if let Some(run) = result_json(sh, job.id, "einspielen.json") {
        let all = run["views"]
            .as_array()
            .into_iter()
            .flatten()
            .chain(run["procs"].as_array().into_iter().flatten());
        for v in all {
            let obj = v["object"].as_str().unwrap_or_default();
            if let Some(b) = v["review"].as_array().filter(|b| !b.is_empty()) {
                let list: Vec<&str> = b.iter().filter_map(|x| x.as_str()).collect();
                out.push(json!({
                    "id": format!("review:{}", obj.to_uppercase()),
                    "art": "pruefen",
                    "titel": format!("{obj}: LLM-Fassung fachlich prüfen"),
                    "text": list.join("; "),
                    "optionen": [
                        {"label": "Neu übersetzen mit Hinweis", "aktion": {"art": "neu_uebersetzen", "objekte": [obj], "llm": true}, "eingabe": "hinweis"},
                        {"label": "Passt so", "aktion": {"art": "ok"}},
                    ],
                }));
            } else if v["ok"] == false && v["note"].is_null() {
                let err = v["error"]["message"].as_str().unwrap_or("Fehler");
                out.push(json!({
                    "id": format!("fehler:{}", obj.to_uppercase()),
                    "art": "fehler",
                    "titel": format!("{obj} nicht eingespielt"),
                    "text": err,
                    "optionen": [
                        {"label": "Neu übersetzen (LLM)", "aktion": {"art": "neu_uebersetzen", "objekte": [obj], "llm": true}, "eingabe": "hinweis"},
                        {"label": "Später", "aktion": {"art": "ok"}},
                    ],
                }));
            }
        }
    }
    let done: Vec<String> = load(sh, job.id)["erledigt"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(str::to_owned))
        .collect();
    out.retain(|q| !done.iter().any(|d| q["id"].as_str() == Some(d)));
    out
}

/// Stand des Laufs in Sätzen, für die Antwort auf «status» und als Kontext fürs LLM.
fn status_text(job: &Job) -> String {
    let mut s = format!(
        "Lauf #{} ({}), Status: {}.",
        job.id, job.request.kind, job.status
    );
    let mut phase = String::new();
    let (mut done, mut total, mut bad) = (0u64, 0u64, 0u64);
    let mut now_obj = String::new();
    let mut fails: Vec<String> = Vec::new();
    for e in &job.events {
        match e["event"].as_str() {
            Some("phase") => {
                phase = e["name"].as_str().unwrap_or_default().to_owned();
                total = e["total"].as_u64().unwrap_or(0);
                done = 0;
                bad = 0;
            }
            Some("done") => {
                done = e["index"].as_u64().unwrap_or(done);
                if e["ok"] == false {
                    bad += 1;
                    if e["skipped"] != true {
                        fails.push(format!(
                            "{}: {}",
                            e["object"].as_str().unwrap_or_default(),
                            e["detail"].as_str().unwrap_or_default()
                        ));
                    }
                }
                now_obj.clear();
            }
            Some("working") => {
                now_obj = format!(
                    "{} ({})",
                    e["object"].as_str().unwrap_or_default(),
                    e["what"].as_str().unwrap_or_default()
                );
            }
            _ => {}
        }
    }
    if !phase.is_empty() {
        s.push_str(&format!(
            " Abschnitt {phase}: {done} von {total} fertig, {bad} nicht ok."
        ));
    }
    if !now_obj.is_empty() && job.status == "läuft" {
        s.push_str(&format!(" Gerade: {now_obj}."));
    }
    if let Some(z) = &job.zusammenfassung {
        let u = &z["übersetzung"];
        let n = |v: &Value| v.as_u64().unwrap_or(0);
        if u.is_object() {
            s.push_str(&format!(
                "\nÜbersetzung: {} Tabellen; Views {} (über Regeln {}, LLM nötig {}, Objekt fehlt {}); Procedures {} (über Regeln {}, LLM nötig {}, Objekt fehlt {}).",
                n(&u["tabellen"]),
                n(&u["views"]["gesamt"]), n(&u["views"]["regel"]), n(&u["views"]["llm"]), n(&u["views"]["fehlt"]),
                n(&u["procedures"]["gesamt"]), n(&u["procedures"]["regel"]), n(&u["procedures"]["llm"]), n(&u["procedures"]["fehlt"]),
            ));
        }
        let l = &z["lauf"];
        if l.is_object() {
            s.push_str(&format!(
                "\nEingespielt: {} Statements ok, {} Fehler; Views {} von {} ok; Procedures {} von {} ok; LLM-Aufrufe {}.",
                n(&l["ok"]), n(&l["fehler"]), n(&l["views_ok"]), n(&l["views"]), n(&l["procs_ok"]), n(&l["procs"]), n(&l["llm_aufrufe"]),
            ));
        }
    }
    if !fails.is_empty() {
        let n = fails.len();
        let last: Vec<String> = fails.into_iter().rev().take(8).collect();
        s.push_str(&format!(
            " Fehler ({n}), die letzten: {}.",
            last.join(" | ")
        ));
    }
    if let Some(f) = &job.fehler {
        s.push_str(&format!(" Abbruch: {f}."));
    }
    s
}

const SYSTEM: &str = "You are the assistant inside mAIgrate, a tool that migrates MS SQL Server \
code (tables, views, procedures) to Teradata. Answer the user's question about the current run in \
German, short and concrete, Swiss spelling (ss, never ß), umlauts as ä ö ü. Plain text only: no Markdown, no tables, no bold. Use only the facts given. If the user wants \
something done, propose an action. Possible actions, one JSON object per line, each line starting \
with AKTION: \n\
AKTION: {\"art\": \"neu_uebersetzen\", \"objekte\": [\"DB.NAME\"], \"hinweis\": \"text for the LLM\", \"llm\": true}\n\
AKTION: {\"art\": \"regel_call\", \"name\": \"PROCNAME\", \"action\": \"drop\", \"note\": \"reason\"}  (drop a call to a missing procedure)\n\
AKTION: {\"art\": \"regel_missing\", \"name\": \"DB.dbo.NAME\", \"sql\": \"Teradata expression with {1}\", \"note\": \"reason\"}  (replace a missing function)\n\
AKTION: {\"art\": \"regel_missing\", \"name\": \"DB.dbo.NAME\", \"target\": \"DB.dbo.OTHER\", \"note\": \"reason\"}  (replace a missing table or view)\n\
Object names for neu_uebersetzen are target names as in the run (e.g. MG_DB.NAME). \
Write the answer first, then the AKTION lines. Never invent object names.";

/// Antwort auf eine Frage im Chat.
pub fn ask(sh: &Arc<Shared>, job: &Job, text: &str, user: &str) -> Value {
    let status = status_text(job);
    push(
        sh,
        job.id,
        json!({"rolle": "benutzer", "name": user, "text": text, "zeit": now()}),
    );
    let t = text.trim().trim_end_matches('?').to_lowercase();
    let (antwort, aktionen) = if ["status", "stand", "fortschritt", "wo stehen wir"]
        .contains(&t.as_str())
    {
        (status.clone(), vec![])
    } else if sh.cfg.llm.url.is_empty() {
        (
            format!("{status}\n\nFür freie Fragen ist kein LLM konfiguriert ([llm] url)."),
            vec![],
        )
    } else {
        let qs: Vec<String> = fragen(sh, job)
            .iter()
            .take(15)
            .map(|q| {
                format!(
                    "- {}: {}",
                    q["titel"].as_str().unwrap_or_default(),
                    q["text"].as_str().unwrap_or_default()
                )
            })
            .collect();
        let hist: Vec<String> = load(sh, job.id)["verlauf"]
            .as_array()
            .into_iter()
            .flatten()
            .rev()
            .take(8)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|e| {
                format!(
                    "{}: {}",
                    e["rolle"].as_str().unwrap_or_default(),
                    e["text"].as_str().unwrap_or_default()
                )
            })
            .collect();
        let user_msg = format!(
            "Status of the run:\n{status}\n\nOpen questions of mAIgrate:\n{}\n\nConversation so far:\n{}\n\nQuestion of the user:\n{text}",
            if qs.is_empty() {
                "none".into()
            } else {
                qs.join("\n")
            },
            hist.join("\n")
        );
        match LlmClient::new(&sh.cfg.llm).and_then(|mut l| l.chat(SYSTEM, &user_msg)) {
            Ok(a) => parse_answer(&a),
            Err(e) => (format!("{status}\n\nLLM nicht erreichbar: {e:#}"), vec![]),
        }
    };
    let entry = json!({"rolle": "maigrate", "text": antwort, "aktionen": aktionen, "zeit": now()});
    push(sh, job.id, entry.clone());
    entry
}

/// Antwort des LLM: Text und Zeilen `AKTION: {json}` mit bekannter Art.
fn parse_answer(a: &str) -> (String, Vec<Value>) {
    let mut text = Vec::new();
    let mut acts = Vec::new();
    for l in a.lines() {
        let t = l.trim().trim_start_matches(['-', '*', ' ', '`']);
        if let Some(j) = t.strip_prefix("AKTION:") {
            if let Ok(v) = serde_json::from_str::<Value>(j.trim().trim_end_matches('`'))
                && matches!(
                    v["art"].as_str(),
                    Some("neu_uebersetzen" | "regel_call" | "regel_missing")
                )
            {
                acts.push(v);
            }
        } else {
            text.push(l);
        }
    }
    (text.join("\n").trim().to_owned(), acts)
}

/// Führt eine Aktion aus (nach Klick). Gibt eine Meldung und ggf. die Nummer eines neuen Laufs.
pub fn act(
    sh: &Arc<Shared>,
    job: &Job,
    aktion: &Value,
    frage: Option<&str>,
    user: &str,
) -> Result<Value> {
    let rules_dir = PathBuf::from(&sh.cfg.rules.dir);
    let when = format!(
        "Entscheid im Chat, Lauf #{}, {}, {}",
        job.id,
        today(),
        if user.is_empty() {
            "ohne Anmeldung"
        } else {
            user
        }
    );
    let msg: String;
    let mut neu: Option<u64> = None;
    match aktion["art"].as_str().unwrap_or_default() {
        "regel_call" => {
            let Some(name) = aktion["name"].as_str().and_then(safe_name) else {
                bail!("Name der Procedure fehlt oder ist ungültig");
            };
            let action = match aktion["action"].as_str() {
                Some("drop") => "drop",
                Some("call") => "call",
                _ => bail!("action muss drop oder call sein"),
            };
            let note = aktion["note"].as_str().unwrap_or("").trim();
            let mut body = format!("action = {}\n", toml_str(action));
            if !note.is_empty() {
                body.push_str(&format!("note = {}\n", toml_str(note)));
            }
            book::set_rule_block(&rules_dir, &format!("procedure.calls.{name}"), &body, &when)?;
            msg = format!(
                "Regel gespeichert: Aufruf {name} {}{}. Gilt ab dem nächsten Lauf.",
                if action == "drop" {
                    "fällt weg"
                } else {
                    "bleibt (Procedure wird nachgeliefert)"
                },
                if note.is_empty() {
                    String::new()
                } else {
                    format!(" ({note})")
                }
            );
        }
        "regel_missing" => {
            let Some(name) = aktion["name"].as_str().and_then(safe_name) else {
                bail!("Name des Objekts fehlt oder ist ungültig");
            };
            let mut body = String::new();
            if let Some(t) = aktion["target"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                if safe_name(t).is_none() {
                    bail!("Ersatz-Objekt ungültig: {t}");
                }
                body.push_str(&format!("target = {}\n", toml_str(t)));
            }
            if let Some(s) = aktion["sql"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                if s.to_uppercase().contains("LATIN") {
                    bail!("CHARACTER SET LATIN ist nicht erlaubt");
                }
                body.push_str(&format!("sql = {}\n", toml_str(s)));
            }
            let note = aktion["note"].as_str().unwrap_or("").trim();
            if !note.is_empty() {
                body.push_str(&format!("note = {}\n", toml_str(note)));
            }
            if body.is_empty() {
                bail!("Ersatz oder Begründung fehlt");
            }
            book::set_rule_block(
                &rules_dir,
                &format!("missing.{}", toml_str(name)),
                &body,
                &when,
            )?;
            msg = format!("Regel gespeichert für {name}. Gilt ab dem nächsten Lauf.");
        }
        "neu_uebersetzen" => {
            let objs: Vec<String> = aktion["objekte"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|x| x.as_str().and_then(safe_name).map(str::to_owned))
                .collect();
            if objs.is_empty() || objs.len() > 50 {
                bail!("1 bis 50 Objekte angeben");
            }
            let r = JobRequest {
                kind: "deploy".into(),
                quelle: job.request.quelle.clone(),
                nur: job.request.nur.clone(),
                ohne: job.request.ohne.clone(),
                deploy: Default::default(),
                sample: None,
                voll_bestaetigt: false,
                objekte: objs.clone(),
                hinweis: aktion["hinweis"].as_str().unwrap_or("").trim().to_owned(),
                llm_erzwingen: aktion["llm"].as_bool().unwrap_or(true),
            };
            let id = super::enqueue(sh, r).map_err(|e| anyhow::anyhow!(e))?;
            neu = Some(id);
            msg = format!(
                "Lauf #{id} gestartet: {} neu übersetzen und einspielen.",
                objs.join(", ")
            );
        }
        "ok" => msg = "Erledigt.".into(),
        a => bail!("Aktion {a} unbekannt"),
    }
    let mut c = load(sh, job.id);
    if let Some(f) = frage
        && let Some(a) = c["erledigt"].as_array_mut()
    {
        a.push(json!(f));
    }
    if let Some(a) = c["verlauf"].as_array_mut() {
        a.push(json!({"rolle": "entscheid", "name": user, "text": msg, "aktion": aktion, "lauf": neu, "zeit": now()}));
    }
    store(sh, job.id, &c);
    Ok(json!({"meldung": msg, "lauf": neu}))
}

pub fn verlauf(sh: &Shared, id: u64) -> Value {
    load(sh, id)["verlauf"].clone()
}

/// Datum `JJJJ-MM-TT` ohne Zusatz-Crate (UTC).
fn today() -> String {
    let days = (now() / 86_400) as i64;
    // Algorithmus von Howard Hinnant (civil_from_days)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{m:02}-{d:02}", if m <= 2 { y + 1 } else { y })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn antwort_mit_aktionen() {
        let (t, a) = parse_answer(
            "Die View fehlt.\nAKTION: {\"art\": \"neu_uebersetzen\", \"objekte\": [\"MG_A.V\"], \"llm\": true}\nAKTION: {\"art\": \"rm\"}",
        );
        assert_eq!(t, "Die View fehlt.");
        assert_eq!(a.len(), 1);
    }

    #[test]
    fn namen_pruefen() {
        assert!(safe_name("DB.dbo.F_X").is_some());
        assert!(safe_name("X]\n[types]").is_none());
        assert!(safe_name("a\"b").is_none());
    }

    #[test]
    fn datum() {
        let d = today();
        assert_eq!(d.len(), 10);
        assert!(d.starts_with("20"));
    }
}
