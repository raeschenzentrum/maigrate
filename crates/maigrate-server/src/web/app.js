// mAIgrate – Web-Oberfläche. Ohne Bibliotheken; spricht die JSON-API des Dienstes.
"use strict";

// ---------------------------------------------------------------- Texte (Deutsch, Englisch)

const TEXT = {
  de: {
    nav_runs: "Läufe", nav_settings: "Einstellungen",
    connected: "verbunden", offline: "Dienst nicht erreichbar",
    new_run: "Neuer Lauf",
    s1: "Quelle", s1_help: "Zip-Datei mit den exportierten MS-SQL-Skripten.",
    upload: "Zip hochladen …", uploading: "lade hoch …", other_path: "Anderen Pfad auf dem Server eingeben",
    path_ph: "Pfad zu Zip oder Verzeichnis auf dem Server", no_sources: "Noch keine Zip-Datei. Bitte hochladen.",
    s2: "Umfang", whole: "Ganze Quelle", some: "Nur ausgewählte Ordner",
    s2_help: "Häkchen entfernen bei Ordnern, die nicht übersetzt werden sollen, z. B. Ladeprozesse.",
    files: "Dateien", loading: "lade …", all_on: "alle", all_off: "keine",
    advanced: "Erweitert: Muster (für Fachleute)",
    adv_help: "Ein Muster je Zeile. «Nur»: nur diese Dateien lesen. «Ohne»: diese weglassen. * steht für beliebige Zeichen ohne /, ** auch über Ordner hinweg. Beispiel: **/3-Ladeprozesse",
    only: "Nur", without: "Ohne",
    s3: "Was soll passieren?",
    k_translate: "Übersetzen", k_translate_d: "Nach Teradata übersetzen und Bericht erstellen. Nichts auf Teradata.",
    k_check: "Prüfen", k_check_d: "Jede Tabelle in der Prüf-Datenbank anlegen und wieder löschen.",
    k_deploy: "Einspielen", k_deploy_d: "Datenbanken, Tabellen, Views, Procedures auf Teradata anlegen.",
    k_test: "Objekttest", k_test_d: "Eingespielte Views lesen und Fehler finden.",
    s4: "Optionen",
    what: "Was einspielen", w_all: "Alles", w_views: "Nur Views", w_procs: "Nur Procedures",
    what_help: "«Nur Views» und «Nur Procedures» setzen voraus, dass Datenbanken und Tabellen schon bestehen.",
    sample: "Stichprobe", sample_v: "Views", sample_p: "Procedures",
    sample_help: "So viele Objekte werden eingespielt. Leer = alle (voller Lauf, braucht eine Bestätigung).",
    test_help: "So viele eingespielte Views werden gelesen. Leer = alle.",
    dry: "Nur planen", dry_d: "Nichts an Teradata senden; zeigt, was gesendet würde.",
    replace: "Bestehende Tabellen ersetzen", replace_d: "Löscht Tabellen in mAIgrate-Datenbanken und legt sie neu an. Daten darin gehen verloren.",
    full_warn: "Voller Lauf über alle Views bzw. Procedures.", full_ok: "Ich bestätige den vollen Lauf.",
    full_confirm: "Voller Lauf über alle Views bzw. Procedures starten?",
    start: "Lauf starten", need_source: "Bitte eine Quelle wählen.", need_full: "Stichprobe angeben oder den vollen Lauf bestätigen.",
    none_selected: "Kein Ordner ausgewählt.",
    runs: "Läufe", no_runs: "noch keine",
    welcome_t: "So funktioniert mAIgrate",
    welcome: ["Links eine Quelle wählen oder eine Zip-Datei hochladen.", "Optional Ordner abwählen, die nicht dazugehören.",
      "«Übersetzen» starten. Der Bericht zeigt, was über Regeln geht, was das LLM braucht und welche Objekte fehlen.",
      "Danach «Einspielen» mit einer Stichprobe und den «Objekttest»."],
    tabs: { fortschritt: "Fortschritt", uebersicht: "Übersicht", objekte: "Objekte", lauf: "Einspielen / Prüfung", objekttest: "Objekttest", dateien: "Dateien" },
    created: "erstellt", duration: "Dauer", cancel: "abbrechen",
    status: { wartet: "wartet", "läuft": "läuft", fertig: "fertig", Fehler: "Fehler", abgebrochen: "abgebrochen" },
    waiting: "wartet auf frühere Läufe", no_phases: "Übersetzen meldet nur das Ende.", messages: "Meldungen",
    nothing: "Noch keine Ergebnisse.", report: "Bericht", translation: "Übersetzung",
    kp: { files: "Dateien", dbs: "Datenbanken", tables: "Tabellen", views: "Views", v_rule: "Views über Regeln", v_llm: "Views LLM nötig",
      v_miss: "Views Objekt fehlt", procs: "Procedures", p_rule: "Procedures über Regeln", p_llm: "Procedures LLM nötig", p_miss: "Procedures Objekt fehlt",
      objs: "Functions, Trigger …", scripts: "Skripte", batches: "Skript-Batches über Regeln", st_ok: "Statements ok", st_bad: "Statements nicht ok",
      v_dep: "Views eingespielt", p_dep: "Procedures eingespielt", llm: "LLM-Aufrufe", stmts: "Statements", ok: "ok", notok: "nicht ok", skipped: "nicht gesendet",
      t_views: "Views im Bestand", t_there: "auf Teradata", t_read: "gelesen", t_err: "Fehler" },
    check_t: "Prüfung", deploy_t: "Einspielen", test_t: "Objekttest", aborted: "Abgebrochen",
    all_kinds: "alle Arten", any_state: "jeder Stand", st_ok: "ok / über Regeln", st_warn: "LLM nötig / Warnung / offen", st_man: "manuell / Objekt fehlt",
    deployed: "eingespielt", dep_bad: "beim Einspielen nicht ok", search: "Name, Datenbank oder Grund suchen", of: "von", no_report: "Kein Bericht in diesem Lauf.",
    col: { kind: "Art", db: "Datenbank", name: "Name", state: "Stand", deploy: "Einspielen", reason: "Grund", object: "Objekt", action: "Aktion",
      error: "Fehler", origin: "Herkunft", tries: "Versuche", view: "View" },
    no_sql: "– (kein SQL)", no_run: "Dieser Lauf hat nichts eingespielt oder geprüft.", bad_stmts: "Statements nicht ok",
    bad_objs: "Views und Procedures nicht eingespielt", not_sent: "Nicht gesendet", no_test: "Kein Objekttest in diesem Lauf.",
    all_views_ok: "Alle gelesenen Views ok.", no_files: "Keine Dateien.", file_search: "Datei suchen", pick_file: "Datei wählen",
    big_file: "Datei gross; Inhalt über die Tabs Objekte bzw. Einspielen ansehen.",
    st: { Ok: "über Regeln", Warnung: "LLM nötig", Manuell: "Objekt fehlt" },
    st_table: { Ok: "ok", Warnung: "Warnung", Manuell: "manuell" },
    st_other: { Ok: "über Regeln", Warnung: "offen", Manuell: "manuell" },
    art: { Tabelle: "Tabelle", View: "View", Procedure: "Procedure", Function: "Function", Trigger: "Trigger", Synonym: "Synonym", Sequence: "Sequence", Skript: "Skript" },
    set_t: "Einstellungen", lang: "Sprache", lang_help: "Gilt für diesen Browser. Berichte, Gründe und Meldungen des Dienstes bleiben deutsch.",
    conn_t: "Verbindung", cfg_help: "Diese Werte stehen in maigrate.local.toml auf dem Server.",
    c_mcp: "Teradata (MCP-Server)", c_llm: "LLM-Modell", c_data: "Tabelleninhalte ans LLM", c_prefix: "Präfix der Datenbanken", c_parent: "Eltern-Datenbank",
    c_par: "Verbindungen beim Einspielen", c_dir: "Ordner der Läufe", yes: "ja", no: "nein", off: "aus",
    token_t: "Anmeldung", logout: "Token im Browser vergessen", logged_out: "Token entfernt. Beim nächsten Aufruf fragt die Seite neu.",
    token_ask: "Zugangs-Token für mAIgrate:",
    login_t: "Anmelden", user: "Benutzer", password: "Passwort", login: "Anmelden", login_bad: "Benutzer oder Passwort falsch.",
    signed_in: "Angemeldet als", logout2: "Abmelden", pw_t: "Passwort ändern", pw_old: "Bisheriges Passwort", pw_new: "Neues Passwort",
    pw_new2: "Neues Passwort wiederholen", pw_save: "Passwort ändern", pw_help: "Mindestens 10 Zeichen. Andere Sitzungen werden danach beendet.",
    pw_diff: "Die neuen Passwörter stimmen nicht überein.", pw_ok: "Passwort geändert.",
  },
  en: {
    nav_runs: "Runs", nav_settings: "Settings",
    connected: "connected", offline: "Service not reachable",
    new_run: "New run",
    s1: "Source", s1_help: "Zip file with the exported MS SQL scripts.",
    upload: "Upload zip …", uploading: "uploading …", other_path: "Enter another path on the server",
    path_ph: "Path to zip or folder on the server", no_sources: "No zip file yet. Please upload one.",
    s2: "Scope", whole: "Whole source", some: "Selected folders only",
    s2_help: "Untick folders that should not be translated, e.g. load processes.",
    files: "files", loading: "loading …", all_on: "all", all_off: "none",
    advanced: "Advanced: patterns (for experts)",
    adv_help: "One pattern per line. “Only”: read only these files. “Without”: leave these out. * matches any characters except /, ** across folders. Example: **/3-Ladeprozesse",
    only: "Only", without: "Without",
    s3: "What should happen?",
    k_translate: "Translate", k_translate_d: "Translate to Teradata and write a report. Nothing on Teradata.",
    k_check: "Check", k_check_d: "Create each table in the check database and drop it again.",
    k_deploy: "Deploy", k_deploy_d: "Create databases, tables, views, procedures on Teradata.",
    k_test: "Object test", k_test_d: "Read deployed views and find errors.",
    s4: "Options",
    what: "What to deploy", w_all: "Everything", w_views: "Views only", w_procs: "Procedures only",
    what_help: "“Views only” and “Procedures only” need databases and tables to exist already.",
    sample: "Sample", sample_v: "Views", sample_p: "Procedures",
    sample_help: "This many objects are deployed. Empty = all (full run, needs confirmation).",
    test_help: "This many deployed views are read. Empty = all.",
    dry: "Plan only", dry_d: "Send nothing to Teradata; shows what would be sent.",
    replace: "Replace existing tables", replace_d: "Drops tables in mAIgrate databases and creates them again. Their data is lost.",
    full_warn: "Full run over all views or procedures.", full_ok: "I confirm the full run.",
    full_confirm: "Start a full run over all views or procedures?",
    start: "Start run", need_source: "Please choose a source.", need_full: "Enter a sample or confirm the full run.",
    none_selected: "No folder selected.",
    runs: "Runs", no_runs: "none yet",
    welcome_t: "How mAIgrate works",
    welcome: ["Choose a source on the left or upload a zip file.", "Optionally untick folders that do not belong.",
      "Start “Translate”. The report shows what works by rules, what needs the LLM and which objects are missing.",
      "Then “Deploy” with a sample and the “Object test”."],
    tabs: { fortschritt: "Progress", uebersicht: "Summary", objekte: "Objects", lauf: "Deploy / Check", objekttest: "Object test", dateien: "Files" },
    created: "created", duration: "duration", cancel: "cancel",
    status: { wartet: "waiting", "läuft": "running", fertig: "done", Fehler: "error", abgebrochen: "cancelled" },
    waiting: "waiting for earlier runs", no_phases: "Translate only reports the end.", messages: "Messages",
    nothing: "No results yet.", report: "Report", translation: "Translation",
    kp: { files: "Files", dbs: "Databases", tables: "Tables", views: "Views", v_rule: "Views by rules", v_llm: "Views need LLM",
      v_miss: "Views object missing", procs: "Procedures", p_rule: "Procedures by rules", p_llm: "Procedures need LLM", p_miss: "Procedures object missing",
      objs: "Functions, triggers …", scripts: "Scripts", batches: "Script batches by rules", st_ok: "Statements ok", st_bad: "Statements not ok",
      v_dep: "Views deployed", p_dep: "Procedures deployed", llm: "LLM calls", stmts: "Statements", ok: "ok", notok: "not ok", skipped: "not sent",
      t_views: "Views in source", t_there: "on Teradata", t_read: "read", t_err: "Errors" },
    check_t: "Check", deploy_t: "Deploy", test_t: "Object test", aborted: "Aborted",
    all_kinds: "all kinds", any_state: "any state", st_ok: "ok / by rules", st_warn: "needs LLM / warning / open", st_man: "manual / object missing",
    deployed: "deployed", dep_bad: "not ok when deployed", search: "Search name, database or reason", of: "of", no_report: "No report in this run.",
    col: { kind: "Kind", db: "Database", name: "Name", state: "State", deploy: "Deploy", reason: "Reason", object: "Object", action: "Action",
      error: "Error", origin: "Origin", tries: "Tries", view: "View" },
    no_sql: "– (no SQL)", no_run: "This run did not deploy or check anything.", bad_stmts: "Statements not ok",
    bad_objs: "Views and procedures not deployed", not_sent: "Not sent", no_test: "No object test in this run.",
    all_views_ok: "All views read are ok.", no_files: "No files.", file_search: "Search file", pick_file: "Choose a file",
    big_file: "Large file; see the Objects or Deploy tabs.",
    st: { Ok: "by rules", Warnung: "needs LLM", Manuell: "object missing" },
    st_table: { Ok: "ok", Warnung: "warning", Manuell: "manual" },
    st_other: { Ok: "by rules", Warnung: "open", Manuell: "manual" },
    art: { Tabelle: "Table", View: "View", Procedure: "Procedure", Function: "Function", Trigger: "Trigger", Synonym: "Synonym", Sequence: "Sequence", Skript: "Script" },
    set_t: "Settings", lang: "Language", lang_help: "Applies to this browser. Reports, reasons and service messages stay in German.",
    conn_t: "Connection", cfg_help: "These values are set in maigrate.local.toml on the server.",
    c_mcp: "Teradata (MCP server)", c_llm: "LLM model", c_data: "Table contents to the LLM", c_prefix: "Database prefix", c_parent: "Parent database",
    c_par: "Connections when deploying", c_dir: "Folder for runs", yes: "yes", no: "no", off: "off",
    token_t: "Sign-in", logout: "Forget token in this browser", logged_out: "Token removed. The page asks again on the next request.",
    token_ask: "Access token for mAIgrate:",
    login_t: "Sign in", user: "User", password: "Password", login: "Sign in", login_bad: "Wrong user or password.",
    signed_in: "Signed in as", logout2: "Sign out", pw_t: "Change password", pw_old: "Current password", pw_new: "New password",
    pw_new2: "Repeat new password", pw_save: "Change password", pw_help: "At least 10 characters. Other sessions are ended afterwards.",
    pw_diff: "The new passwords do not match.", pw_ok: "Password changed.",
  },
};
let lang = localStorage.getItem("lang") || (navigator.language || "de").slice(0, 2);
if (!TEXT[lang]) lang = "de";
const T = () => TEXT[lang];

// ---------------------------------------------------------------- Hilfen

const $ = (s, el = document) => el.querySelector(s);
const $$ = (s, el = document) => [...el.querySelectorAll(s)];
const esc = (s) => String(s ?? "").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const kb = (b) => (b > 1048576 ? (b / 1048576).toFixed(1) + " MB" : (b / 1024).toFixed(0) + " KB");
const dauer = (a, b) => {
  if (!a) return "";
  const s = Math.max(0, (b || Date.now() / 1000) - a);
  return s >= 60 ? `${Math.floor(s / 60)} min ${String(Math.round(s % 60)).padStart(2, "0")} s` : `${Math.round(s)} s`;
};
const zeit = (t) => (t ? new Date(t * 1000).toLocaleString(lang === "de" ? "de-CH" : "en-GB") : "");

// Anmeldung: Sitzung aus POST /api/login, im Browser als «token» gespeichert
let asking = null, me = null;
const askToken = () => asking || (asking = new Promise((res) => {
  const t = T();
  const ov = document.createElement("div");
  ov.className = "login";
  ov.innerHTML = `<form class="card"><div class="brand">m<b>AI</b>grate</div><h2>${t.login_t}</h2>
    <label>${t.user}<input id="l-user" type="text" autocomplete="username" value="${esc(localStorage.getItem("user") || "admin")}"></label>
    <label>${t.password}<input id="l-pw" type="password" autocomplete="current-password"></label>
    <button class="btn block" type="submit">${t.login}</button><div class="msg" id="l-msg"></div></form>`;
  document.body.appendChild(ov);
  $("#l-pw", ov).focus();
  $("form", ov).onsubmit = async (e) => {
    e.preventDefault();
    const name = $("#l-user", ov).value.trim(), passwort = $("#l-pw", ov).value;
    const r = await fetch("/api/login", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ name, passwort }) });
    if (!r.ok) { $("#l-msg", ov).textContent = t.login_bad; $("#l-pw", ov).select(); return; }
    const b = await r.json();
    localStorage.setItem("token", b.sitzung); localStorage.setItem("user", b.name); me = b.name;
    ov.remove(); asking = null; res(true);
  };
}));
const api = async (path, opts = {}, retry = true) => {
  const headers = Object.assign({}, opts.headers || {});
  const tok = localStorage.getItem("token");
  if (tok) headers.Authorization = "Bearer " + tok;
  const r = await fetch(path, Object.assign({}, opts, { headers }));
  const ct = r.headers.get("content-type") || "";
  const body = ct.includes("json") ? await r.json() : await r.text();
  if (r.status === 401 && retry) {
    localStorage.removeItem("token");
    if (await askToken()) return api(path, opts, false);
  }
  if (!r.ok) throw new Error(body.fehler || body || r.statusText);
  return body;
};

let info = null, jobs = [], current = null, cache = {}, view = "laeufe";
let wantObjekt = new URLSearchParams(location.hash.slice(1)).get("objekt");
const form = { quelle: localStorage.getItem("quelle") || "", scope: "whole", tree: [], off: new Set(), open: new Set(), kind: "translate" };

// ---------------------------------------------------------------- Rahmen

function shell() {
  $("#nav-laeufe").textContent = T().nav_runs;
  $("#nav-einstellungen").textContent = T().nav_settings;
  $$("nav button").forEach((b) => b.classList.toggle("on", b.dataset.view === view));
  document.documentElement.lang = lang;
  if (view === "einstellungen") return renderSettings();
  $("#app").innerHTML = `<div class="layout"><aside><section class="card" id="formcard"></section>
    <section class="card"><h2>${T().runs}</h2><ul id="jobs" class="jobs"></ul></section></aside><main id="main"></main></div>`;
  renderForm();
  renderJobs();
  if (current) openJob(current.id, current.tab); else renderWelcome();
}

async function loadInfo() {
  try {
    info = await api("/api/info");
    $("#conn").innerHTML = `<span class="dot ok"></span>${T().connected} · ${esc(info.praefix || "")} · ${esc(info.llm || "LLM " + T().off)}`;
  } catch (e) { $("#conn").innerHTML = `<span class="dot bad"></span>${T().offline}`; }
}

function renderWelcome() {
  $("#main").innerHTML = `<div class="card welcome"><h2>${T().welcome_t}</h2><ol>${T().welcome.map((w) => `<li>${esc(w)}</li>`).join("")}</ol></div>`;
}

// ---------------------------------------------------------------- Formular

let sources = [];
async function loadSources() {
  try { sources = await api("/api/quellen"); } catch (e) { sources = []; }
}

// Datum und Herkunft der gewählten Quelle
function srcInfo() {
  const s = sources.find((x) => x.pfad === form.quelle);
  if (!s) return "";
  const up = s.hochgeladen ? (lang === "de" ? "hochgeladen" : "uploaded") : "";
  return [up, zeit(s.geaendert)].filter(Boolean).join(" · ");
}

function renderForm() {
  const t = T();
  const known = sources.some((s) => s.pfad === form.quelle);
  const k = form.kind;
  $("#formcard").innerHTML = `<h2>${t.new_run}</h2>
    <div class="step"><div class="step-h"><span class="num">1</span>${t.s1}</div>
      <div class="help">${t.s1_help}</div>
      <select id="q-sel">${sources.length ? "" : `<option value="">${t.no_sources}</option>`}
        ${sources.map((s) => `<option value="${esc(s.pfad)}" ${s.pfad === form.quelle ? "selected" : ""}>${esc(s.name)} · ${kb(s.bytes)}</option>`).join("")}
        ${form.quelle && !known ? `<option value="${esc(form.quelle)}" selected>${esc(form.quelle)}</option>` : ""}</select>
      <div class="row" style="justify-content:space-between;margin-top:8px"><button class="btn2" id="up-btn" type="button">${t.upload}</button>
        <span class="help" style="margin:0">${esc(srcInfo())}</span></div>
      <details id="q-other"><summary>${t.other_path}</summary><input id="q-path" type="text" placeholder="${t.path_ph}" value="${known ? "" : esc(form.quelle)}"></details>
      <div class="msg" id="up-msg"></div></div>
    <div class="step"><div class="step-h"><span class="num">2</span>${t.s2}</div>
      <div class="choice"><label><input type="radio" name="scope" value="whole" ${form.scope === "whole" ? "checked" : ""}>${t.whole}</label>
        <label><input type="radio" name="scope" value="some" ${form.scope === "some" ? "checked" : ""}>${t.some}</label></div>
      <div id="tree-box" ${form.scope === "some" ? "" : "hidden"}><div class="help">${t.s2_help}</div>
        <div class="row" style="justify-content:flex-end;gap:12px"><button class="link" id="t-all" type="button">${t.all_on}</button><button class="link" id="t-none" type="button">${t.all_off}</button></div>
        <div class="tree" id="tree">${t.loading}</div></div>
      <details id="adv" ${localStorage.getItem("nur") || localStorage.getItem("ohne") ? "open" : ""}><summary>${t.advanced}</summary>
        <div class="help">${t.adv_help}</div>
        <div class="grid2"><label>${t.only}<textarea id="nur" rows="2">${esc(localStorage.getItem("nur") || "")}</textarea></label>
        <label>${t.without}<textarea id="ohne" rows="2">${esc(localStorage.getItem("ohne") || "")}</textarea></label></div></details></div>
    <div class="step"><div class="step-h"><span class="num">3</span>${t.s3}</div>
      <div class="cards">${["translate", "check", "deploy", "test"].map((x) => `<label><input type="radio" name="kind" value="${x}" ${k === x ? "checked" : ""}>
        <b>${t["k_" + x]}</b><span>${t["k_" + x + "_d"]}</span></label>`).join("")}</div></div>
    <div class="step" id="opts" ${k === "deploy" || k === "test" ? "" : "hidden"}><div class="step-h"><span class="num">4</span>${t.s4}</div>
      <div id="o-deploy" ${k === "deploy" ? "" : "hidden"}>
        <div class="help">${t.what}</div>
        <div class="choice"><label><input type="radio" name="what" value="all" checked>${t.w_all}</label>
          <label><input type="radio" name="what" value="views">${t.w_views}</label><label><input type="radio" name="what" value="procs">${t.w_procs}</label></div>
        <div class="help">${t.what_help}</div>
        <div class="help" style="margin-top:12px">${t.sample}</div>
        <div class="grid2"><label><small>${t.sample_v}</small><input type="number" id="vs" min="1" value="20"></label>
          <label><small>${t.sample_p}</small><input type="number" id="ps" min="1" value="20"></label></div>
        <div class="help">${t.sample_help}</div>
        <label class="check"><input type="checkbox" id="dry"><span>${t.dry}<small>${t.dry_d}</small></span></label>
        <label class="check"><input type="checkbox" id="replace"><span>${t.replace}<small>${t.replace_d}</small></span></label></div>
      <div id="o-test" ${k === "test" ? "" : "hidden"}><div class="help">${t.sample}</div>
        <input type="number" id="ts" min="1" value="30"><div class="help">${t.test_help}</div></div>
      <div class="box-warn" id="full" hidden>${t.full_warn}<label class="check"><input type="checkbox" id="full-ok"><span>${t.full_ok}</span></label></div></div>
    <button class="btn block" id="go" type="button">${t.start}</button>
    <div class="msg" id="form-msg"></div>`;
  wireForm();
  if (form.scope === "some") loadTree();
}

function wireForm() {
  $("#q-sel").onchange = (e) => { setSource(e.target.value); renderForm(); };
  $("#q-path").onchange = (e) => { setSource(e.target.value.trim()); };
  $("#up-btn").onclick = () => $("#upload").click();
  $$("input[name=scope]").forEach((r) => r.onchange = () => { form.scope = r.value; $("#tree-box").hidden = r.value !== "some"; if (r.value === "some") loadTree(); });
  $$("input[name=kind]").forEach((r) => r.onchange = () => { form.kind = r.value; $("#opts").hidden = !(r.value === "deploy" || r.value === "test");
    $("#o-deploy").hidden = r.value !== "deploy"; $("#o-test").hidden = r.value !== "test"; updateFull(); });
  $$("input[name=what], #vs, #ps, #ts, #dry").forEach((x) => { x.oninput = updateFull; x.onchange = updateFull; });
  $("#t-all").onclick = () => { form.off.clear(); drawTree(); };
  $("#t-none").onclick = () => { form.tree.forEach((n) => n.pfad && n.depth === 1 && form.off.add(n.pfad)); drawTree(); };
  $("#go").onclick = submit;
  updateFull();
}

function setSource(p) {
  form.quelle = p;
  localStorage.setItem("quelle", p);
  form.tree = []; form.off.clear();
  if (form.scope === "some") loadTree();
}

$("#upload").onchange = async (e) => {
  const f = e.target.files[0];
  if (!f) return;
  $("#up-msg").textContent = "";
  $("#up-btn").textContent = T().uploading;
  $("#up-btn").disabled = true;
  try {
    const r = await api(`/api/quellen?name=${encodeURIComponent(f.name)}`, { method: "POST", body: f });
    await loadSources();
    form.quelle = r.pfad; localStorage.setItem("quelle", r.pfad); form.tree = []; form.off.clear();
    renderForm();
  } catch (err) {
    $("#up-msg").textContent = err.message;
    $("#up-btn").textContent = T().upload; $("#up-btn").disabled = false;
  }
  e.target.value = "";
};

// Ordnerbaum: abgewählte Ordner werden «Ohne»-Muster
async function loadTree() {
  if (!form.quelle) { $("#tree").textContent = T().need_source; return; }
  if (form.tree.length && form.tree.src === form.quelle) return drawTree();
  $("#tree").textContent = T().loading;
  try {
    const list = await api(`/api/quellen/ordner?quelle=${encodeURIComponent(form.quelle)}`);
    form.tree = list.filter((n) => n.pfad).map((n) => ({ ...n, depth: n.pfad.split("/").length }));
    form.tree.src = form.quelle;
    // Wurzel mit nur einem Ordner aufklappen, sonst erste Ebene
    form.open = new Set(form.tree.filter((n) => n.depth === 1).map((n) => n.pfad));
    const top = form.tree.filter((n) => n.depth === 1);
    if (top.length === 1) form.tree.filter((n) => n.depth === 2).forEach((n) => form.open.add(n.pfad));
    drawTree();
  } catch (e) { $("#tree").textContent = e.message; }
}

const parentOf = (p) => p.split("/").slice(0, -1).join("/");
const isOff = (p) => { for (let q = p; q; q = parentOf(q)) if (form.off.has(q)) return true; return false; };
const visible = (n) => { for (let q = parentOf(n.pfad); q; q = parentOf(q)) if (!form.open.has(q)) return false; return true; };

function drawTree() {
  const el = $("#tree");
  if (!el) return;
  el.innerHTML = form.tree.filter(visible).map((n) => {
    const kids = form.tree.some((c) => parentOf(c.pfad) === n.pfad);
    const name = n.pfad.split("/").pop();
    return `<div class="n ${isOff(n.pfad) ? "off" : ""}" style="padding-left:${(n.depth - 1) * 16}px">
      <button class="tg" data-t="${esc(n.pfad)}" type="button">${kids ? (form.open.has(n.pfad) ? "▾" : "▸") : ""}</button>
      <input type="checkbox" data-c="${esc(n.pfad)}" ${isOff(n.pfad) ? "" : "checked"} ${isOff(parentOf(n.pfad)) ? "disabled" : ""}>
      <span class="nm">${esc(name)}</span><span class="cnt">${n.dateien} ${T().files}</span></div>`;
  }).join("");
  $$("#tree [data-t]").forEach((b) => b.onclick = () => { const p = b.dataset.t; form.open.has(p) ? form.open.delete(p) : form.open.add(p); drawTree(); });
  $$("#tree [data-c]").forEach((c) => c.onchange = () => {
    const p = c.dataset.c;
    if (c.checked) { [...form.off].forEach((o) => (o === p || o.startsWith(p + "/")) && form.off.delete(o)); }
    else { [...form.off].forEach((o) => o.startsWith(p + "/") && form.off.delete(o)); form.off.add(p); }
    drawTree();
  });
}

const val = (id) => { const e = $(id); if (!e) return null; const v = e.value.trim(); return v === "" ? null : Number(v); };
const what = () => ($("input[name=what]:checked") || {}).value || "all";
function isFull() {
  if (form.kind === "deploy") {
    if ($("#dry").checked) return false;
    return (what() !== "procs" && val("#vs") === null) || (what() !== "views" && val("#ps") === null);
  }
  return form.kind === "test" && val("#ts") === null;
}
function updateFull() { const f = $("#full"); if (f) f.hidden = !isFull(); }

async function submit() {
  const t = T();
  $("#form-msg").textContent = "";
  const quelle = ($("#q-path").value.trim() || form.quelle || $("#q-sel").value || "").trim();
  if (!quelle) { $("#form-msg").textContent = t.need_source; return; }
  const lines = (id) => $(id).value.split("\n").map((s) => s.trim()).filter(Boolean);
  const nur = lines("#nur");
  const ohne = lines("#ohne");
  if (form.scope === "some") {
    const top = form.tree.filter((n) => n.depth === 1);
    if (top.length && top.every((n) => isOff(n.pfad))) { $("#form-msg").textContent = t.none_selected; return; }
    form.off.forEach((p) => { if (!isOff(parentOf(p))) ohne.push(p); });
  }
  const req = { kind: form.kind, quelle, nur, ohne };
  if (form.kind === "deploy") {
    const w = what();
    req.deploy = { dry_run: $("#dry").checked, replace: $("#replace").checked, views_only: w === "views", procs_only: w === "procs",
      views_sample: w === "procs" ? null : val("#vs"), procs_sample: w === "views" ? null : val("#ps") };
  }
  if (form.kind === "test") req.sample = val("#ts");
  if (isFull()) {
    if (!$("#full-ok").checked) { $("#form-msg").textContent = t.need_full; return; }
    if (!confirm(t.full_confirm)) return;
    req.voll_bestaetigt = true;
  }
  localStorage.setItem("quelle", quelle);
  localStorage.setItem("nur", $("#nur").value);
  localStorage.setItem("ohne", $("#ohne").value);
  try {
    const r = await api("/api/jobs", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(req) });
    await loadJobs();
    openJob(r.id);
  } catch (e) { $("#form-msg").textContent = e.message; }
}

// ---------------------------------------------------------------- Liste der Läufe

async function loadJobs() {
  try { jobs = await api("/api/jobs"); } catch (e) { return; }
  renderJobs();
}

function renderJobs() {
  const el = $("#jobs");
  if (!el) return;
  const t = T();
  el.innerHTML = jobs.map((j) => {
    const q = j.request.quelle.split("/").filter(Boolean).pop();
    const scope = j.request.nur.length || j.request.ohne.length ? " · " + (lang === "de" ? "Teil" : "part") : "";
    return `<li data-id="${j.id}" class="${current && current.id === j.id ? "sel" : ""}">
      <div class="t"><b>#${j.id} ${t["k_" + j.request.kind] || esc(j.request.kind)}</b>
      <span class="badge s-${esc(j.status)}">${esc(t.status[j.status] || j.status)}${j.position != null ? " (" + (j.position + 1) + ")" : ""}</span></div>
      <div class="q" title="${esc(j.request.quelle)}">${esc(q)}${scope} · ${esc(dauer(j.gestartet, j.beendet))}</div></li>`;
  }).join("") || `<li class="muted">${t.no_runs}</li>`;
  $$("#jobs li[data-id]").forEach((li) => li.onclick = () => openJob(Number(li.dataset.id)));
}

// ---------------------------------------------------------------- Ein Lauf

const TABS = ["fortschritt", "uebersicht", "objekte", "lauf", "objekttest", "dateien"];

async function openJob(id, tab) {
  if (current && current.timer) clearTimeout(current.timer);
  current = { id, events: [], tab: tab || "fortschritt", job: null };
  cache = {};
  $$("#jobs li").forEach((li) => li.classList.toggle("sel", Number(li.dataset.id) === id));
  $("#main").innerHTML = `<div class="card"><div id="jobhead"></div>
    <div class="tabs">${TABS.map((k) => `<button data-tab="${k}">${T().tabs[k]}</button>`).join("")}</div>
    <div id="tab"></div></div>`;
  $$(".tabs button").forEach((b) => b.onclick = () => showTab(b.dataset.tab));
  await poll();
  showTab(current.tab);
}

async function poll() {
  if (!current) return;
  const id = current.id;
  let j;
  try { j = await api(`/api/jobs/${id}?from=${current.events.length}`); } catch (e) { return; }
  if (!current || current.id !== id) return;
  current.events.push(...j.events);
  const was = current.job && (current.job.status === "läuft" || current.job.status === "wartet");
  current.job = j;
  renderHead();
  if (current.tab === "fortschritt") renderProgress();
  const running = j.status === "läuft" || j.status === "wartet";
  if (was && !running) { cache = {}; loadJobs(); if (current.tab !== "fortschritt") showTab(current.tab); }
  if (running) current.timer = setTimeout(poll, 1000);
}

function renderHead() {
  const t = T(), j = current.job, r = j.request;
  const opts = [];
  if (r.nur.length) opts.push(t.only + " " + r.nur.join(", "));
  if (r.ohne.length) opts.push(t.without + " " + r.ohne.join(", "));
  if (r.kind === "deploy") {
    const d = r.deploy;
    if (d.dry_run) opts.push(t.dry);
    if (d.replace) opts.push(t.replace);
    if (d.views_only) opts.push(t.w_views);
    if (d.procs_only) opts.push(t.w_procs);
    if (d.views_sample) opts.push(`${t.sample_v} ${d.views_sample}`);
    if (d.procs_sample) opts.push(`${t.sample_p} ${d.procs_sample}`);
  }
  if (r.kind === "test" && r.sample) opts.push(`${t.sample} ${r.sample}`);
  $("#jobhead").innerHTML = `<h2 style="margin-bottom:4px">#${j.id} ${t["k_" + r.kind]} <span class="badge s-${esc(j.status)}">${esc(t.status[j.status] || j.status)}</span></h2>
    <div class="muted">${esc(r.quelle)}${opts.length ? " · " + esc(opts.join(" · ")) : ""}</div>
    <div class="muted">${t.created} ${zeit(j.erstellt)}${j.gestartet ? ` · ${t.duration} ${dauer(j.gestartet, j.beendet)}` : ""}
    ${j.status === "wartet" ? ` <button class="link" id="cancel">${t.cancel}</button>` : ""}</div>
    ${j.fehler ? `<p class="bad">${esc(j.fehler)}</p>` : ""}`;
  const c = $("#cancel");
  if (c) c.onclick = async () => { await api(`/api/jobs/${j.id}`, { method: "DELETE" }); loadJobs(); poll(); };
}

function showTab(k) {
  current.tab = k;
  history.replaceState(null, "", `#lauf=${current.id}&tab=${k}`);
  $$(".tabs button").forEach((b) => b.classList.toggle("on", b.dataset.tab === k));
  ({ fortschritt: renderProgress, uebersicht: renderSummary, objekte: renderObjects, lauf: renderRun,
     objekttest: renderTest, dateien: renderFiles })[k]();
}

function renderProgress() {
  const t = T();
  const phases = [], log = [];
  for (const e of current.events) {
    if (e.event === "phase") { phases.push({ name: e.name, total: e.total, done: 0, bad: 0 }); if (e.total) log.push(`${e.name}: ${e.total}`); }
    else if (e.event === "done") {
      const p = phases[phases.length - 1];
      if (p) { p.done = e.index; if (!e.ok) p.bad++; }
      if (!e.ok || (p && p.total <= 50)) {
        const st = e.ok ? "ok" : e.skipped ? t.kp.skipped : "FEHLER";
        log.push(`  [${e.index}/${e.total}] ${e.object} ${st}${e.detail ? ": " + e.detail : ""}`);
      }
    } else if (e.event === "working") log.push(`  … ${e.object}: ${e.what}`);
    else if (e.event === "info") log.push(e.text);
  }
  const el = $("#tab");
  if (!el) return;
  el.innerHTML = (phases.filter((p) => p.total).map((p) => `<div class="phase"><div class="t">${esc(p.name)}
      <span class="muted">${p.done}/${p.total}${p.bad ? ` · <span class="bad">${p.bad} ${t.kp.notok}</span>` : ""}</span></div>
      <div class="bar"><div style="width:${p.total ? (100 * p.done / p.total) : 0}%"></div></div></div>`).join("")
    || `<p class="muted">${current.job.status === "wartet" ? t.waiting : t.no_phases}</p>`)
    + `<h3>${t.messages}</h3><div class="log">${esc(log.slice(-400).join("\n")) || "–"}</div>`;
  const l = $(".log"); if (l) l.scrollTop = l.scrollHeight;
}

async function file(path) {
  const key = current.id + ":" + path;
  if (!(key in cache)) {
    try { cache[key] = await api(`/api/jobs/${current.id}/datei?pfad=${encodeURIComponent(path)}`); } catch (e) { cache[key] = null; }
  }
  return cache[key];
}
const kpi = (n, l, cls = "") => `<div class="kpi"><div class="n ${cls}">${n ?? "–"}</div><div class="l">${l}</div></div>`;

async function renderSummary() {
  const t = T(), k = t.kp, el = $("#tab");
  const z = current.job.zusammenfassung || {};
  const u = z["übersetzung"];
  let h = "";
  if (u) h += `<h3>${t.translation}</h3><div class="kpis">${kpi(u.dateien, k.files)}${kpi(u.datenbanken, k.dbs)}${kpi(u.tabellen, k.tables)}
    ${kpi(u.views.gesamt, k.views)}${kpi(u.views.regel, k.v_rule, "st-Ok")}${kpi(u.views.llm, k.v_llm, "st-Warnung")}${kpi(u.views.fehlt, k.v_miss, "st-Manuell")}
    ${kpi(u.procedures.gesamt, k.procs)}${kpi(u.procedures.regel, k.p_rule, "st-Ok")}${kpi(u.procedures.llm, k.p_llm, "st-Warnung")}${kpi(u.procedures.fehlt, k.p_miss, "st-Manuell")}
    ${kpi(u.objekte, k.objs)}${kpi(u.skripte.gesamt, k.scripts)}${kpi(u.skripte.regel + " / " + u.skripte.batches, k.batches)}</div>`;
  if (z.lauf) {
    const l = z.lauf;
    h += `<h3>${current.job.request.kind === "check" ? t.check_t : t.deploy_t}</h3><div class="kpis">${kpi(l.ok, k.st_ok, "st-Ok")}${kpi(l.fehler, k.st_bad, l.fehler ? "bad" : "")}
      ${l.views != null ? kpi(l.views_ok + " / " + l.views, k.v_dep) : ""}${l.procs != null ? kpi(l.procs_ok + " / " + l.procs, k.p_dep) : ""}
      ${l.llm_aufrufe != null ? kpi(l.llm_aufrufe, k.llm) : ""}</div>${l.abgebrochen ? `<p class="bad">${t.aborted}: ${esc(l.abgebrochen)}</p>` : ""}`;
  }
  if (z.test) h += `<h3>${t.test_t}</h3><div class="kpis">${kpi(z.test.views, k.t_views)}${kpi(z.test.vorhanden, k.t_there)}${kpi(z.test.gelesen, k.t_read)}${kpi(z.test.fehler, k.t_err, z.test.fehler ? "bad" : "st-Ok")}</div>`;
  const md = await file("bericht.md");
  if (md) h += `<h3>${t.report}</h3><pre class="code">${esc(md)}</pre>`;
  el.innerHTML = h || `<p class="muted">${t.nothing}</p>`;
}

const stand = (art, s) => {
  const t = T();
  if (art === "View" || art === "Procedure") return t.st[s] || s;
  if (art === "Tabelle") return t.st_table[s] || s;
  if (art === "Skript") return { Ok: t.st.Ok, Warnung: t.st_other.Warnung, Manuell: t.st.Manuell }[s] || s;
  return t.st_other[s] || s;
};

function rowsFromReport(b, run) {
  const rows = [], deployed = {};
  if (run) for (const o of [...(run.views || []), ...(run.procs || [])]) deployed[o.database + "." + o.name] = o;
  for (const t of b.tables || []) rows.push({ art: "Tabelle", db: t.database, name: t.name, status: t.status,
    gruende: (t.messages || []).map((m) => m.text).concat(t.deferred || []), ziel: t.ddl, quelle: null, loc: t.loc });
  for (const v of b.views || []) rows.push({ art: "View", db: v.database, name: v.name, status: v.status,
    gruende: [...v.llm_reasons.map((r) => "LLM: " + r), ...v.missing.map((m) => "fehlt: " + m)], ziel: v.sql, quelle: v.source_sql, loc: v.loc });
  for (const p of b.procs || []) rows.push({ art: "Procedure", db: p.database, name: p.name, status: p.status,
    gruende: [...p.llm_reasons.map((r) => "LLM: " + r), ...p.missing.map((m) => "fehlt: " + m), ...p.notes.map((n) => "Hinweis: " + n)], ziel: p.sql, quelle: p.source_sql, loc: p.loc });
  for (const o of b.objects || []) rows.push({ art: o.kind, db: o.database, name: o.name, status: o.status,
    gruende: [...o.manual, ...o.missing.map((m) => "fehlt: " + m), ...o.llm_reasons.map((r) => "offen: " + r), ...o.notes.map((n) => "Hinweis: " + n)],
    ziel: o.sql.join(";\n\n"), quelle: o.source_sql, loc: o.loc });
  for (const s of b.scripts || []) {
    const g = [];
    s.batches.forEach((x) => { x.missing.forEach((m) => g.push(`Zeile ${x.loc.line} fehlt: ${m}`)); x.llm_reasons.forEach((r) => g.push(`Zeile ${x.loc.line} offen: ${r}`)); });
    rows.push({ art: "Skript", db: s.database, name: s.file.split("/").pop(), status: s.status, gruende: g,
      ziel: s.batches.map((x) => `-- Batch ab Zeile ${x.loc.line}${x.mode === "procedure" ? " (temporäre Procedure)" : ""}\n` + x.sql.join("\n")).join("\n\n"),
      quelle: null, loc: { file: s.file, line: 1 } });
  }
  for (const r of rows) {
    const d = deployed[r.db + "." + r.name];
    if (d) {
      r.eingespielt = d.ok ? (d.origin === "llm" ? "ok (LLM)" : "ok") : (d.note ? T().kp.skipped : T().col.error);
      r.dep_ok = d.ok; r.ziel = d.sql || r.ziel;
      if (d.error) r.gruende.unshift("Teradata: " + (d.error.code ? `[${d.error.code}] ` : "") + d.error.message);
      if (d.note) r.gruende.unshift(d.note);
    }
  }
  return rows;
}

async function renderObjects() {
  const t = T(), c = t.col, el = $("#tab");
  el.innerHTML = `<p class="muted">${t.loading}</p>`;
  const b = await file("bericht.json");
  if (!b) { el.innerHTML = `<p class="muted">${t.no_report}</p>`; return; }
  const run = await file("einspielen.json");
  const rows = rowsFromReport(b, run);
  const arten = [...new Set(rows.map((r) => r.art))];
  el.innerHTML = `<div class="filters">
      <select id="f-art"><option value="">${t.all_kinds}</option>${arten.map((a) => `<option value="${esc(a)}">${esc(t.art[a] || a)}</option>`).join("")}</select>
      <select id="f-st"><option value="">${t.any_state}</option><option value="Ok">${t.st_ok}</option><option value="Warnung">${t.st_warn}</option><option value="Manuell">${t.st_man}</option>
        ${run ? `<option value="E-ok">${t.deployed}</option><option value="E-bad">${t.dep_bad}</option>` : ""}</select>
      <input id="f-q" type="text" placeholder="${t.search}"><span class="muted" id="f-n"></span></div>
    <div class="scroll"><table><thead><tr><th>${c.kind}</th><th>${c.db}</th><th>${c.name}</th><th>${c.state}</th>${run ? `<th>${c.deploy}</th>` : ""}<th>${c.reason}</th></tr></thead><tbody id="obj"></tbody></table></div>
    <div id="detail"></div>`;
  const draw = () => {
    const a = $("#f-art").value, st = $("#f-st").value, q = $("#f-q").value.toLowerCase();
    const shown = rows.filter((r) => (!a || r.art === a)
      && (!st || (st === "E-ok" ? r.dep_ok === true : st === "E-bad" ? r.dep_ok === false : r.status === st))
      && (!q || (r.db + "." + r.name + " " + r.gruende.join(" ")).toLowerCase().includes(q)));
    $("#f-n").textContent = `${shown.length} ${t.of} ${rows.length}`;
    $("#obj").innerHTML = shown.slice(0, 1500).map((r) => `<tr class="click" data-i="${rows.indexOf(r)}"><td>${esc(t.art[r.art] || r.art)}</td><td>${esc(r.db)}</td><td>${esc(r.name)}</td>
      <td class="st-${esc(r.status)}">${esc(stand(r.art, r.status))}</td>${run ? `<td class="${r.dep_ok === false ? "bad" : ""}">${esc(r.eingespielt || "")}</td>` : ""}
      <td class="muted">${esc((r.gruende[0] || "") + (r.gruende.length > 1 ? ` (+${r.gruende.length - 1})` : ""))}</td></tr>`).join("");
    $$("#obj tr").forEach((tr) => tr.onclick = () => { $$("#obj tr").forEach((x) => x.classList.remove("sel")); tr.classList.add("sel"); detail(rows[Number(tr.dataset.i)]); });
  };
  $("#f-art").onchange = draw; $("#f-st").onchange = draw; $("#f-q").oninput = draw;
  draw();
  const hit = wantObjekt && rows.find((r) => r.db + "." + r.name === wantObjekt);
  wantObjekt = null;
  if (hit) detail(hit);
}

function detail(r) {
  const t = T();
  history.replaceState(null, "", `#lauf=${current.id}&tab=objekte&objekt=${encodeURIComponent(r.db + "." + r.name)}`);
  $("#detail").innerHTML = `<h3>${esc(t.art[r.art] || r.art)} ${esc(r.db)}.${esc(r.name)} <span class="st-${esc(r.status)}">${esc(stand(r.art, r.status))}</span></h3>
    <div class="muted">${esc(r.loc ? r.loc.file + ":" + r.loc.line : "")}</div>
    ${r.gruende.length ? `<ul class="reasons">${r.gruende.map((g) => `<li>${esc(g)}</li>`).join("")}</ul>` : ""}
    <div class="${r.quelle ? "split" : ""}">${r.quelle ? `<div><b>MS SQL</b><pre class="code">${esc(r.quelle)}</pre></div>` : ""}
      <div><b>Teradata</b><pre class="code">${esc(r.ziel || t.no_sql)}</pre></div></div>`;
  $("#detail").scrollIntoView({ behavior: "smooth", block: "start" });
}

const errText = (e) => (e ? (e.code ? `[${e.code}] ` : "") + e.message : "");

async function renderRun() {
  const t = T(), k = t.kp, c = t.col, el = $("#tab");
  const r = (await file("einspielen.json")) || (await file("pruefung.json"));
  if (!r) { el.innerHTML = `<p class="muted">${t.no_run}</p>`; return; }
  const bad = r.steps.filter((s) => !s.ok);
  const vbad = [...(r.views || []), ...(r.procs || [])].filter((v) => !v.ok);
  let h = `<div class="kpis">${kpi(r.steps.length, k.stmts)}${kpi(r.steps.length - bad.length, k.ok, "st-Ok")}${kpi(bad.length, k.notok, bad.length ? "bad" : "")}${kpi((r.skipped || []).length, k.skipped)}</div>`;
  if (r.aborted) h += `<p class="bad">${t.aborted}: ${esc(r.aborted)}</p>`;
  if (bad.length) h += `<h3>${t.bad_stmts}</h3><div class="scroll"><table><thead><tr><th>${c.object}</th><th>${c.action}</th><th>${c.error}</th></tr></thead><tbody>
    ${bad.map((s) => `<tr><td>${esc(s.object)}</td><td>${esc(s.action)}</td><td class="bad">${esc(s.error ? errText(s.error) : s.lint.join("; "))}</td></tr>`).join("")}</tbody></table></div>`;
  if (vbad.length) h += `<h3>${t.bad_objs}</h3><div class="scroll"><table><thead><tr><th>${c.object}</th><th>${c.origin}</th><th>${c.tries}</th><th>${c.reason}</th></tr></thead><tbody>
    ${vbad.map((v) => `<tr><td>${esc(v.object)}</td><td>${esc(v.origin)}</td><td class="num">${v.attempts}</td><td>${esc(v.note || errText(v.error))}</td></tr>`).join("")}</tbody></table></div>`;
  if ((r.skipped || []).length) h += `<h3>${t.not_sent}</h3><div class="log">${esc(r.skipped.join("\n"))}</div>`;
  el.innerHTML = h;
}

async function renderTest() {
  const t = T(), k = t.kp, c = t.col, el = $("#tab");
  const r = await file("objekttest.json");
  if (!r) { el.innerHTML = `<p class="muted">${t.no_test}</p>`; return; }
  const bad = r.tested.filter((x) => !x.ok);
  el.innerHTML = `<div class="kpis">${kpi(r.views_total, k.t_views)}${kpi(r.views_deployed, k.t_there)}${kpi(r.tested.length, k.t_read)}${kpi(bad.length, k.t_err, bad.length ? "bad" : "st-Ok")}</div>
    ${bad.length ? `<h3>${k.t_err}</h3><table><thead><tr><th>${c.view}</th><th>${c.origin}</th><th>${c.error}</th></tr></thead><tbody>
    ${bad.map((x) => `<tr><td>${esc(x.database)}.${esc(x.name)}</td><td>${esc(x.origin)}</td><td class="bad">${esc(errText(x.error))}</td></tr>`).join("")}</tbody></table>`
    : `<p class="st-Ok">${t.all_views_ok}</p>`}`;
}

async function renderFiles() {
  const t = T(), el = $("#tab");
  let list = [];
  try { list = await api(`/api/jobs/${current.id}/dateien`); } catch (e) { /* leer */ }
  if (!list.length) { el.innerHTML = `<p class="muted">${t.no_files}</p>`; return; }
  el.innerHTML = `<div class="filters"><input id="f-file" type="text" placeholder="${t.file_search}"><span class="muted">${list.length} ${t.files}</span></div>
    <div class="split"><div class="scroll"><table><tbody id="files"></tbody></table></div><div><pre class="code" id="fileview">${t.pick_file}</pre></div></div>`;
  const draw = () => {
    const q = $("#f-file").value.toLowerCase();
    $("#files").innerHTML = list.filter((f) => !q || f.pfad.toLowerCase().includes(q)).slice(0, 2000)
      .map((f) => `<tr class="click" data-p="${esc(f.pfad)}"><td>${esc(f.pfad)}</td><td class="num muted">${kb(f.bytes)}</td></tr>`).join("");
    $$("#files tr").forEach((tr) => tr.onclick = async () => {
      $$("#files tr").forEach((x) => x.classList.remove("sel"));
      tr.classList.add("sel");
      const p = tr.dataset.p;
      if (p.endsWith(".json") && list.find((f) => f.pfad === p).bytes > 2e6) { $("#fileview").textContent = t.big_file; return; }
      const c = await file(p);
      $("#fileview").textContent = typeof c === "string" ? c : JSON.stringify(c, null, 2);
    });
  };
  $("#f-file").oninput = draw;
  draw();
}

// ---------------------------------------------------------------- Einstellungen

function renderSettings() {
  const t = T(), i = info || {};
  $("#app").innerHTML = `<div class="settings"><div class="card"><h2>${t.set_t}</h2>
    <h3>${t.lang}</h3><div class="choice" style="max-width:360px">
      <label><input type="radio" name="lang" value="de" ${lang === "de" ? "checked" : ""}>Deutsch</label>
      <label><input type="radio" name="lang" value="en" ${lang === "en" ? "checked" : ""}>English</label></div>
    <div class="help">${t.lang_help}</div>
    <h3>${t.conn_t}</h3><table>
      <tr><td>${t.c_mcp}</td><td>${esc(i.mcp || "–")}</td></tr>
      <tr><td>${t.c_llm}</td><td>${esc(i.llm || t.off)}</td></tr>
      <tr><td>${t.c_data}</td><td>${i.llm_daten ? t.yes : t.no}</td></tr>
      <tr><td>${t.c_prefix}</td><td>${esc(i.praefix || "–")}</td></tr>
      <tr><td>${t.c_parent}</td><td>${esc(i.eltern || "–")}</td></tr>
      <tr><td>${t.c_par}</td><td>${esc(i.parallel ?? "–")}</td></tr>
      <tr><td>${t.c_dir}</td><td>${esc(i.laeufe || "–")}</td></tr></table>
    <div class="help">${t.cfg_help}</div>
    <h3>${t.pw_t}</h3>
    <div class="muted">${t.signed_in} <b>${esc(me || "–")}</b></div>
    <form id="pw-form" style="max-width:360px">
      <label>${t.pw_old}<input id="pw-old" type="password" autocomplete="current-password"></label>
      <label>${t.pw_new}<input id="pw-new" type="password" autocomplete="new-password"></label>
      <label>${t.pw_new2}<input id="pw-new2" type="password" autocomplete="new-password"></label>
      <div class="help">${t.pw_help}</div>
      <div class="row" style="gap:8px"><button class="btn" type="submit">${t.pw_save}</button>
        <button class="btn2" id="logout" type="button">${t.logout2}</button></div>
      <div class="note" id="pw-msg"></div></form>
  </div></div>`;
  $("#pw-form").onsubmit = async (e) => {
    e.preventDefault();
    const n1 = $("#pw-new").value, n2 = $("#pw-new2").value;
    if (n1 !== n2) { $("#pw-msg").textContent = t.pw_diff; return; }
    try {
      await api("/api/passwort", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ alt: $("#pw-old").value, neu: n1 }) });
      $("#pw-msg").textContent = t.pw_ok; $("#pw-form").reset();
    } catch (err) { $("#pw-msg").textContent = err.message; }
  };
  $$("input[name=lang]").forEach((r) => r.onchange = () => { lang = r.value; localStorage.setItem("lang", lang); shell(); loadInfo(); });
  $("#logout").onclick = async () => {
    try { await api("/api/logout", { method: "POST" }, false); } catch (e) { /* schon abgemeldet */ }
    localStorage.removeItem("token"); me = null; view = "laeufe";
    await askToken(); await loadInfo(); await loadSources(); await loadJobs(); shell();
  };
}

// ---------------------------------------------------------------- Start

$$("nav button").forEach((b) => b.onclick = () => { view = b.dataset.view; shell(); });
(async () => {
  try {
    const tok = localStorage.getItem("token");
    const r = await fetch("/api/ich", { headers: tok ? { Authorization: "Bearer " + tok } : {} });
    const ich = await r.json();
    me = ich.name;
    if (ich.anmeldung_noetig) await askToken();
  } catch (e) { /* Dienst nicht erreichbar: loadInfo meldet es */ }
  await loadInfo();
  await loadSources();
  if (!form.quelle && sources.length) form.quelle = sources[0].pfad;
  await loadJobs();
  shell();
  const h = new URLSearchParams(location.hash.slice(1));
  if (h.get("lauf")) openJob(Number(h.get("lauf")), h.get("tab") || "fortschritt");
  setInterval(loadJobs, 3000);
})();
