// mAIgrate – Web-Oberfläche. Ohne Bibliotheken; spricht die JSON-API des Dienstes.
"use strict";

const $ = (s, el = document) => el.querySelector(s);
const esc = (s) => String(s ?? "").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
// Token für die API: im Browser gespeichert, bei 401 neu abgefragt
let asking = null;
const askToken = () => asking || (asking = new Promise((res) => {
  const t = prompt("Zugangs-Token für mAIgrate:");
  if (t) localStorage.setItem("token", t.trim());
  asking = null;
  res(!!t);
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
const KIND = { translate: "Übersetzen", check: "Prüfen", deploy: "Einspielen", test: "Objekttest" };
const STATUS = { Ok: "über Regeln", Warnung: "LLM nötig", Manuell: "Objekt fehlt" };
// Stand je Art: Views und Procedures gehen bei Warnung ans LLM, Tabellen haben nur Warnungen
const stand = (art, s) => {
  if (art === "View" || art === "Procedure") return STATUS[s] || s;
  if (art === "Tabelle") return { Ok: "ok", Warnung: "Warnung", Manuell: "manuell" }[s] || s;
  if (art === "Skript") return { Ok: "über Regeln", Warnung: "offen", Manuell: "Objekt fehlt" }[s] || s;
  return { Ok: "über Regeln", Warnung: "offen", Manuell: "manuell" }[s] || s;
};
const dauer = (a, b) => {
  if (!a) return "";
  const s = Math.max(0, (b || Date.now() / 1000) - a);
  return s >= 60 ? `${Math.floor(s / 60)} min ${String(Math.round(s % 60)).padStart(2, "0")} s` : `${Math.round(s)} s`;
};
const zeit = (t) => (t ? new Date(t * 1000).toLocaleString("de-CH") : "");

let current = null; // {id, events:[], timer}
// Objekt aus dem Link (#…&objekt=db.name), einmal beim Start
let wantObjekt = new URLSearchParams(location.hash.slice(1)).get("objekt");
let cache = {}; // Dateien je Lauf

// ---------------------------------------------------------------- Kopf und Formular

async function loadInfo() {
  try {
    const i = await api("/api/info");
    $("#info").innerHTML = [
      `MCP ${esc(i.mcp || "–")}`,
      `LLM ${esc(i.llm || "aus")}`,
      `Daten ans LLM: ${i.llm_daten ? "ja" : "nein"}`,
      `Präfix ${esc(i.praefix || "–")}`,
      `${i.parallel} Verbindungen`,
    ].map((t) => `<span>${t}</span>`).join("");
  } catch (e) { $("#info").textContent = "Dienst nicht erreichbar"; }
}

function kind() { return document.querySelector("input[name=kind]:checked").value; }
const num = (id) => { const v = $(id).value.trim(); return v === "" ? null : Number(v); };
const lines = (id) => $(id).value.split("\n").map((s) => s.trim()).filter(Boolean);

function isFull() {
  const k = kind();
  if (k === "deploy") {
    if ($("#dry_run").checked) return false;
    const v = !$("#procs_only").checked && num("#views_sample") === null;
    const p = !$("#views_only").checked && num("#procs_sample") === null;
    return v || p;
  }
  return k === "test" && num("#sample") === null;
}

function updateForm() {
  const k = kind();
  $("#opt-deploy").hidden = k !== "deploy";
  $("#opt-test").hidden = k !== "test";
  $("#opt-full").hidden = !isFull();
}

async function submit(ev) {
  ev.preventDefault();
  $("#form-msg").textContent = "";
  const k = kind();
  const req = { kind: k, quelle: $("#quelle").value.trim(), nur: lines("#nur"), ohne: lines("#ohne") };
  if (k === "deploy") {
    req.deploy = {
      dry_run: $("#dry_run").checked, replace: $("#replace").checked,
      views_only: $("#views_only").checked, procs_only: $("#procs_only").checked,
      views_sample: num("#views_sample"), procs_sample: num("#procs_sample"),
    };
  }
  if (k === "test") req.sample = num("#sample");
  if (isFull()) {
    if (!$("#voll").checked) { $("#form-msg").textContent = "Voller Lauf: Stichprobe angeben oder bestätigen."; return; }
    if (!confirm("Voller Lauf über alle Views bzw. Procedures starten?")) return;
    req.voll_bestaetigt = true;
  }
  localStorage.setItem("quelle", req.quelle);
  localStorage.setItem("nur", $("#nur").value);
  localStorage.setItem("ohne", $("#ohne").value);
  try {
    const r = await api("/api/jobs", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(req) });
    await loadJobs();
    openJob(r.id);
  } catch (e) { $("#form-msg").textContent = e.message; }
}

// ---------------------------------------------------------------- Liste der Läufe

let jobs = [];
async function loadJobs() {
  try { jobs = await api("/api/jobs"); } catch (e) { return; }
  $("#jobs").innerHTML = jobs.map((j) => {
    const q = j.request.quelle.split("/").filter(Boolean).slice(-2).join("/");
    const extra = [j.request.nur.length ? "nur …" : "", j.request.ohne.length ? "ohne …" : ""].filter(Boolean).join(" ");
    return `<li data-id="${j.id}" class="${current && current.id === j.id ? "sel" : ""}">
      <div class="t"><b>#${j.id} ${KIND[j.request.kind] || esc(j.request.kind)}</b>
      <span class="badge s-${esc(j.status)}">${esc(j.status)}${j.position != null ? " (" + (j.position + 1) + ")" : ""}</span></div>
      <div class="q" title="${esc(j.request.quelle)}">${esc(q)} ${esc(extra)} · ${esc(dauer(j.gestartet, j.beendet))}</div></li>`;
  }).join("") || `<li class="muted">noch keine</li>`;
  document.querySelectorAll("#jobs li[data-id]").forEach((li) => li.onclick = () => openJob(Number(li.dataset.id)));
}

// ---------------------------------------------------------------- Ein Lauf

const TABS = [
  ["fortschritt", "Fortschritt"], ["uebersicht", "Übersicht"], ["objekte", "Objekte"],
  ["lauf", "Einspielen / Prüfung"], ["objekttest", "Objekttest"], ["dateien", "Dateien"],
];

async function openJob(id) {
  if (current && current.timer) clearTimeout(current.timer);
  current = { id, events: [], tab: "fortschritt", job: null };
  cache = {};
  document.querySelectorAll("#jobs li").forEach((li) => li.classList.toggle("sel", Number(li.dataset.id) === id));
  $("#main").innerHTML = `<div class="card"><div id="jobhead"></div>
    <div class="tabs">${TABS.map(([k, l]) => `<button data-tab="${k}">${l}</button>`).join("")}</div>
    <div id="tab"></div></div>`;
  document.querySelectorAll(".tabs button").forEach((b) => b.onclick = () => showTab(b.dataset.tab));
  await poll();
  showTab("fortschritt");
}

async function poll() {
  if (!current) return;
  const id = current.id;
  let j;
  try { j = await api(`/api/jobs/${id}?from=${current.events.length}`); } catch (e) { return; }
  if (!current || current.id !== id) return;
  current.events.push(...j.events);
  const wasRunning = current.job && (current.job.status === "läuft" || current.job.status === "wartet");
  current.job = j;
  renderHead();
  if (current.tab === "fortschritt") renderProgress();
  const running = j.status === "läuft" || j.status === "wartet";
  if (wasRunning && !running) { cache = {}; loadJobs(); if (current.tab !== "fortschritt") showTab(current.tab); }
  if (running) current.timer = setTimeout(poll, 1000);
}

function renderHead() {
  const j = current.job, r = j.request;
  const opts = [];
  if (r.nur.length) opts.push("nur " + r.nur.join(", "));
  if (r.ohne.length) opts.push("ohne " + r.ohne.join(", "));
  if (r.kind === "deploy") {
    const d = r.deploy;
    ["dry_run", "replace", "views_only", "procs_only"].forEach((k) => d[k] && opts.push(k));
    if (d.views_sample) opts.push(`Views ${d.views_sample}`);
    if (d.procs_sample) opts.push(`Procedures ${d.procs_sample}`);
  }
  if (r.kind === "test" && r.sample) opts.push(`Stichprobe ${r.sample}`);
  if (r.voll_bestaetigt) opts.push("voller Lauf bestätigt");
  $("#jobhead").innerHTML = `<h2>#${j.id} ${KIND[r.kind]} <span class="badge s-${esc(j.status)}">${esc(j.status)}</span></h2>
    <div class="muted">${esc(r.quelle)}${opts.length ? " · " + esc(opts.join(" · ")) : ""}</div>
    <div class="muted">erstellt ${zeit(j.erstellt)}${j.gestartet ? " · Dauer " + dauer(j.gestartet, j.beendet) : ""}
    ${j.status === "wartet" ? ` <button class="small ghost" id="cancel">abbrechen</button>` : ""}</div>
    ${j.fehler ? `<p class="bad">${esc(j.fehler)}</p>` : ""}`;
  const c = $("#cancel");
  if (c) c.onclick = async () => { await api(`/api/jobs/${j.id}`, { method: "DELETE" }); loadJobs(); poll(); };
}

function showTab(k) {
  current.tab = k;
  history.replaceState(null, "", `#lauf=${current.id}&tab=${k}`);
  document.querySelectorAll(".tabs button").forEach((b) => b.classList.toggle("on", b.dataset.tab === k));
  ({ fortschritt: renderProgress, uebersicht: renderSummary, objekte: renderObjects, lauf: renderRun,
     objekttest: renderTest, dateien: renderFiles })[k]();
}

// ---------------------------------------------------------------- Fortschritt

function renderProgress() {
  const phases = [];
  const log = [];
  for (const e of current.events) {
    if (e.event === "phase") { phases.push({ name: e.name, total: e.total, done: 0, bad: 0 }); if (e.total) log.push(`${e.name}: ${e.total}`); }
    else if (e.event === "done") {
      const p = phases[phases.length - 1];
      if (p) { p.done = e.index; if (!e.ok) p.bad++; }
      if (!e.ok || (p && p.total <= 50)) {
        const st = e.ok ? "ok" : e.skipped ? "nicht gesendet" : "FEHLER";
        log.push(`  [${e.index}/${e.total}] ${e.object} ${st}${e.detail ? ": " + e.detail : ""}`);
      }
    } else if (e.event === "working") log.push(`  … ${e.object}: ${e.what}`);
    else if (e.event === "info") log.push(e.text);
  }
  const t = $("#tab");
  if (!t) return;
  t.innerHTML = (phases.filter((p) => p.total).map((p) => `<div class="phase"><div class="t">${esc(p.name)}
      <span class="muted">${p.done}/${p.total}${p.bad ? ` · <span class="bad">${p.bad} nicht ok</span>` : ""}</span></div>
      <div class="bar"><div style="width:${p.total ? (100 * p.done / p.total) : 0}%"></div></div></div>`).join("")
    || `<p class="muted">${current.job.status === "wartet" ? "wartet auf frühere Läufe" : "keine Abschnitte (Übersetzen meldet nur das Ende)"}</p>`)
    + `<h3>Meldungen</h3><div class="log">${esc(log.slice(-400).join("\n")) || "–"}</div>`;
  const l = $(".log"); if (l) l.scrollTop = l.scrollHeight;
}

// ---------------------------------------------------------------- Dateien des Laufs

async function file(path) {
  const key = current.id + ":" + path;
  if (!(key in cache)) {
    try { cache[key] = await api(`/api/jobs/${current.id}/datei?pfad=${encodeURIComponent(path)}`); }
    catch (e) { cache[key] = null; }
  }
  return cache[key];
}

function kpi(n, l, cls = "") { return `<div class="kpi"><div class="n ${cls}">${n ?? "–"}</div><div class="l">${l}</div></div>`; }

async function renderSummary() {
  const t = $("#tab");
  const z = current.job.zusammenfassung || {};
  const u = z["übersetzung"];
  let h = "";
  if (u) {
    h += `<h3>Übersetzung</h3><div class="kpis">${kpi(u.dateien, "Dateien")}${kpi(u.datenbanken, "Datenbanken")}${kpi(u.tabellen, "Tabellen")}
      ${kpi(u.views.gesamt, "Views")}${kpi(u.views.regel, "Views über Regeln", "st-Ok")}${kpi(u.views.llm, "Views LLM nötig", "st-Warnung")}${kpi(u.views.fehlt, "Views Objekt fehlt", "st-Manuell")}
      ${kpi(u.procedures.gesamt, "Procedures")}${kpi(u.procedures.regel, "Procedures über Regeln", "st-Ok")}${kpi(u.procedures.llm, "Procedures LLM nötig", "st-Warnung")}${kpi(u.procedures.fehlt, "Procedures Objekt fehlt", "st-Manuell")}
      ${kpi(u.objekte, "Functions, Trigger …")}${kpi(u.skripte.gesamt, "Skripte")}${kpi(u.skripte.regel + " / " + u.skripte.batches, "Skript-Batches über Regeln")}</div>`;
  }
  if (z.lauf) {
    const l = z.lauf;
    h += `<h3>${current.job.request.kind === "check" ? "Prüfung" : "Einspielen"}</h3><div class="kpis">${kpi(l.ok, "Statements ok", "st-Ok")}${kpi(l.fehler, "Statements nicht ok", l.fehler ? "bad" : "")}
      ${l.views != null ? kpi(l.views_ok + " / " + l.views, "Views eingespielt") : ""}${l.procs != null ? kpi(l.procs_ok + " / " + l.procs, "Procedures eingespielt") : ""}
      ${l.llm_aufrufe != null ? kpi(l.llm_aufrufe, "LLM-Aufrufe") : ""}</div>${l.abgebrochen ? `<p class="bad">Abgebrochen: ${esc(l.abgebrochen)}</p>` : ""}`;
  }
  if (z.test) {
    const x = z.test;
    h += `<h3>Objekttest</h3><div class="kpis">${kpi(x.views, "Views im Bestand")}${kpi(x.vorhanden, "auf Teradata")}${kpi(x.gelesen, "gelesen")}${kpi(x.fehler, "Fehler", x.fehler ? "bad" : "st-Ok")}</div>`;
  }
  const md = await file("bericht.md");
  if (md) h += `<h3>Bericht</h3><pre class="code">${esc(md)}</pre>`;
  t.innerHTML = h || `<p class="muted">Noch keine Ergebnisse.</p>`;
}

// ---------------------------------------------------------------- Objekte

function rowsFromReport(b, run) {
  const rows = [];
  const deployed = {};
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
      quelle: null, loc: { file: s.file, line: 1 }, batches: s.batches });
  }
  for (const r of rows) {
    const d = deployed[r.db + "." + r.name];
    if (d) { r.eingespielt = d.ok ? (d.origin === "llm" ? "ok (LLM)" : "ok") : (d.note ? "nicht gesendet" : "Fehler"); r.ziel = d.sql || r.ziel;
      if (d.error) r.gruende.unshift("Teradata: " + (d.error.code ? `[${d.error.code}] ` : "") + d.error.message); if (d.note) r.gruende.unshift(d.note); }
  }
  return rows;
}

async function renderObjects() {
  const t = $("#tab");
  t.innerHTML = `<p class="muted">lade Bericht …</p>`;
  const b = await file("bericht.json");
  if (!b) { t.innerHTML = `<p class="muted">Kein Bericht in diesem Lauf.</p>`; return; }
  const run = (await file("einspielen.json")) || null;
  const rows = rowsFromReport(b, run);
  const arten = [...new Set(rows.map((r) => r.art))];
  t.innerHTML = `<div class="filters">
      <select id="f-art"><option value="">alle Arten</option>${arten.map((a) => `<option>${esc(a)}</option>`).join("")}</select>
      <select id="f-st"><option value="">jeder Stand</option><option value="Ok">ok / über Regeln</option><option value="Warnung">LLM nötig / Warnung / offen</option><option value="Manuell">manuell / Objekt fehlt</option>
        ${run ? `<option value="E-ok">eingespielt</option><option value="E-bad">beim Einspielen nicht ok</option>` : ""}</select>
      <input id="f-q" type="text" placeholder="Name, Datenbank oder Grund suchen">
      <span class="muted" id="f-n"></span></div>
    <div class="scroll"><table><thead><tr><th>Art</th><th>Datenbank</th><th>Name</th><th>Stand</th>${run ? "<th>Einspielen</th>" : ""}<th>Grund</th></tr></thead><tbody id="obj"></tbody></table></div>
    <div id="detail"></div>`;
  const draw = () => {
    const a = $("#f-art").value, st = $("#f-st").value, q = $("#f-q").value.toLowerCase();
    const shown = rows.filter((r) => (!a || r.art === a)
      && (!st || (st === "E-ok" ? r.eingespielt && r.eingespielt.startsWith("ok") : st === "E-bad" ? r.eingespielt && !r.eingespielt.startsWith("ok") : r.status === st))
      && (!q || (r.db + "." + r.name + " " + r.gruende.join(" ")).toLowerCase().includes(q)));
    $("#f-n").textContent = `${shown.length} von ${rows.length}`;
    $("#obj").innerHTML = shown.slice(0, 1500).map((r, i) => `<tr class="click" data-i="${rows.indexOf(r)}"><td>${esc(r.art)}</td><td>${esc(r.db)}</td><td>${esc(r.name)}</td>
      <td class="st-${esc(r.status)}">${esc(stand(r.art, r.status))}</td>${run ? `<td class="${r.eingespielt && !r.eingespielt.startsWith("ok") ? "bad" : ""}">${esc(r.eingespielt || "")}</td>` : ""}
      <td class="muted">${esc((r.gruende[0] || "") + (r.gruende.length > 1 ? ` (+${r.gruende.length - 1})` : ""))}</td></tr>`).join("");
    document.querySelectorAll("#obj tr").forEach((tr) => tr.onclick = () => {
      document.querySelectorAll("#obj tr").forEach((x) => x.classList.remove("sel"));
      tr.classList.add("sel");
      detail(rows[Number(tr.dataset.i)]);
    });
  };
  ["#f-art", "#f-st"].forEach((s) => $(s).onchange = draw);
  $("#f-q").oninput = draw;
  draw();
  const hit = wantObjekt && rows.find((r) => r.db + "." + r.name === wantObjekt);
  wantObjekt = null;
  if (hit) detail(hit);
}

function detail(r) {
  history.replaceState(null, "", `#lauf=${current.id}&tab=objekte&objekt=${encodeURIComponent(r.db + "." + r.name)}`);
  $("#detail").innerHTML = `<h3>${esc(r.art)} ${esc(r.db)}.${esc(r.name)} <span class="st-${esc(r.status)}">${esc(stand(r.art, r.status))}</span></h3>
    <div class="muted">${esc(r.loc ? r.loc.file + ":" + r.loc.line : "")}</div>
    ${r.gruende.length ? `<ul class="reasons">${r.gruende.map((g) => `<li>${esc(g)}</li>`).join("")}</ul>` : ""}
    <div class="${r.quelle ? "split" : ""}">
      ${r.quelle ? `<div><b>MS SQL</b><pre class="code">${esc(r.quelle)}</pre></div>` : ""}
      <div><b>Teradata</b><pre class="code">${esc(r.ziel || "– (kein SQL)")}</pre></div></div>`;
  $("#detail").scrollIntoView({ behavior: "smooth", block: "start" });
}

// ---------------------------------------------------------------- Einspielen / Prüfung

async function renderRun() {
  const t = $("#tab");
  const r = (await file("einspielen.json")) || (await file("pruefung.json"));
  if (!r) { t.innerHTML = `<p class="muted">Dieser Lauf hat nichts eingespielt oder geprüft.</p>`; return; }
  const bad = r.steps.filter((s) => !s.ok);
  const vbad = [...(r.views || []), ...(r.procs || [])].filter((v) => !v.ok);
  let h = `<div class="kpis">${kpi(r.steps.length, "Statements")}${kpi(r.steps.length - bad.length, "ok", "st-Ok")}${kpi(bad.length, "nicht ok", bad.length ? "bad" : "")}
    ${kpi((r.skipped || []).length, "nicht gesendet")}</div>`;
  if (r.aborted) h += `<p class="bad">Abgebrochen: ${esc(r.aborted)}</p>`;
  if (bad.length) h += `<h3>Statements nicht ok</h3><div class="scroll"><table><thead><tr><th>Objekt</th><th>Aktion</th><th>Fehler</th></tr></thead><tbody>
    ${bad.map((s) => `<tr><td>${esc(s.object)}</td><td>${esc(s.action)}</td><td class="bad">${esc(s.error ? (s.error.code ? `[${s.error.code}] ` : "") + s.error.message : s.lint.join("; "))}</td></tr>`).join("")}</tbody></table></div>`;
  if (vbad.length) h += `<h3>Views und Procedures nicht eingespielt</h3><div class="scroll"><table><thead><tr><th>Objekt</th><th>Herkunft</th><th>Versuche</th><th>Grund</th></tr></thead><tbody>
    ${vbad.map((v) => `<tr><td>${esc(v.object)}</td><td>${esc(v.origin)}</td><td class="num">${v.attempts}</td><td>${esc(v.note || (v.error ? (v.error.code ? `[${v.error.code}] ` : "") + v.error.message : ""))}</td></tr>`).join("")}</tbody></table></div>`;
  if ((r.skipped || []).length) h += `<h3>Nicht gesendet</h3><div class="log">${esc(r.skipped.join("\n"))}</div>`;
  t.innerHTML = h;
}

// ---------------------------------------------------------------- Objekttest

async function renderTest() {
  const t = $("#tab");
  const r = await file("objekttest.json");
  if (!r) { t.innerHTML = `<p class="muted">Kein Objekttest in diesem Lauf.</p>`; return; }
  const bad = r.tested.filter((x) => !x.ok);
  t.innerHTML = `<div class="kpis">${kpi(r.views_total, "Views im Bestand")}${kpi(r.views_deployed, "auf Teradata")}${kpi(r.tested.length, "gelesen")}${kpi(bad.length, "Fehler", bad.length ? "bad" : "st-Ok")}</div>
    ${bad.length ? `<h3>Fehler</h3><table><thead><tr><th>View</th><th>Herkunft</th><th>Fehler</th></tr></thead><tbody>
    ${bad.map((x) => `<tr><td>${esc(x.database)}.${esc(x.name)}</td><td>${esc(x.origin)}</td><td class="bad">${esc(x.error ? (x.error.code ? `[${x.error.code}] ` : "") + x.error.message : "")}</td></tr>`).join("")}</tbody></table>` : `<p class="st-Ok">Alle gelesenen Views ok.</p>`}`;
}

// ---------------------------------------------------------------- Dateien

async function renderFiles() {
  const t = $("#tab");
  let list = [];
  try { list = await api(`/api/jobs/${current.id}/dateien`); } catch (e) { /* leer */ }
  if (!list.length) { t.innerHTML = `<p class="muted">Keine Dateien.</p>`; return; }
  t.innerHTML = `<div class="filters"><input id="f-file" type="text" placeholder="Datei suchen"><span class="muted">${list.length} Dateien</span></div>
    <div class="split"><div class="scroll"><table><tbody id="files"></tbody></table></div><div><pre class="code" id="fileview">Datei wählen</pre></div></div>`;
  const draw = () => {
    const q = $("#f-file").value.toLowerCase();
    $("#files").innerHTML = list.filter((f) => !q || f.pfad.toLowerCase().includes(q)).slice(0, 2000)
      .map((f) => `<tr class="click" data-p="${esc(f.pfad)}"><td>${esc(f.pfad)}</td><td class="num muted">${(f.bytes / 1024).toFixed(1)} KB</td></tr>`).join("");
    document.querySelectorAll("#files tr").forEach((tr) => tr.onclick = async () => {
      document.querySelectorAll("#files tr").forEach((x) => x.classList.remove("sel"));
      tr.classList.add("sel");
      const p = tr.dataset.p;
      if (p.endsWith(".json") && list.find((f) => f.pfad === p).bytes > 2e6) { $("#fileview").textContent = "Datei gross; Inhalt über die Tabs Objekte bzw. Einspielen ansehen."; return; }
      const c = await file(p);
      $("#fileview").textContent = typeof c === "string" ? c : JSON.stringify(c, null, 2);
    });
  };
  $("#f-file").oninput = draw;
  draw();
}

// ---------------------------------------------------------------- Start

document.querySelectorAll("input[name=kind]").forEach((r) => r.onchange = updateForm);
["#dry_run", "#views_only", "#procs_only", "#views_sample", "#procs_sample", "#sample"].forEach((s) => { $(s).oninput = updateForm; $(s).onchange = updateForm; });
$("#form").onsubmit = submit;
$("#quelle").value = localStorage.getItem("quelle") || "";
$("#nur").value = localStorage.getItem("nur") || "";
$("#ohne").value = localStorage.getItem("ohne") || "";
updateForm();
loadInfo();
loadJobs();
setInterval(loadJobs, 3000);
// Link auf Lauf und Tab: #lauf=4&tab=objekte
{
  const h = new URLSearchParams(location.hash.slice(1));
  if (h.get("lauf")) openJob(Number(h.get("lauf"))).then(() => h.get("tab") && showTab(h.get("tab")));
}
