//! HTTP-Service und Web-Oberfläche (Stufe 7).
//!
//! Läufe (übersetzen, prüfen, einspielen, testen) gehen als Auftrag in eine Warteschlange
//! und laufen nacheinander: es gibt nur einen LLM-Rechner. Jeder Lauf schreibt in einen
//! eigenen Ordner unter `[server] jobs_dir`. Die Oberfläche fragt den Fortschritt ab und
//! liest Bericht und Dateien über die API.
//!
//! Standard ist `127.0.0.1`: die Oberfläche zeigt Kunden-SQL und ist nicht für das Netz gedacht.

mod ablage;
pub mod auth;
mod beschreibungen;
mod chat;
mod merkliste;
mod nachlieferung;
mod projekte;
mod stellen;
mod todos;
mod wiki;

use std::collections::{HashMap, VecDeque};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use maigrate_core::Config;
use maigrate_core::deploy::DeployOptions;
use maigrate_core::herkunft::Herkunft;
use maigrate_core::progress::{Event, Progress};
use maigrate_core::rules::book::{self, RuleBook};
use maigrate_core::runner;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tiny_http::{Header, Method, Request, Response, Server};

/// Auftrag, wie ihn die Oberfläche schickt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRequest {
    /// `translate`, `check`, `deploy` oder `test`.
    pub kind: String,
    /// Projekt; leer = aus der Quelle, sonst ohne Projekt.
    #[serde(default)]
    pub projekt: String,
    /// Zip-Datei oder Verzeichnis auf dem Server; leer = Quelle des Projekts.
    #[serde(default)]
    pub quelle: String,
    #[serde(default)]
    pub nur: Vec<String>,
    #[serde(default)]
    pub ohne: Vec<String>,
    #[serde(default)]
    pub deploy: DeployOptions,
    /// Stichprobe für `test`.
    #[serde(default)]
    pub sample: Option<usize>,
    /// Voller Lauf über alle Views bzw. Procedures ausdrücklich bestätigt.
    #[serde(default)]
    pub voll_bestaetigt: bool,
    /// Gezielt (C1, aus dem Chat): nur diese Views und Procedures (`DB.NAME`) neu einspielen.
    #[serde(default)]
    pub objekte: Vec<String>,
    /// Hinweis fürs LLM beim gezielten Lauf.
    #[serde(default)]
    pub hinweis: String,
    /// Beim gezielten Lauf das LLM auch für Objekte nehmen, die über Regeln gehen.
    #[serde(default)]
    pub llm_erzwingen: bool,
    /// Auswahl beim Start: nur diese Quell-Datenbanken (leer = alle).
    #[serde(default)]
    pub datenbanken: Vec<String>,
    /// Auswahl beim Start: nur diese Objektarten (leer = alle).
    #[serde(default)]
    pub arten: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: u64,
    pub request: JobRequest,
    /// `wartet`, `läuft`, `fertig`, `Fehler`, `abgebrochen`
    pub status: String,
    pub erstellt: u64,
    pub gestartet: Option<u64>,
    pub beendet: Option<u64>,
    pub fehler: Option<String>,
    /// Kurzübersicht für die Liste (Zahlen aus Übersetzung und Lauf).
    pub zusammenfassung: Option<Value>,
    /// Fortschrittsereignisse (wie in der Konsole).
    pub events: Vec<Value>,
}

struct State {
    jobs: Vec<Job>,
    queue: VecDeque<u64>,
    next_id: u64,
}

struct Shared {
    state: Mutex<State>,
    wake: Condvar,
    cfg: Config,
    dir: PathBuf,
    sessions: auth::Sessions,
    /// Laufende Beschreibungen (F24).
    auftraege: beschreibungen::Auftraege,
    projekte: projekte::Ablage,
    /// Eigene Ordner für Todos und Wissen.
    pfade: ablage::Pfade,
    /// Geladene Regelwerke je Projekt, mit der Änderungszeit von `rules.toml`.
    regelwerke: Mutex<HashMap<String, (u128, &'static RuleBook)>>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Prüft einen Auftrag. Volle Läufe über alle Views oder Procedures brauchen die Bestätigung.
pub fn validate(r: &JobRequest) -> Result<(), String> {
    if r.quelle.trim().is_empty() {
        return Err("Quelle fehlt".into());
    }
    let full = match r.kind.as_str() {
        "translate" | "check" => false,
        "deploy" if !r.objekte.is_empty() => false,
        "deploy" => {
            let d = &r.deploy;
            !d.dry_run
                && ((!d.procs_only && d.views_sample.is_none())
                    || (!d.views_only && d.procs_sample.is_none()))
        }
        "test" => r.sample.is_none(),
        k => return Err(format!("Befehl {k} unbekannt")),
    };
    if full && !r.voll_bestaetigt {
        return Err(
            "Voller Lauf über alle Views bzw. Procedures: Stichprobe angeben oder ausdrücklich bestätigen"
                .into(),
        );
    }
    Ok(())
}

impl Shared {
    /// Ordner mit Regeln und Listen des Projekts.
    fn ordner(&self, projekt: &str) -> PathBuf {
        self.projekte.ordner(projekt)
    }

    /// Regelwerk des Projekts für diesen Thread setzen. Neu geladen wird nur, wenn sich
    /// `rules.toml` geändert hat. Ohne Projekt gilt das gemeinsame Regelwerk.
    fn regeln_setzen(&self, projekt: &str) -> Result<()> {
        if projekt.is_empty() {
            book::fuer_thread(None);
            return Ok(());
        }
        let dir = self.ordner(projekt);
        let stand = std::fs::metadata(dir.join("rules.toml"))
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos());
        let mut alle = self.regelwerke.lock().unwrap();
        let rb = match alle.get(projekt) {
            Some((s, rb)) if *s == stand => *rb,
            _ => {
                let rb = RuleBook::load(dir.is_dir().then_some(dir.as_path()))
                    .with_context(|| format!("Regeln des Projekts {projekt}"))?;
                let rb: &'static RuleBook = Box::leak(Box::new(rb));
                alle.insert(projekt.to_owned(), (stand, rb));
                rb
            }
        };
        book::fuer_thread(Some(rb));
        Ok(())
    }

    fn job_dir(&self, id: u64) -> PathBuf {
        self.dir.join(format!("{id:05}"))
    }

    fn save(&self, job: &Job) {
        let d = self.job_dir(job.id);
        let _ = std::fs::create_dir_all(&d);
        if let Ok(s) = serde_json::to_string_pretty(job) {
            let _ = std::fs::write(d.join("job.json"), s);
        }
    }

    fn with_job<T>(&self, id: u64, f: impl FnOnce(&mut Job) -> T) -> Option<T> {
        let mut st = self.state.lock().unwrap();
        st.jobs.iter_mut().find(|j| j.id == id).map(f)
    }
}

/// Fortschritt eines Laufs: Ereignisse an den Auftrag hängen.
struct JobProgress {
    shared: Arc<Shared>,
    id: u64,
}

impl Progress for JobProgress {
    fn event(&mut self, e: &Event) {
        if let Ok(v) = serde_json::to_value(e) {
            self.shared.with_job(self.id, |j| j.events.push(v));
        }
    }
}

fn info_event(text: &str) -> Value {
    json!({"event": "info", "text": text})
}

fn summary_of(tr: &maigrate_core::Translation) -> Value {
    use maigrate_core::rules::table::Status;
    let c = |s: Status, it: &mut dyn Iterator<Item = Status>| it.filter(|x| *x == s).count();
    let bs: Vec<_> = tr.scripts.iter().flat_map(|s| &s.batches).collect();
    json!({
        "dateien": tr.files,
        "datenbanken": tr.databases.len(),
        "tabellen": tr.tables.len(),
        "views": {
            "gesamt": tr.views.len(),
            "regel": c(Status::Ok, &mut tr.views.iter().map(|v| v.status)),
            "llm": c(Status::Warnung, &mut tr.views.iter().map(|v| v.status)),
            "fehlt": c(Status::Manuell, &mut tr.views.iter().map(|v| v.status)),
        },
        "procedures": {
            "gesamt": tr.procs.len(),
            "regel": c(Status::Ok, &mut tr.procs.iter().map(|v| v.status)),
            "llm": c(Status::Warnung, &mut tr.procs.iter().map(|v| v.status)),
            "fehlt": c(Status::Manuell, &mut tr.procs.iter().map(|v| v.status)),
        },
        "objekte": tr.objects.len(),
        "reihenfolge": tr.db_order,
        "skripte": {
            "gesamt": tr.scripts.len(),
            "batches": bs.len(),
            "regel": bs.iter().filter(|b| b.llm_reasons.is_empty() && b.missing.is_empty()).count(),
        },
    })
}

fn run_job(shared: &Arc<Shared>, id: u64) {
    let Some(req) = shared.with_job(id, |j| {
        j.status = "läuft".into();
        j.gestartet = Some(now());
        j.request.clone()
    }) else {
        return;
    };
    let out = shared.job_dir(id).join("ergebnis");
    let _ = std::fs::remove_dir_all(&out);
    let mut cfg = shared.cfg.clone();
    cfg.source.include.extend(req.nur.iter().cloned());
    cfg.source.exclude.extend(req.ohne.iter().cloned());
    cfg.gezielt = maigrate_core::config::Gezielt {
        objekte: req.objekte.clone(),
        hinweis: req.hinweis.clone(),
        llm_erzwingen: req.llm_erzwingen,
    };
    cfg.auswahl = maigrate_core::config::Auswahl {
        datenbanken: req.datenbanken.clone(),
        arten: req.arten.clone(),
    };
    // Neu übersetzen heisst: nicht die gespeicherte Antwort des LLM nehmen
    cfg.llm.fresh = !req.objekte.is_empty();
    cfg.llm.wissen = wiki::ordner_fuer(shared, &req.projekt)
        .into_iter()
        .map(|(_, p)| p.display().to_string())
        .collect();
    let quelle = PathBuf::from(req.quelle.trim());
    let mut progress = JobProgress {
        shared: shared.clone(),
        id,
    };
    let sh = shared.clone();
    let mut on_tr = |tr: &maigrate_core::Translation| {
        let s = summary_of(tr);
        sh.with_job(id, |j| {
            j.zusammenfassung = Some(json!({"übersetzung": s}));
            j.events.push(info_event("Übersetzung fertig"));
            if tr.db_order.len() > 1 {
                j.events.push(info_event(&format!(
                    "Reihenfolge der Datenbanken (Lineage): {}",
                    tr.db_order.join(" → ")
                )));
            }
        });
    };
    let regeln = shared.regeln_setzen(&req.projekt);
    let result: Result<Value> = regeln.and_then(|_| match req.kind.as_str() {
        "translate" => {
            let tr = runner::run_translate(&quelle, &cfg, &out)?;
            on_tr(&tr);
            Ok(json!({}))
        }
        "check" => {
            let (_, rep) = runner::run_check(&quelle, &cfg, &out, &mut on_tr, &mut progress)?;
            Ok(
                json!({"lauf": {"ok": rep.count(true), "fehler": rep.count(false), "abgebrochen": rep.aborted}}),
            )
        }
        "deploy" => {
            let (_, rep) =
                runner::run_deploy(&quelle, &cfg, &out, req.deploy, &mut on_tr, &mut progress)?;
            Ok(json!({"lauf": {
                "ok": rep.count(true), "fehler": rep.count(false), "abgebrochen": rep.aborted,
                "views": rep.views.len(), "views_ok": rep.views.iter().filter(|v| v.ok).count(),
                "procs": rep.procs.len(), "procs_ok": rep.procs.iter().filter(|v| v.ok).count(),
                "llm_aufrufe": rep.llm_calls,
            }}))
        }
        "test" => {
            std::fs::create_dir_all(&out)?;
            let (tr, rep) = runner::run_test(&quelle, &cfg, &out, req.sample)?;
            on_tr(&tr);
            Ok(json!({"test": {
                "views": rep.views_total, "vorhanden": rep.views_deployed,
                "gelesen": rep.tested.len(), "fehler": rep.failed(),
            }}))
        }
        k => bail!("Befehl {k} unbekannt"),
    });
    let job = shared.with_job(id, |j| {
        j.beendet = Some(now());
        match result {
            Ok(v) => {
                j.status = "fertig".into();
                let mut z = j.zusammenfassung.take().unwrap_or_else(|| json!({}));
                if let (Some(a), Some(b)) = (z.as_object_mut(), v.as_object()) {
                    a.extend(b.clone());
                }
                j.zusammenfassung = Some(z);
            }
            Err(e) => {
                j.status = "Fehler".into();
                j.fehler = Some(format!("{e:#}"));
            }
        }
        j.clone()
    });
    if let Some(j) = job {
        shared.save(&j);
    }
}

/// Neuen Auftrag prüfen und in die Warteschlange stellen.
fn enqueue(sh: &Arc<Shared>, mut r: JobRequest) -> Result<u64, String> {
    if r.projekt.is_empty() {
        r.projekt = sh.projekt_zu(&r.quelle);
    } else {
        let Some(p) = sh.projekte.finde(&r.projekt) else {
            return Err(format!("Projekt {} gibt es nicht", r.projekt));
        };
        if r.quelle.trim().is_empty() {
            r.quelle = p.pfad().map_err(|e| format!("{e:#}"))?.to_owned();
        } else if sh.projekt_zu(&r.quelle) != p.id {
            return Err(format!("Die Quelle gehört nicht zum Projekt «{}»", p.name));
        }
    }
    validate(&r)?;
    if !Path::new(r.quelle.trim()).exists() {
        return Err(format!("Quelle nicht gefunden: {}", r.quelle));
    }
    let id = {
        let mut st = sh.state.lock().unwrap();
        let id = st.next_id;
        st.next_id += 1;
        let job = Job {
            id,
            request: r,
            status: "wartet".into(),
            erstellt: now(),
            gestartet: None,
            beendet: None,
            fehler: None,
            zusammenfassung: None,
            events: Vec::new(),
        };
        sh.save(&job);
        st.jobs.push(job);
        st.queue.push_back(id);
        id
    };
    sh.wake.notify_one();
    Ok(id)
}

fn worker(shared: Arc<Shared>) {
    loop {
        let id = {
            let mut st = shared.state.lock().unwrap();
            loop {
                if let Some(id) = st.queue.pop_front() {
                    break id;
                }
                st = shared.wake.wait(st).unwrap();
            }
        };
        // Panik in einem Lauf darf den Dienst nicht beenden
        let sh = shared.clone();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_job(&sh, id)));
        if r.is_err() {
            let j = shared.with_job(id, |j| {
                j.status = "Fehler".into();
                j.fehler = Some("interner Fehler (Panik), siehe Konsole".into());
                j.beendet = Some(now());
                j.clone()
            });
            if let Some(j) = j {
                shared.save(&j);
            }
        }
    }
}

/// Liest frühere Läufe aus dem Ordner. Was beim Beenden lief oder wartete, gilt als abgebrochen.
fn load_jobs(dir: &Path) -> Vec<Job> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path().join("job.json");
        if let Ok(s) = std::fs::read_to_string(&p)
            && let Ok(mut j) = serde_json::from_str::<Job>(&s)
        {
            if j.status == "läuft" || j.status == "wartet" {
                j.status = "abgebrochen".into();
            }
            out.push(j);
        }
    }
    out.sort_by_key(|j| j.id);
    out
}

/// Passwort eines Benutzers setzen (legt ihn an). Ohne Passwort wird eines erzeugt;
/// zurück kommt das gesetzte Passwort.
pub fn set_password(cfg: &Config, name: &str, pw: Option<&str>) -> Result<String> {
    let pw = pw.map(str::to_owned).unwrap_or_else(auth::random_password);
    auth::set_password(Path::new(&cfg.server.jobs_dir), name, &pw)?;
    Ok(pw)
}

/// Startet den Dienst und blockiert.
pub fn serve(cfg: Config) -> Result<()> {
    let addr = format!("{}:{}", cfg.server.bind, cfg.server.port);
    let dir = PathBuf::from(&cfg.server.jobs_dir);
    std::fs::create_dir_all(&dir).with_context(|| format!("Ordner {}", dir.display()))?;
    let mut jobs = load_jobs(&dir);
    let mut haeufig: HashMap<String, usize> = HashMap::new();
    for j in &jobs {
        *haeufig
            .entry(j.request.quelle.trim().to_owned())
            .or_default() += 1;
    }
    let projekte = projekte::Ablage::laden(
        &dir,
        Path::new(&cfg.rules.dir),
        &zips(&cfg, &dir),
        &haeufig,
        now(),
    )?;
    // Läufe aus der Zeit vor den Projekten über ihre Quelle zuordnen
    for j in jobs.iter_mut().filter(|j| j.request.projekt.is_empty()) {
        if let Some(p) = projekte.zu_quelle(j.request.quelle.trim()) {
            j.request.projekt = p.id;
        }
    }
    let pfade = ablage::Pfade::laden(&dir)?;
    let next_id = jobs.iter().map(|j| j.id).max().unwrap_or(0) + 1;
    let shared = Arc::new(Shared {
        state: Mutex::new(State {
            jobs,
            queue: VecDeque::new(),
            next_id,
        }),
        wake: Condvar::new(),
        cfg,
        dir,
        sessions: auth::Sessions::default(),
        auftraege: Default::default(),
        projekte,
        pfade,
        regelwerke: Default::default(),
    });
    {
        let sh = shared.clone();
        std::thread::spawn(move || worker(sh));
    }
    let server = Server::http(&addr).map_err(|e| anyhow::anyhow!("{addr}: {e}"))?;
    let local = shared.cfg.server.bind == "127.0.0.1" || shared.cfg.server.bind == "localhost";
    let users = auth::load_users(&shared.dir)?;
    if !local && shared.cfg.server.token.is_empty() && users.is_empty() {
        eprintln!(
            "Achtung: Dienst hört auf {} ohne Anmeldung. Die Oberfläche zeigt Kunden-SQL; `maigrate passwort admin` ausführen.",
            shared.cfg.server.bind
        );
    } else if !users.is_empty() {
        println!(
            "Anmeldung mit Benutzer und Passwort ({} Benutzer).",
            users.len()
        );
    }
    println!("mAIgrate-Oberfläche: http://{addr}/");
    for req in server.incoming_requests() {
        let sh = shared.clone();
        // Jede Anfrage in einem eigenen Thread: eine langsame Anfrage (grosse Datei, Wartezeit
        // nach falschem Passwort) hält die anderen nicht auf. Läufe macht der Worker.
        std::thread::spawn(move || {
            if let Err(e) = handle(&sh, req) {
                eprintln!("Anfrage: {e:#}");
            }
        });
    }
    Ok(())
}

fn header(k: &str, v: &str) -> Header {
    Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap()
}

fn respond_json(req: Request, code: u16, v: &Value) -> Result<()> {
    let body = serde_json::to_vec(v)?;
    req.respond(
        Response::from_data(body)
            .with_status_code(code)
            .with_header(header("Content-Type", "application/json; charset=utf-8"))
            .with_header(header("Cache-Control", "no-store")),
    )?;
    Ok(())
}

fn respond_text(req: Request, code: u16, ctype: &str, body: Vec<u8>) -> Result<()> {
    req.respond(
        Response::from_data(body)
            .with_status_code(code)
            .with_header(header("Content-Type", ctype))
            // Oberfläche nach jedem Update neu laden, nicht aus dem Browser-Cache
            .with_header(header("Cache-Control", "no-cache")),
    )?;
    Ok(())
}

const INDEX: &str = include_str!("web/index.html");
const APP_JS: &str = include_str!("web/app.js");
const APP_CSS: &str = include_str!("web/app.css");
/// Markdown-Anzeige: marked 1:1 aus dem Projekt (MIT), damit es ohne Internet geht.
const MARKED: &str = include_str!("web/vendor/marked.min.js");
const NOTIZEN_JS: &str = include_str!("web/notizen.js");

/// Pfad und Query trennen; Query-Parameter dekodieren.
fn split_url(url: &str) -> (String, Vec<(String, String)>) {
    let (p, q) = url.split_once('?').unwrap_or((url, ""));
    let params = q
        .split('&')
        .filter(|s| !s.is_empty())
        .map(|kv| {
            let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
            (decode(k), decode(v))
        })
        .collect();
    (p.to_owned(), params)
}

fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                    out.push(v);
                    i += 2;
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Relativer Pfad im Ergebnisordner, ohne `..` und ohne absoluten Anfang.
fn safe_rel(p: &str) -> Option<PathBuf> {
    let p = Path::new(p);
    if p.is_absolute()
        || p.components()
            .any(|c| !matches!(c, std::path::Component::Normal(_)))
    {
        return None;
    }
    Some(p.to_path_buf())
}

fn list_files(root: &Path) -> Vec<Value> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(rel) = p.strip_prefix(root) {
                let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                out.push(json!({"pfad": rel.to_string_lossy().replace('\\', "/"), "bytes": size}));
            }
        }
    }
    out.sort_by(|a, b| a["pfad"].as_str().cmp(&b["pfad"].as_str()));
    out
}

/// Gleich lange Zeichenfolgen ohne frühen Abbruch vergleichen.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

/// Token aus `Authorization: Bearer …`.
fn kopf(req: &Request, name: &'static str) -> Option<String> {
    req.headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str().to_owned())
}

fn bearer(req: &Request) -> Option<String> {
    kopf(req, "Authorization").and_then(|h| h.strip_prefix("Bearer ").map(str::to_owned))
}

/// Zip-Dateien in einem Ordner, bis Tiefe 3.
fn find_zips(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() && depth < 3 {
            find_zips(&p, depth + 1, out);
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("zip")) {
            out.push(p);
        }
    }
}

/// Alle Zips: hochgeladene und die aus `[server] quellen_ordner`, neuste zuerst.
fn zips(cfg: &Config, jobs_dir: &Path) -> Vec<String> {
    let mut v = Vec::new();
    find_zips(&jobs_dir.join("quellen"), 0, &mut v);
    for d in &cfg.server.quellen_ordner {
        find_zips(Path::new(d), 0, &mut v);
    }
    v.sort_by_key(|p| std::cmp::Reverse(std::fs::metadata(p).and_then(|m| m.modified()).ok()));
    v.iter()
        .filter_map(|p| std::fs::canonicalize(p).ok())
        .map(|p| p.display().to_string())
        .collect()
}

impl Shared {
    /// Projekt zu einer Quelle; leer, wenn sie zu keinem gehört.
    fn projekt_zu(&self, quelle: &str) -> String {
        self.projekte
            .zu_quelle(quelle.trim())
            .map(|p| p.id)
            .unwrap_or_default()
    }
}

/// Projekte für Auswahl und Übersicht, mit Anzahl Läufen und offenen Einträgen.
fn projekte_ansicht(sh: &Shared) -> Result<Value> {
    sh.projekte.abgleich(&zips(&sh.cfg, &sh.dir), now())?;
    let laeufe: Vec<(String, Value)> = {
        let st = sh.state.lock().unwrap();
        let kurz = |j: &Job| json!({"id": j.id, "kind": j.request.kind, "status": j.status, "erstellt": j.erstellt});
        st.jobs
            .iter()
            .map(|j| (j.request.projekt.clone(), kurz(j)))
            .collect()
    };
    let von = |id: &str| -> Vec<&Value> {
        laeufe
            .iter()
            .filter(|(p, _)| p == id)
            .map(|(_, v)| v)
            .collect()
    };
    let liste: Vec<Value> = sh
        .projekte
        .alle()
        .iter()
        .map(|p| {
            let mut v = p.ansicht();
            let (l, dir) = (von(&p.id), sh.ordner(&p.id));
            v["laeufe"] = json!(l.len());
            v["letzter"] = json!(l.last());
            v["merkliste_offen"] = merkliste::load(&dir).map_or(Value::Null, |m| {
                json!(m.eintraege.iter().filter(|e| e.status == "offen").count())
            });
            v["nachlieferung_offen"] = json!(
                nachlieferung::load(&dir)
                    .iter()
                    .filter(|e| ["offen", "angefragt"].contains(&e.status.as_str()))
                    .count()
            );
            v
        })
        .collect();
    Ok(json!({"projekte": liste, "ohne_projekt": von("").len()}))
}

/// Projekt anlegen (`id` leer) oder ändern: `name`, `archiviert`, `quelle`.
fn projekt_aendern(sh: &Shared, id: &str, v: &Value) -> Result<String> {
    let quelle = v["quelle"].as_str().filter(|q| !q.trim().is_empty());
    if id.is_empty() {
        let q = quelle.context("Quelle fehlt")?;
        return Ok(sh.projekte.anlegen(v["name"].as_str(), q, now())?.id);
    }
    if let Some(n) = v["name"].as_str() {
        sh.projekte.umbenennen(id, n)?;
    }
    if let Some(a) = v["archiviert"].as_bool() {
        sh.projekte.archivieren(id, a)?;
    }
    if let Some(q) = quelle {
        let belegt: Vec<String> = {
            let st = sh.state.lock().unwrap();
            st.jobs.iter().map(|j| j.request.projekt.clone()).collect()
        };
        sh.projekte
            .quelle_setzen(id, q, |p| belegt.iter().any(|b| b == p))?;
    }
    Ok(id.to_owned())
}

/// Was die Oberfläche über eine Quelle wissen muss, bevor ein Lauf startet.
struct QuellInfo {
    /// Änderungszeit der Quelle und der lokalen Regeln.
    stand: (u64, u64),
    tr: maigrate_core::Translation,
    /// Datenbanken mit Anzahl je Objektart, für die Auswahl.
    inhalt: Value,
    /// Lineage der ganzen Quelle; die Oberfläche filtert auf die Auswahl.
    lineage: Herkunft,
}

fn mtime(p: &Path) -> Result<u64> {
    let t = std::fs::metadata(p)?.modified()?;
    Ok(t.duration_since(UNIX_EPOCH)?.as_secs())
}

/// Inhalt und Lineage einer Quelle. Dafür übersetzt mAIgrate die Quelle einmal nach den Regeln
/// (ohne LLM, ohne Teradata). Das Ergebnis bleibt im Speicher, bis sich die Datei oder die
/// lokalen Regeln ändern.
fn quell_info(sh: &Shared, pfad: &str) -> Result<Arc<QuellInfo>> {
    static CACHE: Mutex<Option<HashMap<String, Arc<QuellInfo>>>> = Mutex::new(None);
    // Nur Quellen, die zu einem Projekt gehören
    let projekt = sh.projekt_zu(pfad);
    if projekt.is_empty() {
        bail!("Quelle unbekannt");
    }
    sh.regeln_setzen(&projekt)?;
    let p = Path::new(pfad);
    let regeln = sh.ordner(&projekt).join("rules.toml");
    let stand = (mtime(p)?, mtime(&regeln).unwrap_or(0));
    if let Some(i) = CACHE.lock().unwrap().get_or_insert_default().get(pfad)
        && i.stand == stand
    {
        return Ok(i.clone());
    }
    let (tr, lineage) = maigrate_core::runner::translate_mit_herkunft(p, &sh.cfg)?;
    let mut dbs: Vec<Value> = Vec::new();
    for (db, art, n) in tr.inhalt() {
        match dbs.last_mut() {
            Some(d) if d["name"] == db.as_str() => {
                d["arten"][&art] = json!(n);
            }
            _ => dbs.push(json!({"name": db, "arten": {art: n}})),
        }
    }
    let info = Arc::new(QuellInfo {
        stand,
        tr,
        inhalt: json!({"datenbanken": dbs}),
        lineage,
    });
    CACHE
        .lock()
        .unwrap()
        .get_or_insert_default()
        .insert(pfad.to_owned(), info.clone());
    Ok(info)
}

/// Teradata-Code eines Laufs je `DB.NAME`: die Übersetzung, bei Einspiel-Läufen die
/// eingespielte Fassung (z. B. vom LLM).
fn lauf_code(sh: &Shared, id: u64) -> HashMap<String, Vec<String>> {
    let lies = |n: &str| -> Value {
        std::fs::read_to_string(sh.job_dir(id).join("ergebnis").join(n))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    };
    let mut m = HashMap::new();
    let (b, e) = (lies("bericht.json"), lies("einspielen.json"));
    for liste in [
        &b["views"],
        &b["procs"],
        &b["objects"],
        &e["views"],
        &e["procs"],
    ] {
        for o in liste.as_array().into_iter().flatten() {
            let sql: Vec<String> = match &o["sql"] {
                Value::String(s) if !s.is_empty() => vec![s.clone()],
                Value::Array(a) => a
                    .iter()
                    .filter_map(|x| x.as_str().map(str::to_owned))
                    .collect(),
                _ => continue,
            };
            let name = format!(
                "{}.{}",
                o["database"].as_str().unwrap_or_default(),
                o["name"].as_str().unwrap_or_default()
            );
            m.insert(name.to_uppercase(), sql);
        }
    }
    m
}

/// Lineage des Ziels: aus dem Code eines fertigen Laufs mit derselben Quelle, sonst aus der
/// Übersetzung nach den heutigen Regeln. Behalten wird nur die zuletzt gefragte.
fn ziel_lineage(sh: &Shared, pfad: &str, lauf: Option<u64>) -> Result<Arc<Herkunft>> {
    type Letzte = Option<(String, Arc<QuellInfo>, Arc<Herkunft>)>;
    static LETZTE: Mutex<Letzte> = Mutex::new(None);
    let info = quell_info(sh, pfad)?;
    let mut key = String::new();
    if let Some(id) = lauf {
        let Some(j) = sh.with_job(id, |j| j.clone()) else {
            bail!("Lauf {id} nicht gefunden");
        };
        if j.request.quelle.trim() != pfad {
            bail!("Lauf {id} hat eine andere Quelle");
        }
        key = format!("{id}/{}", j.beendet.unwrap_or(0));
    }
    if let Some((k, i, h)) = LETZTE.lock().unwrap().as_ref()
        && *k == key
        && Arc::ptr_eq(i, &info)
    {
        return Ok(h.clone());
    }
    let code = lauf.map(|id| lauf_code(sh, id)).unwrap_or_default();
    let h = Arc::new(maigrate_core::herkunft::ziel(
        &info.tr,
        &code,
        &info.lineage,
    ));
    *LETZTE.lock().unwrap() = Some((key, info, h.clone()));
    Ok(h)
}

/// Beschreibung zeigen oder ändern. `v`: `quelle`, `id`, dazu `tat` und je nach Tat `text`
/// und `version`.
fn beschreibung(sh: &Arc<Shared>, v: &Value, wann: &str) -> Result<Value> {
    let feld = |k: &str| v[k].as_str().unwrap_or_default().trim().to_owned();
    let (pfad, id) = (feld("quelle"), feld("id"));
    let info = quell_info(sh, &pfad)?;
    let Some(akte) = maigrate_core::beschreibung::Akte::neu(&info.lineage, &id) else {
        bail!("Das Objekt fehlt im Zip oder hat keinen Code");
    };
    let quelle = Path::new(&pfad)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let dir = sh.ordner(&sh.projekt_zu(&pfad));
    let o = beschreibungen::Objekt {
        akte: &akte,
        quelle: &quelle,
    };
    let version = v["version"].as_u64().unwrap_or(0);
    match v["tat"].as_str() {
        None => {}
        Some("speichern") => {
            beschreibungen::speichern(&dir, &o, version, &feld("text"), wann)?;
        }
        Some("uebernehmen") => {
            beschreibungen::uebernehmen(&dir, &o, version, wann)?;
        }
        Some("verwerfen") => {
            beschreibungen::verwerfen(&dir, &o, version)?;
        }
        Some("geprueft") => {
            beschreibungen::als_geprueft(&dir, &o, version, wann)?;
        }
        Some(tat) => beschreibungen::starte(
            sh,
            akte.clone(),
            quelle.clone(),
            dir.clone(),
            tat,
            wann.to_owned(),
            &sh.projekt_zu(&pfad),
        )?,
    }
    let llm = !sh.cfg.llm.url.is_empty();
    beschreibungen::ansicht(&dir, &o, &sh.auftraege, llm)
}

/// Dateiname für einen Upload: nur Buchstaben, Ziffern, `-_.`; Endung `.zip`.
fn upload_name(n: &str) -> Option<String> {
    let base = n.rsplit(['/', '\\']).next().unwrap_or(n);
    let clean: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "-_.".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let clean = clean.trim_start_matches('.').to_owned();
    (clean.to_lowercase().ends_with(".zip") && clean.len() > 4).then_some(clean)
}

/// Ordner einer Quelle mit Anzahl `.sql`-Dateien darunter (bis Tiefe 4).
fn folders(quelle: &Path) -> Result<Vec<Value>> {
    let src = maigrate_core::source::open(quelle)?;
    let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
    let paths = src.paths()?;
    for p in &paths {
        let parts: Vec<&str> = p.split('/').collect();
        for k in 1..parts.len().min(5) {
            *counts.entry(parts[..k].join("/")).or_default() += 1;
        }
    }
    let mut out: Vec<Value> = counts
        .into_iter()
        .map(|(p, n)| json!({"pfad": p, "dateien": n}))
        .collect();
    out.insert(0, json!({"pfad": "", "dateien": paths.len()}));
    Ok(out)
}

fn handle(sh: &Arc<Shared>, mut req: Request) -> Result<()> {
    let (path, params) = split_url(req.url());
    // Anmeldung: Seite, Skript und Stil sind ohne Daten. Die API braucht eine Sitzung
    // (Benutzer mit Passwort) oder das Token aus `[server] token` (für Skripte). Ohne
    // Benutzer und ohne Token ist der Dienst offen (nur lokal sinnvoll).
    let users = auth::load_users(&sh.dir).unwrap_or_default();
    let token = &sh.cfg.server.token;
    let given = bearer(&req);
    let user: Option<String> = given.as_deref().and_then(|t| {
        if !token.is_empty() && same(t, token) {
            Some("token".to_owned())
        } else {
            sh.sessions.user(t)
        }
    });
    let open = users.is_empty() && token.is_empty();
    if path == "/api/login" && req.method() == &Method::Post {
        let mut body = String::new();
        req.as_reader().read_to_string(&mut body)?;
        let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
        let name = v["name"].as_str().unwrap_or_default();
        let pw = v["passwort"].as_str().unwrap_or_default();
        let ok = users
            .iter()
            .find(|u| u.name == name)
            .is_some_and(|u| auth::verify(pw, &u.hash));
        if !ok {
            // Rateversuche bremsen
            std::thread::sleep(std::time::Duration::from_millis(800));
            return respond_json(
                req,
                401,
                &json!({"fehler": "Benutzer oder Passwort falsch", "anmeldung": true}),
            );
        }
        let t = sh.sessions.create(name);
        return respond_json(req, 200, &json!({"sitzung": t, "name": name}));
    }
    if path == "/api/ich" {
        return respond_json(
            req,
            200,
            &json!({"name": user, "anmeldung_noetig": !open && user.is_none(), "benutzer": !users.is_empty()}),
        );
    }
    if path.starts_with("/api/") && !open && user.is_none() {
        return respond_json(
            req,
            401,
            &json!({"fehler": "Anmeldung nötig", "anmeldung": true}),
        );
    }
    if path == "/api/logout" && req.method() == &Method::Post {
        if let Some(t) = &given {
            sh.sessions.remove(t);
        }
        return respond_json(req, 200, &json!({"ok": true}));
    }
    if path == "/api/passwort" && req.method() == &Method::Post {
        let mut body = String::new();
        req.as_reader().read_to_string(&mut body)?;
        let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
        let (alt, neu) = (
            v["alt"].as_str().unwrap_or_default(),
            v["neu"].as_str().unwrap_or_default(),
        );
        let Some(name) = user.filter(|u| u != "token") else {
            return respond_json(
                req,
                400,
                &json!({"fehler": "Nur mit Anmeldung als Benutzer"}),
            );
        };
        if !users
            .iter()
            .find(|u| u.name == name)
            .is_some_and(|u| auth::verify(alt, &u.hash))
        {
            std::thread::sleep(std::time::Duration::from_millis(800));
            return respond_json(req, 400, &json!({"fehler": "Bisheriges Passwort falsch"}));
        }
        if let Err(e) = auth::set_password(&sh.dir, &name, neu) {
            return respond_json(req, 400, &json!({"fehler": format!("{e:#}")}));
        }
        if let Some(t) = &given {
            sh.sessions.remove_others(&name, t);
        }
        return respond_json(req, 200, &json!({"ok": true}));
    }
    let param = |k: &str| params.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let method = req.method().clone();
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    // Projekt der Anfrage: gewähltes Projekt der Oberfläche, bei einem Lauf seines
    let projekt = match parts.as_slice() {
        ["api", "jobs", id, ..] => sh
            .with_job(id.parse().unwrap_or(0), |j| j.request.projekt.clone())
            .unwrap_or_default(),
        _ => param("projekt")
            .or_else(|| kopf(&req, "X-Projekt"))
            .unwrap_or_default(),
    };
    if !projekt.is_empty() && sh.projekte.finde(&projekt).is_none() && parts != ["api", "projekte"]
    {
        return respond_json(
            req,
            404,
            &json!({"fehler": format!("Projekt {projekt} gibt es nicht"), "projekt_fehlt": true}),
        );
    }
    if let ["api", "jobs", _, "chat", ..] = parts.as_slice()
        && let Err(e) = sh.regeln_setzen(&projekt)
    {
        return respond_json(req, 400, &json!({"fehler": format!("{e:#}")}));
    }
    match (&method, parts.as_slice()) {
        (Method::Get, [""]) => respond_text(req, 200, "text/html; charset=utf-8", INDEX.into()),
        (Method::Get, ["app.js"]) => respond_text(
            req,
            200,
            "application/javascript; charset=utf-8",
            APP_JS.into(),
        ),
        (Method::Get, ["notizen.js"]) => respond_text(
            req,
            200,
            "application/javascript; charset=utf-8",
            NOTIZEN_JS.into(),
        ),
        (Method::Get, ["marked.js"]) => respond_text(
            req,
            200,
            "application/javascript; charset=utf-8",
            MARKED.into(),
        ),
        (Method::Get, ["app.css"]) => {
            respond_text(req, 200, "text/css; charset=utf-8", APP_CSS.into())
        }
        (Method::Get, ["api", "info"]) => {
            let c = &sh.cfg;
            let v = json!({
                "mcp": c.mcp.url,
                "llm": if c.llm.url.is_empty() { Value::Null } else { json!(c.llm.model) },
                "llm_daten": c.llm.daten,
                "praefix": c.target.database_prefix,
                "eltern": c.target.parent_database,
                "parallel": c.mcp.parallel,
                "laeufe": sh.dir.display().to_string(),
            });
            respond_json(req, 200, &v)
        }
        // Speicher des LLM-Modells für die Kopfleiste
        // Mit `kurz` nur, ob das LLM gerade arbeitet, ohne Ollama zu fragen
        (Method::Get, ["api", "llm"]) => {
            let (anfragen, vor) = maigrate_core::llm::aktivitaet();
            let akt = json!({"anfragen": anfragen, "vor_s": vor});
            if param("kurz").is_some() {
                return respond_json(req, 200, &akt);
            }
            match maigrate_core::llm::speicher(&sh.cfg.llm) {
                Ok(mut v) => {
                    if v.is_object() {
                        v["anfragen"] = akt["anfragen"].clone();
                        v["vor_s"] = akt["vor_s"].clone();
                    }
                    respond_json(req, 200, &v)
                }
                Err(e) => respond_json(req, 502, &json!({"fehler": format!("{e:#}")})),
            }
        }
        (Method::Get, ["api", "projekte"]) => match projekte_ansicht(sh) {
            Ok(v) => respond_json(req, 200, &v),
            Err(e) => respond_json(req, 500, &json!({"fehler": format!("{e:#}")})),
        },
        (Method::Post, ["api", "projekte", rest @ ..]) if rest.len() < 2 => {
            let mut body = String::new();
            req.as_reader().read_to_string(&mut body)?;
            let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            match projekt_aendern(sh, rest.first().copied().unwrap_or_default(), &v) {
                Ok(id) => respond_json(req, 200, &json!({"id": id})),
                Err(e) => respond_json(req, 400, &json!({"fehler": format!("{e:#}")})),
            }
        }
        (Method::Post, ["api", "quellen"]) => {
            let Some(name) = param("name").as_deref().and_then(upload_name) else {
                return respond_json(req, 400, &json!({"fehler": "Nur .zip-Dateien"}));
            };
            let max = sh.cfg.server.max_upload_mb * 1024 * 1024;
            if req.body_length().is_some_and(|n| n as u64 > max) {
                return respond_json(
                    req,
                    413,
                    &json!({"fehler": format!("Grösser als {} MB", sh.cfg.server.max_upload_mb)}),
                );
            }
            let mut body = Vec::new();
            req.as_reader().take(max + 1).read_to_end(&mut body)?;
            if body.len() as u64 > max {
                return respond_json(
                    req,
                    413,
                    &json!({"fehler": format!("Grösser als {} MB", sh.cfg.server.max_upload_mb)}),
                );
            }
            if !body.starts_with(b"PK") {
                return respond_json(req, 400, &json!({"fehler": "Keine Zip-Datei"}));
            }
            let dir = sh.dir.join("quellen");
            std::fs::create_dir_all(&dir)?;
            let p = std::fs::canonicalize(&dir)?.join(&name);
            let pfad = p.display().to_string();
            // Ein Upload darf nie das Zip eines anderen Projekts überschreiben
            let ersetzen = param("ersetzen").is_some();
            let besitzer = sh.projekte.zu_quelle(&pfad);
            if let Some(b) = &besitzer
                && p.exists()
                && !(ersetzen && b.id == projekt)
            {
                let f = format!(
                    "Ein Zip mit diesem Namen gehört schon zum Projekt «{}». Für eine neue Fassung dort «Zip ersetzen» nehmen.",
                    b.name
                );
                return respond_json(req, 409, &json!({"fehler": f}));
            }
            // Erst daneben schreiben: ein abgebrochener Upload zerstört kein Zip
            let tmp = dir.join(format!("{name}.neu"));
            std::fs::write(&tmp, &body)?;
            std::fs::rename(&tmp, &p)?;
            let r = if ersetzen {
                projekt_aendern(sh, &projekt, &json!({"quelle": pfad}))
            } else if let Some(b) = besitzer {
                Ok(b.id)
            } else {
                projekt_aendern(sh, "", &json!({"quelle": pfad}))
            };
            match r {
                Ok(id) => respond_json(
                    req,
                    201,
                    &json!({"pfad": pfad, "name": name, "projekt": id}),
                ),
                Err(e) => respond_json(req, 400, &json!({"fehler": format!("{e:#}")})),
            }
        }
        (Method::Get, ["api", "quellen", "inhalt"]) => {
            match quell_info(sh, param("quelle").unwrap_or_default().trim()) {
                Ok(i) => respond_json(req, 200, &i.inhalt),
                Err(e) => respond_json(req, 400, &json!({"fehler": format!("{e:#}")})),
            }
        }
        // Lineage der Quelle oder des Ziels (`seite=ziel`, wahlweise mit `lauf`)
        (Method::Get, ["api", "quellen", was @ ("lineage" | "code")]) => {
            let q = param("quelle").unwrap_or_default();
            let q = q.trim();
            let antwort = |h: &Herkunft| -> (u16, Value) {
                if *was == "lineage" {
                    return (200, json!(h));
                }
                match h.code.get(&param("id").unwrap_or_default()) {
                    Some(c) => (200, json!({"text": c})),
                    None => (404, json!({"fehler": "Objekt nicht im Export"})),
                }
            };
            let r = if param("seite").as_deref() == Some("ziel") {
                ziel_lineage(sh, q, param("lauf").and_then(|l| l.parse().ok())).map(|h| antwort(&h))
            } else {
                quell_info(sh, q).map(|i| antwort(&i.lineage))
            };
            match r {
                Ok((code, v)) => respond_json(req, code, &v),
                Err(e) => respond_json(req, 400, &json!({"fehler": format!("{e:#}")})),
            }
        }
        (Method::Get, ["api", "quellen", "ordner"]) => {
            let Some(q) = param("quelle") else {
                return respond_json(req, 400, &json!({"fehler": "Quelle fehlt"}));
            };
            match folders(Path::new(q.trim())) {
                Ok(v) => respond_json(req, 200, &json!(v)),
                Err(e) => respond_json(req, 400, &json!({"fehler": format!("{e:#}")})),
            }
        }
        (Method::Get, ["api", "jobs"]) => {
            let st = sh.state.lock().unwrap();
            let list: Vec<Value> = st
                .jobs
                .iter()
                .rev()
                .map(|j| {
                    json!({"id": j.id, "request": j.request, "status": j.status, "erstellt": j.erstellt,
                       "gestartet": j.gestartet, "beendet": j.beendet, "fehler": j.fehler,
                       "zusammenfassung": j.zusammenfassung,
                       "position": st.queue.iter().position(|q| *q == j.id)})
                })
                .collect();
            drop(st);
            respond_json(req, 200, &json!(list))
        }
        (Method::Post, ["api", "jobs"]) => {
            let mut body = String::new();
            req.as_reader().read_to_string(&mut body)?;
            let r: JobRequest = match serde_json::from_str(&body) {
                Ok(r) => r,
                Err(e) => {
                    return respond_json(
                        req,
                        400,
                        &json!({"fehler": format!("Auftrag nicht lesbar: {e}")}),
                    );
                }
            };
            match enqueue(sh, r) {
                Ok(id) => respond_json(req, 201, &json!({"id": id})),
                Err(e) => respond_json(req, 400, &json!({"fehler": e})),
            }
        }
        (Method::Get, ["api", "jobs", id]) => {
            let id: u64 = id.parse().unwrap_or(0);
            let from: usize = param("from").and_then(|f| f.parse().ok()).unwrap_or(0);
            let v = sh.with_job(id, |j| {
                let ev: Vec<Value> = j.events.iter().skip(from).cloned().collect();
                json!({"id": j.id, "request": j.request, "status": j.status, "erstellt": j.erstellt,
                       "gestartet": j.gestartet, "beendet": j.beendet, "fehler": j.fehler,
                       "zusammenfassung": j.zusammenfassung, "events": ev, "events_total": j.events.len()})
            });
            match v {
                Some(v) => respond_json(req, 200, &v),
                None => respond_json(req, 404, &json!({"fehler": "Lauf nicht gefunden"})),
            }
        }
        (Method::Delete, ["api", "jobs", id]) => {
            let id: u64 = id.parse().unwrap_or(0);
            let removed = {
                let mut st = sh.state.lock().unwrap();
                let before = st.queue.len();
                st.queue.retain(|q| *q != id);
                let was_queued = st.queue.len() < before;
                if was_queued && let Some(j) = st.jobs.iter_mut().find(|j| j.id == id) {
                    j.status = "abgebrochen".into();
                    j.beendet = Some(now());
                }
                was_queued
            };
            if removed {
                if let Some(j) = sh.with_job(id, |j| j.clone()) {
                    sh.save(&j);
                }
                respond_json(req, 200, &json!({"ok": true}))
            } else {
                respond_json(
                    req,
                    409,
                    &json!({"fehler": "Nur wartende Läufe lassen sich abbrechen"}),
                )
            }
        }
        // Nachliefer-Liste (U9, U16)
        (Method::Get, ["api", "nachlieferung"]) => {
            if let Err(e) = sh.regeln_setzen(&projekt) {
                return respond_json(req, 400, &json!({"fehler": format!("{e:#}")}));
            }
            chat::nachtragen(sh, &projekt);
            let dir = sh.ordner(&projekt);
            respond_json(
                req,
                200,
                &json!({"eintraege": nachlieferung::load(&dir), "status": nachlieferung::STATUS}),
            )
        }
        (Method::Get, ["api", "nachlieferung.md"]) => {
            let dir = sh.ordner(&projekt);
            respond_text(
                req,
                200,
                "text/markdown; charset=utf-8",
                nachlieferung::markdown(&nachlieferung::load(&dir)).into_bytes(),
            )
        }
        (Method::Post, ["api", "nachlieferung"]) => {
            let mut body = String::new();
            req.as_reader().read_to_string(&mut body)?;
            let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let dir = sh.ordner(&projekt);
            let name = v["name"].as_str().unwrap_or_default();
            let wann = format!(
                "{}, {}",
                chat::today(),
                user.as_deref().unwrap_or("ohne Anmeldung")
            );
            let r = if v["loeschen"] == true {
                nachlieferung::remove(&dir, name).map(|_| nachlieferung::load(&dir))
            } else {
                nachlieferung::update(
                    &dir,
                    name,
                    v["status"].as_str(),
                    v["notiz"].as_str(),
                    v["nach"].as_u64().map(|n| n as usize),
                    &wann,
                )
            };
            match r {
                Ok(l) => respond_json(req, 200, &json!({"eintraege": l})),
                Err(e) => respond_json(req, 400, &json!({"fehler": format!("{e:#}")})),
            }
        }
        // Todos und Wissen: Markdown-Ordner der Anwendung und der Projekte
        (Method::Get, ["api", "pfade"]) => respond_json(req, 200, &ablage::ansicht(sh)),
        (Method::Get, ["api", "todos"]) => respond_json(req, 200, &todos::ansicht(sh)),
        (Method::Get, ["api", "wissen"]) => respond_json(req, 200, &wiki::ansicht(sh, &projekt)),
        (Method::Get, ["api", "wissen", "suche"]) => {
            let q = param("q").unwrap_or_default();
            respond_json(req, 200, &wiki::suche(sh, &projekt, &q))
        }
        (Method::Get, ["api", "wissen", "seite"]) => {
            let (b, p) = (
                param("bereich").unwrap_or_default(),
                param("pfad").unwrap_or_default(),
            );
            match wiki::seite(sh, &projekt, &b, &p) {
                Ok(v) => respond_json(req, 200, &v),
                Err(e) => respond_json(req, 400, &json!({"fehler": format!("{e:#}")})),
            }
        }
        (Method::Post, ["api", was @ ("pfade" | "todos" | "wissen")]) => {
            let mut body = String::new();
            req.as_reader().read_to_string(&mut body)?;
            let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let b = v["bereich"].as_str().unwrap_or_default();
            let r = match *was {
                "pfade" => ablage::Art::lies(v["art"].as_str().unwrap_or_default())
                    .and_then(|art| {
                        let pfad = v["pfad"].as_str().unwrap_or_default();
                        ablage::aendern(sh, b, art, pfad, v["verschieben"] == true)
                    })
                    .map(|n| json!({"verschoben": n})),
                "todos" if !ablage::bereiche(sh).iter().any(|x| x.0 == b) => {
                    Err(anyhow::anyhow!("Projekt {b} gibt es nicht"))
                }
                "todos" => {
                    let o = ablage::ordner(sh, b, ablage::Art::Todos);
                    todos::speichere(&o, &v, &chat::today()).map(|d| json!({"datei": d}))
                }
                _ => wiki::speichere(sh, &v).map(|p| json!({"pfad": p})),
            };
            match r {
                Ok(x) => respond_json(req, 200, &x),
                Err(e) => respond_json(req, 400, &json!({"fehler": format!("{e:#}")})),
            }
        }
        // Merklisten: was beim Durchsehen auffällt
        (Method::Get, ["api", "merkliste"]) => match merkliste::load(&sh.ordner(&projekt)) {
            Ok(l) => respond_json(req, 200, &json!(l)),
            Err(e) => respond_json(req, 500, &json!({"fehler": format!("{e:#}")})),
        },
        (Method::Get, ["api", "merkliste.md"]) => {
            let l = merkliste::load(&sh.ordner(&projekt));
            match l.and_then(|l| merkliste::markdown(&l, param("liste").as_deref())) {
                Ok(m) => respond_text(req, 200, "text/markdown; charset=utf-8", m.into_bytes()),
                Err(e) => respond_json(req, 400, &json!({"fehler": format!("{e:#}")})),
            }
        }
        (Method::Post, ["api", "merkliste"]) => {
            let mut body = String::new();
            req.as_reader().read_to_string(&mut body)?;
            let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let dir = sh.ordner(&projekt);
            let wann = format!(
                "{}, {}",
                chat::today(),
                user.as_deref().unwrap_or("ohne Anmeldung")
            );
            let id = v["id"].as_u64().unwrap_or(0);
            let r = if let Some(n) = v["liste_neu"].as_str() {
                merkliste::liste_neu(&dir, n).map(|_| (0, true))
            } else if let Some(alt) = v["liste_um"].as_str() {
                merkliste::liste_um(&dir, alt, v["name"].as_str().unwrap_or_default())
                    .map(|_| (0, false))
            } else if let Some(n) = v["liste_weg"].as_str() {
                merkliste::liste_weg(&dir, n).map(|_| (0, false))
            } else if v["neu"].is_object() {
                serde_json::from_value(v["neu"].clone())
                    .map_err(anyhow::Error::from)
                    .and_then(|e| merkliste::add(&dir, e, &wann))
            } else if v["loeschen"] == true {
                merkliste::remove(&dir, id).map(|_| (id, false))
            } else {
                let a = merkliste::Aenderung {
                    status: v["status"].as_str(),
                    notiz: v["notiz"].as_str(),
                    liste: v["liste"].as_str(),
                    nach: v["nach"].as_u64().map(|n| n as usize),
                };
                merkliste::update(&dir, id, &a, &wann).map(|_| (id, false))
            };
            match r.and_then(|(id, neu)| Ok((id, neu, merkliste::load(&dir)?))) {
                Ok((id, neu, l)) => respond_json(
                    req,
                    200,
                    &json!({"id": id, "neu": neu, "listen": l.listen, "eintraege": l.eintraege}),
                ),
                Err(e) => respond_json(req, 400, &json!({"fehler": format!("{e:#}")})),
            }
        }
        // Beschreibung eines Objekts der Quelle (F22–F25): lesen, ändern, LLM beauftragen
        (Method::Get | Method::Post, ["api", "beschreibung"]) => {
            let v: Value = if method == Method::Post {
                let mut body = String::new();
                req.as_reader().read_to_string(&mut body)?;
                serde_json::from_str(&body).unwrap_or(Value::Null)
            } else {
                json!({"quelle": param("quelle"), "id": param("id")})
            };
            let wann = format!(
                "{}, {}",
                chat::today(),
                user.as_deref().unwrap_or("ohne Anmeldung")
            );
            match beschreibung(sh, &v, &wann) {
                Ok(x) => respond_json(req, 200, &x),
                Err(e) => respond_json(req, 400, &json!({"fehler": format!("{e:#}")})),
            }
        }
        // Chat zum Lauf (C1, C2)
        (Method::Get, ["api", "jobs", id, "chat"]) => {
            let id: u64 = id.parse().unwrap_or(0);
            let Some(job) = sh.with_job(id, |j| j.clone()) else {
                return respond_json(req, 404, &json!({"fehler": "Lauf nicht gefunden"}));
            };
            let v = json!({"fragen": chat::fragen(sh, &job), "verlauf": chat::verlauf(sh, id),
                           "llm": !sh.cfg.llm.url.is_empty()});
            respond_json(req, 200, &v)
        }
        // Quelltext einer Datei aus der Quelle des Laufs (Skripte haben ihn nicht im Bericht)
        (Method::Get, ["api", "jobs", id, "quelltext"]) => {
            let id: u64 = id.parse().unwrap_or(0);
            let Some(job) = sh.with_job(id, |j| j.clone()) else {
                return respond_json(req, 404, &json!({"fehler": "Lauf nicht gefunden"}));
            };
            let datei = param("datei").unwrap_or_default();
            let f = maigrate_core::source::open(Path::new(job.request.quelle.trim()))
                .and_then(|s| s.files())
                .ok()
                .and_then(|v| v.into_iter().find(|f| f.path == datei));
            match f {
                Some(f) => respond_json(req, 200, &json!({"text": f.text})),
                None => respond_json(req, 404, &json!({"fehler": "Datei nicht in der Quelle"})),
            }
        }
        // Code zu einer Rückfrage: alle Stellen, MS SQL neben Teradata
        (Method::Get, ["api", "jobs", id, "stellen"]) => {
            let id: u64 = id.parse().unwrap_or(0);
            let Some(job) = sh.with_job(id, |j| j.clone()) else {
                return respond_json(req, 404, &json!({"fehler": "Lauf nicht gefunden"}));
            };
            let (art, name) = (
                param("art").unwrap_or_default(),
                param("name").unwrap_or_default(),
            );
            if name.is_empty() || name.len() > 200 || !["aufruf", "fehlt"].contains(&art.as_str()) {
                return respond_json(req, 400, &json!({"fehler": "art oder name fehlt"}));
            }
            let p = sh.job_dir(id).join("ergebnis").join("bericht.json");
            let Some(b) = std::fs::read_to_string(p)
                .ok()
                .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            else {
                return respond_json(
                    req,
                    404,
                    &json!({"fehler": "Dieser Lauf hat keinen Bericht mit Code"}),
                );
            };
            let v = stellen::stellen(&b, std::path::Path::new(&job.request.quelle), &art, &name);
            respond_json(req, 200, &v)
        }
        (Method::Post, ["api", "jobs", id, "chat"]) => {
            let id: u64 = id.parse().unwrap_or(0);
            let mut body = String::new();
            req.as_reader().read_to_string(&mut body)?;
            let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let text = v["text"].as_str().unwrap_or_default().trim().to_owned();
            if text.is_empty() || text.len() > 4000 {
                return respond_json(req, 400, &json!({"fehler": "Text fehlt oder ist zu lang"}));
            }
            let Some(job) = sh.with_job(id, |j| j.clone()) else {
                return respond_json(req, 404, &json!({"fehler": "Lauf nicht gefunden"}));
            };
            let objekt = v["objekt"]
                .as_str()
                .filter(|o| !o.is_empty() && o.len() <= 300);
            let a = chat::ask(sh, &job, &text, user.as_deref().unwrap_or(""), objekt);
            respond_json(req, 200, &a)
        }
        (Method::Post, ["api", "jobs", id, "chat", "aktion"]) => {
            let id: u64 = id.parse().unwrap_or(0);
            let mut body = String::new();
            req.as_reader().read_to_string(&mut body)?;
            let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let Some(job) = sh.with_job(id, |j| j.clone()) else {
                return respond_json(req, 404, &json!({"fehler": "Lauf nicht gefunden"}));
            };
            match chat::act(
                sh,
                &job,
                &v["aktion"],
                v["frage"].as_str(),
                user.as_deref().unwrap_or(""),
            ) {
                Ok(r) => respond_json(req, 200, &r),
                Err(e) => respond_json(req, 400, &json!({"fehler": format!("{e:#}")})),
            }
        }
        (Method::Get, ["api", "jobs", id, "dateien"]) => {
            let id: u64 = id.parse().unwrap_or(0);
            let files = list_files(&sh.job_dir(id).join("ergebnis"));
            respond_json(req, 200, &json!(files))
        }
        (Method::Get, ["api", "jobs", id, "datei"]) => {
            let id: u64 = id.parse().unwrap_or(0);
            let Some(rel) = param("pfad").as_deref().and_then(safe_rel) else {
                return respond_json(req, 400, &json!({"fehler": "Pfad ungültig"}));
            };
            let p = sh.job_dir(id).join("ergebnis").join(rel);
            match std::fs::read(&p) {
                Ok(b) => {
                    let ct = if p.extension().is_some_and(|e| e == "json") {
                        "application/json; charset=utf-8"
                    } else {
                        "text/plain; charset=utf-8"
                    };
                    respond_text(req, 200, ct, b)
                }
                Err(_) => respond_json(req, 404, &json!({"fehler": "Datei nicht gefunden"})),
            }
        }
        _ => respond_json(req, 404, &json!({"fehler": "nicht gefunden"})),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(kind: &str) -> JobRequest {
        JobRequest {
            kind: kind.into(),
            projekt: String::new(),
            quelle: "x.zip".into(),
            nur: vec![],
            ohne: vec![],
            deploy: DeployOptions::default(),
            sample: None,
            voll_bestaetigt: false,
            objekte: vec![],
            hinweis: String::new(),
            llm_erzwingen: false,
            datenbanken: vec![],
            arten: vec![],
        }
    }

    #[test]
    fn volle_laeufe_brauchen_bestaetigung() {
        assert!(validate(&req("translate")).is_ok());
        assert!(validate(&req("check")).is_ok());
        assert!(validate(&req("deploy")).is_err());
        assert!(validate(&req("test")).is_err());
        let mut r = req("deploy");
        r.deploy.views_sample = Some(5);
        r.deploy.procs_sample = Some(5);
        assert!(validate(&r).is_ok());
        let mut r = req("deploy");
        r.deploy.views_only = true;
        r.deploy.views_sample = Some(5);
        assert!(validate(&r).is_ok());
        let mut r = req("deploy");
        r.deploy.dry_run = true;
        assert!(validate(&r).is_ok());
        let mut r = req("test");
        r.voll_bestaetigt = true;
        assert!(validate(&r).is_ok());
        assert!(validate(&req("loeschen")).is_err());
        // Gezielt aus dem Chat: kein voller Lauf
        let mut r = req("deploy");
        r.objekte = vec!["MG_A.V".into()];
        assert!(validate(&r).is_ok());
    }

    #[test]
    fn upload_namen() {
        assert_eq!(
            upload_name("Auszug 2026.zip").as_deref(),
            Some("Auszug_2026.zip")
        );
        assert_eq!(upload_name("../../x.zip").as_deref(), Some("x.zip"));
        assert_eq!(upload_name("x.sql"), None);
        assert_eq!(upload_name(".zip"), None);
    }

    #[test]
    fn token_vergleich() {
        assert!(same("abc", "abc"));
        assert!(!same("abc", "abd"));
        assert!(!same("abc", "abcd"));
    }

    #[test]
    fn pfade_im_ergebnisordner() {
        assert!(safe_rel("sql/db/views/v.sql").is_some());
        assert!(safe_rel("../x").is_none());
        assert!(safe_rel("/etc/passwd").is_none());
        assert!(safe_rel("a/../../b").is_none());
        assert_eq!(decode("a%2Fb+c"), "a/b c");
    }
}
