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

use std::sync::Arc;

use anyhow::{Result, bail};
use maigrate_core::llm::LlmClient;
use maigrate_core::rules::book;
use maigrate_core::wissen::Ki;
use serde_json::{Value, json};

use super::{Job, JobRequest, Shared, nachlieferung, now};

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

fn kurz(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// Aufrufer als Liste `- NAME (3×)`, höchstens `max` Zeilen.
fn aufrufer_liste(c: &Value, max: usize) -> String {
    let l = c["aufrufer"].as_array().cloned().unwrap_or_default();
    let mut s: Vec<String> = l
        .iter()
        .take(max)
        .map(|x| {
            let n = x[1].as_u64().unwrap_or(1);
            format!(
                "- {}{}",
                x[0].as_str().unwrap_or_default(),
                if n > 1 {
                    format!(" ({n}×)")
                } else {
                    String::new()
                }
            )
        })
        .collect();
    if l.len() > max {
        s.push(format!("- und {} weitere", l.len() - max));
    }
    s.join("\n")
}

/// Rückfrage-Details zu einer Procedure, die fehlt oder deren Aufruf vorläufig wegfällt.
/// `note`: Notiz der Regel, wenn der Aufruf heute wegfällt. `c`: Aufrufstellen, `m`: Eintrag
/// aus der Liste fehlender Objekte.
fn proc_detail(short: &str, note: Option<&str>, c: Option<&Value>, m: Option<&Value>) -> Value {
    let quelle: Vec<&str> = c
        .and_then(|c| c["quellnamen"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str())
        .collect();
    let mut was = format!("{short} ist eine Procedure im Altsystem");
    if let Some(m) = m {
        was.push_str(&format!(" ({})", m["name"].as_str().unwrap_or_default()));
    } else if !quelle.is_empty() {
        was.push_str(&format!(" (in der Quelle als {})", quelle.join(", ")));
    }
    was.push_str(". Ihr Quelltext fehlt im Export. mAIgrate kann sie darum nicht übersetzen.");
    if m.is_some_and(|m| m["db_im_export"].as_bool() == Some(false)) {
        was.push_str(" Die ganze Datenbank fehlt im Export.");
    }
    let (n, k) = c
        .map(|c| {
            (
                c["aufrufe"].as_u64().unwrap_or(0),
                c["aufrufer"].as_array().map_or(0, |a| a.len()),
            )
        })
        .unwrap_or((0, 0));
    let wo = if n > 0 {
        format!(
            "Aufgerufen: {n} Mal in {k} Objekten. Am häufigsten:\n{}",
            aufrufer_liste(c.unwrap(), 5)
        )
    } else if let Some(m) = m {
        let nutzer: Vec<&str> = m["nutzer"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str())
            .take(5)
            .collect();
        format!(
            "Aufgerufen in {} Objekten, zum Beispiel: {}",
            m["direkt"].as_u64().unwrap_or(0),
            nutzer.join(", ")
        )
    } else {
        "Wo sie aufgerufen wird, zeigt erst ein neuer Lauf (Übersetzen).".into()
    };
    let beispiele: Vec<&str> = c
        .and_then(|c| c["beispiele"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str())
        .collect();
    let bsp = if beispiele.is_empty() {
        String::new()
    } else {
        format!("Beispiel aus der Quelle:\n{}", beispiele[0])
    };
    let heute = match (note, m) {
        (Some(note), _) => format!(
            "Heute: Der Aufruf fällt vorläufig weg. Grund laut Regel: {note}. Die aufrufenden Procedures werden eingespielt, dieser Schritt fehlt dort aber."
        ),
        (None, Some(m)) => format!(
            "Heute: Die Procedure fehlt. {} Objekte brauchen sie direkt oder über andere, {} davon fehlt nur sie. Diese Objekte werden nicht eingespielt.",
            m["gesamt"].as_u64().unwrap_or(0),
            m["frei"].as_u64().unwrap_or(0)
        ),
        _ => String::new(),
    };
    let wege = "Weglassen: Der Aufruf fällt endgültig weg. Die aufrufenden Procedures werden ohne diesen Schritt eingespielt.\n\
        Nachliefern: Der Aufruf bleibt. Die Procedure kommt auf die Nachliefer-Liste. Bis sie da ist, werden die aufrufenden Procedures nicht eingespielt.";
    let text = [was.as_str(), &wo, &bsp, &heute, wege]
        .iter()
        .filter(|x| !x.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join("\n\n");
    let alle = c.map(|c| aufrufer_liste(c, 100)).unwrap_or_default();
    let beschreibung = [
        was.clone(),
        if alle.is_empty() {
            wo.clone()
        } else {
            format!("Aufgerufen: {n} Mal in {k} Objekten:\n{alle}")
        },
        if beispiele.is_empty() {
            String::new()
        } else {
            format!(
                "Aufrufe im Wortlaut der Quelle:\n{}",
                beispiele
                    .iter()
                    .map(|b| format!("    {b}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        },
        "Ohne die Procedure werden die aufrufenden Procedures nicht eingespielt. \
         Nachliefern: das Skript der Procedure aus dem Altsystem exportieren und beim nächsten Lauf als Zusatz angeben."
            .into(),
    ]
    .into_iter()
    .filter(|x| !x.is_empty())
    .collect::<Vec<_>>()
    .join("\n\n");
    let wirkung = if n > 0 {
        format!("{n} Aufrufe in {k} Objekten")
    } else if let Some(m) = m {
        format!("blockiert {} Objekte", m["gesamt"].as_u64().unwrap_or(0))
    } else {
        String::new()
    };
    let erklaeren = format!(
        "Was macht die Procedure {short} vermutlich? Ihr Quelltext fehlt. Aufrufe in der Quelle:\n{}\nAufrufer:\n{}\nAntworte kurz: vermuteter Zweck, und was fehlt, wenn der Aufruf wegfällt.",
        if beispiele.is_empty() {
            "keine".into()
        } else {
            beispiele.join("\n")
        },
        c.map(|c| aufrufer_liste(c, 10)).unwrap_or_default()
    );
    json!({"objektart": "Procedure", "text": text, "beschreibung": beschreibung, "wirkung": wirkung, "erklaeren": erklaeren})
}

/// Rückfrage-Details zu einer fehlenden Function, Tabelle oder View.
fn obj_detail(m: &Value) -> Value {
    let name = m["name"].as_str().unwrap_or_default();
    let func = m["art"] == "Function";
    let art = if func {
        "Function"
    } else {
        "Tabelle oder View"
    };
    let mut was = format!("{name} ist eine {art} im Altsystem. Sie fehlt im Export.");
    if m["db_im_export"].as_bool() == Some(false) {
        was.push_str(" Die ganze Datenbank fehlt im Export.");
    }
    let (direkt, gesamt, frei) = (
        m["direkt"].as_u64().unwrap_or(0),
        m["gesamt"].as_u64().unwrap_or(0),
        m["frei"].as_u64().unwrap_or(0),
    );
    let nutzer: Vec<&str> = m["nutzer"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str())
        .collect();
    let liste = |max: usize| {
        let mut l: Vec<String> = nutzer.iter().take(max).map(|n| format!("- {n}")).collect();
        if (direkt as usize) > max.min(nutzer.len()) {
            l.push(format!(
                "- und {} weitere",
                direkt as usize - max.min(nutzer.len())
            ));
        }
        l.join("\n")
    };
    let wirkung_satz = format!(
        "{direkt} Objekte nutzen sie direkt, {gesamt} direkt oder über andere Objekte. {frei} davon fehlt nur sie: Sie werden frei, sobald sie da ist."
    );
    let wege = if func {
        "Ersetzen: einen Teradata-Ausdruck angeben, der den Aufruf ersetzt (Argumente als {1}, {2}).\n\
         Nachliefern: Die Function kommt auf die Nachliefer-Liste."
    } else {
        "Ersetzen: ein Objekt aus dem Bestand angeben, das an ihrer Stelle gelesen wird (DB.dbo.NAME).\n\
         Nachliefern: Das Objekt kommt auf die Nachliefer-Liste."
    };
    let text = format!(
        "{was}\n\n{wirkung_satz}\n\nDirekt genutzt in:\n{}\n\n{wege}",
        liste(5)
    );
    let beschreibung = format!(
        "{was}\n\n{wirkung_satz}\n\nDirekt genutzt in:\n{}\n\nNachliefern: das Skript aus dem Altsystem exportieren und beim nächsten Lauf als Zusatz angeben.",
        liste(25)
    );
    json!({
        "objektart": if func { "Function" } else { "Tabelle/View" },
        "text": text,
        "beschreibung": beschreibung,
        "wirkung": format!("blockiert {gesamt} Objekte, {frei} nur wegen ihr"),
        "erklaeren": format!(
            "Was ist {name} vermutlich ({art})? Sie fehlt im Export. Genutzt in:\n{}\nAntworte kurz: vermuteter Inhalt oder Zweck, und ob ein Ersatz aus dem Bestand denkbar ist.",
            liste(10)
        ),
    })
}

fn with_detail(mut q: Value, d: Value) -> Value {
    if let (Some(o), Value::Object(d)) = (q.as_object_mut(), d) {
        o.extend(d);
    }
    q
}

/// Rückfragen zu einem Lauf, ohne die erledigten.
pub fn fragen(sh: &Shared, job: &Job) -> Vec<Value> {
    let rb = book::active();
    let mut out: Vec<Value> = Vec::new();
    let calls = result_json(sh, job.id, "aufrufe.json");
    let call_of = |short: &str| {
        calls.as_ref().and_then(|c| c.as_array()).and_then(|a| {
            a.iter().find(|x| {
                x["name"]
                    .as_str()
                    .is_some_and(|n| n.eq_ignore_ascii_case(short))
            })
        })
    };
    let miss = result_json(sh, job.id, "fehlende_objekte.json");
    let miss_of = |short: &str| {
        miss.as_ref().and_then(|m| m.as_array()).and_then(|a| {
            a.iter().find(|x| {
                x["art"] == "Procedure"
                    && x["name"]
                        .as_str()
                        .is_some_and(|n| kurz(n).eq_ignore_ascii_case(short))
            })
        })
    };
    // 1. Aufrufe, die vorläufig wegfallen
    for (name, r) in &rb.file.procedure.calls {
        let note = r.note.clone().unwrap_or_default();
        // Nur, wenn der Lauf Aufrufe davon enthält: sonst gibt es nichts zu zeigen
        let n_calls = call_of(name).map_or(0, |c| c["aufrufe"].as_u64().unwrap_or(0));
        if r.action == "drop" && vorlaeufig(&note) && n_calls > 0 {
            let d = proc_detail(name, Some(&note), call_of(name), miss_of(name));
            out.push(with_detail(json!({
                "id": format!("call:{}", name.to_uppercase()),
                "art": "aufruf",
                "name": name,
                "titel": format!("Aufruf {name}: weglassen oder nachliefern?"),
                "optionen": [
                    {"label": "Weglassen bestätigen", "aktion": {"art": "regel_call", "name": name, "action": "drop"}, "eingabe": "note"},
                    {"label": "Nachliefern", "aktion": {"art": "regel_call", "name": name, "action": "call", "note": "wird nachgeliefert"}},
                ],
            }), d));
        }
    }
    // 2. Fehlende Objekte aus dem Lauf, nach Wirkung
    if let Some(Value::Array(miss)) = &miss {
        let mut n_func = 0;
        let mut n_tab = 0;
        for m in miss {
            let name = m["name"].as_str().unwrap_or_default();
            let short = kurz(name);
            let art = m["art"].as_str().unwrap_or_default();
            let parts: Vec<&str> = name.split('.').collect();
            let (db, sch) = (
                parts.first().copied().unwrap_or(""),
                parts.get(1).copied().unwrap_or("dbo"),
            );
            let frei = m["frei"].as_u64().unwrap_or(0);
            match art {
                "Procedure" => {
                    if rb.call_rule(short).is_some() {
                        continue;
                    }
                    let d = proc_detail(short, None, call_of(short), Some(m));
                    out.push(with_detail(json!({
                        "id": format!("call:{}", short.to_uppercase()),
                        "art": "aufruf",
                        "name": short,
                        "titel": format!("Procedure {short} fehlt: weglassen oder nachliefern?"),
                        "optionen": [
                            {"label": "Aufruf weglassen", "aktion": {"art": "regel_call", "name": short, "action": "drop"}, "eingabe": "note"},
                            {"label": "Nachliefern", "aktion": {"art": "regel_call", "name": short, "action": "call", "note": "wird nachgeliefert"}},
                        ],
                    }), d));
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
                    out.push(with_detail(json!({
                        "id": format!("missing:{}", name.to_uppercase()),
                        "art": "fehlt",
                        "name": name,
                        "titel": format!("{} {name} fehlt: ersetzen oder nachliefern?", if func { "Function" } else { "Tabelle oder View" }),
                        "optionen": [
                            {"label": "Ersetzen", "aktion": {"art": "regel_missing", "name": name}, "eingabe": feld, "eingabe_label": label},
                            {"label": "Nachliefern", "aktion": {"art": "regel_missing", "name": name, "note": "wird nachgeliefert"}},
                        ],
                    }), obj_detail(m)));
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
If notes from the knowledge base are given, use those that fit the question and name the title you used. \
Write the answer first, then the AKTION lines. Never invent object names.";

/// Antwort auf eine Frage im Chat.
/// Code und Befunde eines Objekts aus dem Bericht, als Kontext fürs LLM. `objekt`: Zielname
/// `DB.NAME`, bei Skripten der Dateiname.
fn objekt_kontext(sh: &Shared, id: u64, objekt: &str) -> Option<String> {
    let b = result_json(sh, id, "bericht.json")?;
    let cut = |s: &str| -> String {
        if s.chars().count() > 6000 {
            s.chars().take(6000).collect::<String>() + "\n…"
        } else {
            s.to_owned()
        }
    };
    let list = |v: &Value| -> String {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str())
            .collect::<Vec<_>>()
            .join("; ")
    };
    for key in ["views", "procs", "objects", "tables"] {
        for o in b[key].as_array().into_iter().flatten() {
            let n = format!(
                "{}.{}",
                o["database"].as_str().unwrap_or_default(),
                o["name"].as_str().unwrap_or_default()
            );
            if !n.eq_ignore_ascii_case(objekt) {
                continue;
            }
            let ziel = match &o["sql"] {
                Value::Array(a) => a
                    .iter()
                    .filter_map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join(";\n"),
                v => v
                    .as_str()
                    .or(o["ddl"].as_str())
                    .unwrap_or_default()
                    .to_owned(),
            };
            return Some(format!(
                "Object {n}, status {}.\nMissing objects: {}\nNo rule for: {}\nNotes: {}\n\nMS SQL source:\n{}\n\nTeradata translation:\n{}",
                o["status"].as_str().unwrap_or_default(),
                list(&o["missing"]),
                list(&o["llm_reasons"]),
                list(&o["notes"]),
                cut(o["source_sql"].as_str().unwrap_or_default()),
                cut(&ziel)
            ));
        }
    }
    None
}

pub fn ask(sh: &Arc<Shared>, job: &Job, text: &str, user: &str, objekt: Option<&str>) -> Value {
    let status = status_text(job);
    let obj = objekt.map(|o| json!(o)).unwrap_or(Value::Null);
    push(
        sh,
        job.id,
        json!({"rolle": "benutzer", "name": user, "text": text, "zeit": now(), "objekt": obj}),
    );
    let t = text.trim().trim_end_matches('?').to_lowercase();
    let mut quellen: Vec<Value> = Vec::new();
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
                    q["text"]
                        .as_str()
                        .unwrap_or_default()
                        .split("\n\n")
                        .next()
                        .unwrap_or_default()
                )
            })
            .collect();
        let hist: Vec<String> = load(sh, job.id)["verlauf"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|e| e["objekt"] == obj)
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
        let ctx = objekt
            .and_then(|o| objekt_kontext(sh, job.id, o))
            .map(|c| format!("The user looks at this object:\n{c}\n\n"))
            .unwrap_or_default();
        // Wissen zur Frage; der Name des Objekts zählt mit
        let w = crate::wiki::wissen(sh, &job.request.projekt);
        let frage = format!("{text} {}", objekt.unwrap_or_default());
        let (notizen, benutzt) = w.fuer_llm(&frage, 5, 7000, Ki::Chat);
        for a in benutzt {
            let v = crate::wiki::verweis(sh, &job.request.projekt, a);
            if !quellen
                .iter()
                .any(|q| q["pfad"] == v["pfad"] && q["bereich"] == v["bereich"])
            {
                quellen.push(v);
            }
        }
        let notizen = if notizen.is_empty() {
            String::new()
        } else {
            format!("Notes from the knowledge base:\n{notizen}\n\n")
        };
        let user_msg = format!(
            "{ctx}{notizen}Status of the run:\n{status}\n\nOpen questions of mAIgrate:\n{}\n\nConversation so far:\n{}\n\nQuestion of the user:\n{text}",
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
    let entry = json!({"rolle": "maigrate", "text": antwort, "aktionen": aktionen, "zeit": now(), "objekt": obj, "wissen": quellen});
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
    let rules_dir = sh.ordner(&job.request.projekt);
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
    // Details der Rückfrage, solange es sie noch gibt (die Regel lässt sie verschwinden)
    let q = frage.and_then(|f| fragen(sh, job).into_iter().find(|q| q["id"] == f));
    let mut msg: String;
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
            let liste = if action == "call" {
                nachliefern(sh, job, &rules_dir, name, q.as_ref(), &when)?
            } else {
                verwerfen(&rules_dir, name, &when)
            };
            msg = format!(
                "Regel gespeichert: Aufruf {name} {}{}. Gilt ab dem nächsten Lauf.{liste}",
                if action == "drop" {
                    "fällt weg"
                } else {
                    "bleibt (Procedure wird nachgeliefert)"
                },
                if note.is_empty() || note == "wird nachgeliefert" {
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
            if body.contains("target =") || body.contains("sql =") {
                msg.push_str(&verwerfen(&rules_dir, name, &when));
            } else if note.contains("nachgeliefert") {
                msg.push_str(&nachliefern(sh, job, &rules_dir, name, q.as_ref(), &when)?);
            }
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
                projekt: job.request.projekt.clone(),
                quelle: job.request.quelle.clone(),
                nur: job.request.nur.clone(),
                ohne: job.request.ohne.clone(),
                deploy: Default::default(),
                sample: None,
                voll_bestaetigt: false,
                objekte: objs.clone(),
                hinweis: aktion["hinweis"].as_str().unwrap_or("").trim().to_owned(),
                llm_erzwingen: aktion["llm"].as_bool().unwrap_or(true),
                datenbanken: job.request.datenbanken.clone(),
                arten: job.request.arten.clone(),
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

/// Auf die Nachliefer-Liste setzen. Ohne Rückfrage (Aktion aus einer LLM-Antwort) baut
/// mAIgrate die Beschreibung aus den Ergebnissen des Laufs.
fn nachliefern(
    sh: &Shared,
    job: &Job,
    dir: &std::path::Path,
    name: &str,
    q: Option<&Value>,
    when: &str,
) -> Result<String> {
    let d = match q {
        Some(q) => q.clone(),
        None => detail_aus_lauf(sh, job.id, name).unwrap_or_else(|| json!({})),
    };
    let art = d["objektart"].as_str().unwrap_or(if name.contains('.') {
        "Tabelle/View"
    } else {
        "Procedure"
    });
    nachlieferung::upsert(
        dir,
        nachlieferung::Eintrag {
            name: name.into(),
            art: art.into(),
            titel: format!("{art} {name}"),
            wirkung: d["wirkung"].as_str().unwrap_or_default().into(),
            beschreibung: d["beschreibung"]
                .as_str()
                .unwrap_or("Keine Angaben aus dem Lauf.")
                .into(),
            status: "offen".into(),
            notiz: String::new(),
            erfasst: when.trim_start_matches("Entscheid im Chat, ").into(),
            geaendert: String::new(),
        },
    )?;
    Ok(" Steht jetzt auf der Nachliefer-Liste.".into())
}

/// Von der Nachliefer-Liste nehmen (Status «verworfen»), falls es dort steht.
fn verwerfen(dir: &std::path::Path, name: &str, when: &str) -> String {
    if nachlieferung::hat(dir, name)
        && nachlieferung::update(dir, name, Some("verworfen"), None, None, when).is_ok()
    {
        " Auf der Nachliefer-Liste als verworfen markiert.".into()
    } else {
        String::new()
    }
}

/// Details zu einem Objekt aus den Ergebnissen eines Laufs (ohne Rückfrage).
fn detail_aus_lauf(sh: &Shared, id: u64, name: &str) -> Option<Value> {
    let calls = result_json(sh, id, "aufrufe.json");
    let miss = result_json(sh, id, "fehlende_objekte.json");
    let m = miss.as_ref().and_then(|m| m.as_array()).and_then(|a| {
        a.iter().find(|x| {
            x["name"].as_str().is_some_and(|n| {
                n.eq_ignore_ascii_case(name)
                    || (x["art"] == "Procedure" && kurz(n).eq_ignore_ascii_case(name))
            })
        })
    });
    if name.contains('.') {
        return m.map(obj_detail);
    }
    let c = calls.as_ref().and_then(|c| c.as_array()).and_then(|a| {
        a.iter().find(|x| {
            x["name"]
                .as_str()
                .is_some_and(|n| n.eq_ignore_ascii_case(name))
        })
    });
    if c.is_none() && m.is_none() {
        return None;
    }
    Some(proc_detail(name, None, c, m))
}

/// Entscheide «wird nachgeliefert» aus den Regeln, die noch nicht auf der Liste stehen,
/// nachtragen. Details aus dem neusten Lauf mit Ergebnissen.
pub fn nachtragen(sh: &Shared, projekt: &str) {
    let dir = sh.ordner(projekt);
    let rb = book::active();
    let mut namen: Vec<String> = rb
        .file
        .procedure
        .calls
        .iter()
        .filter(|(_, r)| {
            r.action == "call"
                && r.note
                    .as_deref()
                    .is_some_and(|n| n.contains("nachgeliefert"))
        })
        .map(|(n, _)| n.clone())
        .collect();
    namen.extend(
        rb.file
            .missing
            .iter()
            .filter(|(_, r)| {
                r.sql.is_none()
                    && r.target.is_none()
                    && r.note
                        .as_deref()
                        .is_some_and(|n| n.contains("nachgeliefert"))
            })
            .map(|(n, _)| n.clone()),
    );
    let liste = nachlieferung::load(&dir);
    namen.retain(|n| !liste.iter().any(|e| e.name.eq_ignore_ascii_case(n)));
    if namen.is_empty() {
        return;
    }
    let lauf = {
        let st = sh.state.lock().unwrap();
        st.jobs
            .iter()
            .filter(|j| j.request.projekt == projekt)
            .filter(|j| {
                sh.job_dir(j.id)
                    .join("ergebnis")
                    .join("fehlende_objekte.json")
                    .exists()
            })
            .cloned()
            .max_by_key(|j| j.id)
    };
    for n in namen {
        let d = lauf
            .as_ref()
            .and_then(|j| detail_aus_lauf(sh, j.id, &n))
            .unwrap_or_else(|| json!({}));
        let art = d["objektart"].as_str().unwrap_or(if n.contains('.') {
            "Tabelle/View"
        } else {
            "Procedure"
        });
        let _ = nachlieferung::upsert(
            &dir,
            nachlieferung::Eintrag {
                name: n.clone(),
                art: art.into(),
                titel: format!("{art} {n}"),
                wirkung: d["wirkung"].as_str().unwrap_or_default().into(),
                beschreibung: d["beschreibung"]
                    .as_str()
                    .unwrap_or("Keine Angaben: Ein neuer Lauf (Übersetzen) liefert sie.")
                    .into(),
                status: "offen".into(),
                notiz: String::new(),
                erfasst: format!(
                    "aus den lokalen Regeln{}",
                    lauf.as_ref()
                        .map(|j| format!(", Details aus Lauf #{}", j.id))
                        .unwrap_or_default()
                ),
                geaendert: String::new(),
            },
        );
    }
}

pub fn verlauf(sh: &Shared, id: u64) -> Value {
    load(sh, id)["verlauf"].clone()
}

/// Datum `JJJJ-MM-TT` ohne Zusatz-Crate (UTC).
pub fn today() -> String {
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
