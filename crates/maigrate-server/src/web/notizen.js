// Todos, Wissen und ihre Ordner (Einstellungen). Lädt vor app.js: beim Laden hier nichts
// aus app.js benutzen, nur in den Funktionen.
"use strict";

const NOTIZ = {
  de: {
    laden: "wird geladen …", speichern: "Speichern", abbrechen: "Abbrechen", bearbeiten: "Bearbeiten", verwerfen_q: "Deine Änderungen sind nicht gespeichert. Verwerfen?",
    app: "Anwendung", projekte: "Projekte", titel: "Titel", text: "Beschreibung (Markdown)", datei: "Datei",
    td: { t: "Todos", help: "Todos für mAIgrate selbst und für jedes Projekt. Jedes Todo ist eine Markdown-Datei auf dem Server.", neu: "+ Neues Todo", suche: "Todos durchsuchen …", offene: "nicht erledigte", alle: "alle",
      waehlen: "Wähle links ein Todo.", leer: "Keine Todos für diese Auswahl.", leer_b: "Noch keine Todos in diesem Bereich.", status: "Status", kategorie: "Kategorie", prio: "Priorität", auf: "Wartet auf", ohne_kat: "Ohne Kategorie", keine: "keine",
      erledigt: "Als erledigt markieren", wieder: "Wieder öffnen", am: "erledigt am", seit: "erstellt am", stufe: "Ausbaustufe", neu_t: "Neues Todo für «{n}»", kein_text: "Keine Beschreibung.",
      oeff: "Das gilt für mAIgrate selbst, nicht für ein Projekt. Der Programmordner steht öffentlich auf GitHub: bitte keine Namen von Kunden und keine Objekte aus ihrem Bestand.",
      st: { offen: "offen", "in Arbeit": "in Arbeit", wartet: "wartet", erledigt: "erledigt", verworfen: "verworfen" }, pr: { hoch: "hoch", mittel: "mittel", niedrig: "niedrig" } },
    wi: { t: "Wissen", help: "Regeln, Beschreibungen und Notizen. Das LLM bekommt im Chat und beim Beschreiben die Abschnitte, die zur Frage passen. Beim Übersetzen nur aus Seiten, die dafür freigegeben sind.", suche: "Im Wissen suchen …", waehlen: "Wähle links eine Seite oder suche.",
      neu: "+ Neue Seite", neu_t: "Neue Seite in «{n}»", leer: "Noch keine Seiten.", fehlt: "Ordner fehlt", lesen: "nur lesen", regeln: "Geltende Regeln", beschreibungen: "Beschreibungen der Objekte", treffer: "{n} Treffer", nichts: "Nichts gefunden.",
      ki: "Das LLM bekommt diese Seite", kis: { ja: "im Chat und beim Beschreiben", "übersetzen": "auch beim Übersetzen", nein: "nie" }, ki_h: "Für das Übersetzen nur kurze, eindeutige Regeln freigeben. Allgemeine Texte verschlechtern das Ergebnis.", kip: { "übersetzen": "auch Übersetzen", nein: "nicht fürs LLM" }, inhalt: "Inhalt", zurueck: "← Alle Seiten", aussen: "Dieser Link führt aus dem Ordner hinaus: {p}", bild: "Bild", in_neu: "Bereich", auf_objekt: "In der Lineage öffnen",
      regeln_h: "So arbeitet mAIgrate heute. Eigene Entscheide kommen aus dem Chat und stehen in der Datei des Projekts." },
    pf: { t: "Ordner für Todos und Wissen", help: "Hier liegen die Markdown-Dateien. Leer heisst Standard. Der Ordner muss für den Dienst erreichbar sein.", bereich: "Bereich", todos: "Todos", wissen: "Wissen", aendern: "Ändern", dateien: "{n} Dateien", eine: "1 Datei", noch: "noch leer",
      neu: "Neuer Ordner auf dem Server", mit: "Vorhandene Dateien in den neuen Ordner verschieben ({n})", std: "Standard", std_b: "Zurück zum Standard", ok: "Gespeichert.", okn: "Gespeichert. {n} Dateien verschoben.", ok1: "Gespeichert. 1 Datei verschoben.", lesen: "Dazu nur zum Lesen, für alle Projekte (maigrate.local.toml, [server] wissen_lesen):",
      ohne: "Die vorhandenen Dateien bleiben im alten Ordner und erscheinen hier nicht mehr." },
  },
  en: {
    laden: "loading …", speichern: "Save", abbrechen: "Cancel", bearbeiten: "Edit", verwerfen_q: "Your changes are not saved. Discard them?",
    app: "Application", projekte: "Projects", titel: "Title", text: "Description (Markdown)", datei: "File",
    td: { t: "Todos", help: "Todos for mAIgrate itself and for each project. Each todo is a Markdown file on the server.", neu: "+ New todo", suche: "Search todos …", offene: "not done", alle: "all",
      waehlen: "Select a todo on the left.", leer: "No todos for this selection.", leer_b: "No todos in this area yet.", status: "Status", kategorie: "Category", prio: "Priority", auf: "Waiting for", ohne_kat: "No category", keine: "none",
      erledigt: "Mark as done", wieder: "Reopen", am: "done on", seit: "created on", stufe: "Stage", neu_t: "New todo for “{n}”", kein_text: "No description.",
      oeff: "This is about mAIgrate itself, not about a project. The program folder is public on GitHub: please no customer names and no objects from their systems.",
      st: { offen: "open", "in Arbeit": "in progress", wartet: "waiting", erledigt: "done", verworfen: "discarded" }, pr: { hoch: "high", mittel: "medium", niedrig: "low" } },
    wi: { t: "Knowledge", help: "Rules, descriptions and notes. In the chat and when describing, the LLM gets the sections that match the question. When translating, only from pages released for it.", suche: "Search knowledge …", waehlen: "Select a page on the left or search.",
      neu: "+ New page", neu_t: "New page in “{n}”", leer: "No pages yet.", fehlt: "folder missing", lesen: "read only", regeln: "Rules in effect", beschreibungen: "Object descriptions", treffer: "{n} results", nichts: "Nothing found.",
      ki: "The LLM gets this page", kis: { ja: "in the chat and when describing", "übersetzen": "also when translating", nein: "never" }, ki_h: "Release only short, clear rules for translating. General texts make the result worse.", kip: { "übersetzen": "also translating", nein: "not for the LLM" }, inhalt: "Contents", zurueck: "← All pages", aussen: "This link leads outside the folder: {p}", bild: "Image", in_neu: "Area", auf_objekt: "Open in lineage",
      regeln_h: "How mAIgrate works today. Your own decisions come from the chat and are in the project's file." },
    pf: { t: "Folders for todos and knowledge", help: "The Markdown files are stored here. Empty means default. The service must be able to reach the folder.", bereich: "Area", todos: "Todos", wissen: "Knowledge", aendern: "Change", dateien: "{n} files", eine: "1 file", noch: "still empty",
      neu: "New folder on the server", mit: "Move existing files to the new folder ({n})", std: "default", std_b: "Back to default", ok: "Saved.", okn: "Saved. {n} files moved.", ok1: "Saved. 1 file moved.", lesen: "Also read-only, for all projects (maigrate.local.toml, [server] wissen_lesen):",
      ohne: "The existing files stay in the old folder and no longer appear here." },
  },
};
const N = () => NOTIZ[lang];

// Offene Bearbeitung: vor dem Weggehen fragen
let notizOffen = false;
function notizFrei() {
  if (notizOffen && !confirm(N().verwerfen_q)) return false;
  notizOffen = false;
  return true;
}
window.addEventListener("beforeunload", (e) => { if (notizOffen) e.preventDefault(); });

// Markdown: HTML im Text bleibt Text, Bilder lädt die Seite nicht, keine Skript-Links
marked.use({
  gfm: true,
  renderer: {
    html(t) { return esc(t.text ?? t.raw ?? ""); },
    image(t) { return `<span class="muted">[${N().wi.bild}: ${esc(t.text || t.href)}]</span>`; },
  },
  walkTokens(t) { if (t.type === "link" && /^\s*(javascript|vbscript|data):/i.test(t.href || "")) t.href = "#"; },
});
const ohneKopf = (t) => t.replace(/^\uFEFF?---\r?\n[\s\S]*?\r?\n---[ \t]*(\r?\n|$)/, "");
const mdAnker = (t) => t.toLowerCase().replace(/[^\p{L}\p{N}\- _]/gu, "").trim().replace(/ /g, "-");
// Text anzeigen; `link(href)` bekommt relative Links
function mdZeigen(el, text, link) {
  el.innerHTML = marked.parse(text);
  el.querySelectorAll("h1,h2,h3,h4,h5,h6").forEach((h) => { h.dataset.anker = mdAnker(h.textContent); });
  el.querySelectorAll("table").forEach((t) => { const d = document.createElement("div"); d.className = "scroll-x"; t.replaceWith(d); d.append(t); });
  el.querySelectorAll("a").forEach((a) => {
    const h = a.getAttribute("href") || "";
    if (/^(https?:|mailto:)/i.test(h)) { a.target = "_blank"; a.rel = "noopener"; return; }
    a.onclick = (e) => {
      e.preventDefault();
      if (h.startsWith("#")) mdSprung(el, decodeURIComponent(h.slice(1))); else if (link) link(h);
    };
  });
}
function mdSprung(el, anker) {
  const h = [...el.querySelectorAll("[data-anker]")].find((x) => x.dataset.anker === mdAnker(anker));
  if (h) h.scrollIntoView({ block: "start" });
}

// ---------------------------------------------------------------- Todos

const td = { d: null, bereich: localStorage.getItem("todo-bereich") || "", datei: null, filter: "offene", q: "", form: null };
const tdZu = (e) => e.status === "erledigt" || e.status === "verworfen";
const bName = (b) => (b.id === "" ? `mAIgrate (${N().app})` : b.name);

async function renderTodos(datei) {
  const n = N();
  if (datei !== undefined) td.datei = datei;
  td.form = null;
  $("#app").innerHTML = `<div class="notiz"><section class="card n-links"><h2>${n.td.t}</h2><p class="muted">${n.laden}</p></section><section class="card n-rechts" id="td-d"></section></div>`;
  try { td.d = await api("/api/todos"); } catch (e) { if (view === "todos") $(".n-links p").outerHTML = `<p class="bad">${esc(e.message)}</p>`; return; }
  if (view === "todos") tdZeichnen();
}
const tdBereich = () => td.d.bereiche.find((b) => b.id === td.bereich) || td.d.bereiche[0];

function tdZeichnen() {
  const n = N(), l = n.td, b = tdBereich();
  td.bereich = b.id;
  const offen = (x) => x.eintraege.filter((e) => !tdZu(e)).length;
  const reiter = (x) => `<button type="button" data-b="${esc(x.id)}" class="${x.id === b.id ? "on" : ""}">${esc(x.id === "" ? "mAIgrate" : x.name)} <small>${offen(x)}</small></button>`;
  const an = td.d.bereiche.filter((x) => x.id && (!x.archiviert || x.id === b.id));
  $(".n-links").innerHTML = `<h2>${l.t}</h2><div class="help">${l.help}</div>
    <div class="n-grp">${n.app}</div><div class="chips">${reiter(td.d.bereiche[0])}</div>
    ${an.length ? `<div class="n-grp">${n.projekte}</div><div class="chips">${an.map(reiter).join("")}</div>` : ""}
    <div class="n-tools n-td"><input type="text" id="td-q" placeholder="${l.suche}" value="${esc(td.q)}" aria-label="${l.suche}">
      <select id="td-f" aria-label="${l.status}">${[["offene", l.offene], ...td.d.status.map((s) => [s, l.st[s]]), ["alle", l.alle]].map(([v, t]) => `<option value="${v}" ${v === td.filter ? "selected" : ""}>${t}</option>`).join("")}</select>
      <button type="button" class="btn" id="td-neu">${l.neu}</button></div>
    <div class="n-liste" id="td-l"></div>`;
  $$(".n-links [data-b]").forEach((x) => x.onclick = () => { if (!notizFrei()) return; td.bereich = x.dataset.b; td.datei = null; td.form = null; localStorage.setItem("todo-bereich", td.bereich); tdZeichnen(); });
  $("#td-q").oninput = (e) => { td.q = e.target.value; tdListe(); };
  $("#td-f").onchange = (e) => { td.filter = e.target.value; tdListe(); };
  $("#td-neu").onclick = () => { if (!notizFrei()) return; td.datei = null; td.form = { neu: true, status: "offen", titel: "", kategorie: "", prio: "", wartet_auf: "", text: "" }; tdListe(); tdDetail(); };
  tdListe(); tdDetail();
}

function tdListe() {
  const l = N().td, b = tdBereich(), worte = td.q.toLowerCase().split(/\s+/).filter(Boolean);
  const r = b.eintraege.filter((e) => (td.filter === "alle" || (td.filter === "offene" ? !tdZu(e) : e.status === td.filter))
    && worte.every((w) => `${e.nr || ""} ${e.titel} ${e.kategorie} ${e.text}`.toLowerCase().includes(w)));
  const P = { hoch: 0, mittel: 1, "": 2, niedrig: 3 }, grp = new Map();
  r.sort((x, y) => tdZu(x) - tdZu(y) || (P[x.prio] ?? 2) - (P[y.prio] ?? 2) || natCmp(x.datei, y.datei))
    .forEach((e) => { const k = e.kategorie || ""; (grp.get(k) || grp.set(k, []).get(k)).push(e); });
  $("#td-l").innerHTML = [...grp.keys()].sort((x, y) => (x === "") - (y === "") || natCmp(x, y)).map((k) => `<div class="n-grp">${esc(k || l.ohne_kat)} <small>${grp.get(k).length}</small></div>
    ${grp.get(k).map((e) => `<button type="button" class="n-e ${e.datei === td.datei ? "on" : ""} ${tdZu(e) ? "zu" : ""}" data-d="${esc(e.datei)}"><span class="n-nr">${esc(e.nr || "")}</span><span class="n-t">${esc(e.titel.replace(/`/g, ""))}${e.status === "wartet" ? `<small>${l.auf}: ${esc(e.wartet_auf)}</small>` : ""}</span>${e.prio === "hoch" ? `<span class="pill bad">${l.pr.hoch}</span>` : ""}${tdPill(e.status)}</button>`).join("")}`).join("")
    || `<p class="muted">${b.eintraege.length ? l.leer : l.leer_b}</p>`;
  $$("#td-l [data-d]").forEach((x) => x.onclick = () => { if (!notizFrei()) return; td.datei = x.dataset.d; td.form = null; tdListe(); tdDetail(); });
}
const tdPill = (s) => (s === "offen" ? "" : `<span class="pill ${{ "in Arbeit": "rev", wartet: "warn", erledigt: "ok" }[s] || "skip"}">${esc(N().td.st[s] || s)}</span>`);

function tdDetail() {
  const n = N(), l = n.td, el = $("#td-d"), b = tdBereich(), e = b.eintraege.find((x) => x.datei === td.datei);
  history.replaceState(null, "", "#" + new URLSearchParams(Object.assign({ todos: b.id }, e ? { todo: e.datei } : {})));
  if (td.form) return tdForm();
  if (!e) { el.innerHTML = `<p class="muted">${l.waehlen}</p>`; return; }
  el.innerHTML = `<div class="n-kopf"><h2>${e.nr ? `<span class="muted">${esc(e.nr)}</span> ` : ""}${marked.parseInline(e.titel)}</h2><div class="bs-bar n-btn">
      <button type="button" class="btn2" id="td-b">${n.bearbeiten}</button><button type="button" class="btn2" id="td-ok">${tdZu(e) ? l.wieder : l.erledigt}</button></div></div>
    <div class="n-meta">${tdPill(e.status) || `<span class="pill skip">${l.st.offen}</span>`}${e.wartet_auf ? `<span>${l.auf}: <b>${esc(e.wartet_auf)}</b></span>` : ""}${e.prio ? `<span>${l.prio}: <b>${esc(l.pr[e.prio] || e.prio)}</b></span>` : ""}${e.kategorie ? `<span>${l.kategorie}: <b>${esc(e.kategorie)}</b></span>` : ""}
      ${e.stufe ? `<span>${l.stufe} ${esc(e.stufe)}</span>` : ""}${e.erstellt ? `<span>${l.seit} ${esc(e.erstellt)}</span>` : ""}${e.erledigt ? `<span>${l.am} ${esc(e.erledigt)}</span>` : ""}</div>
    <div class="md" id="td-md"></div><div class="msg" id="td-m"></div><div class="help n-fuss">${n.datei}: ${esc(e.datei)}</div>`;
  if (e.text) mdZeigen($("#td-md"), e.text); else $("#td-md").innerHTML = `<p class="muted">${l.kein_text}</p>`;
  $("#td-b").onclick = () => { td.form = Object.assign({}, e); tdDetail(); };
  $("#td-ok").onclick = () => tdSpeichern({ datei: e.datei, version: e.version, status: tdZu(e) ? "offen" : "erledigt" });
}

function tdForm() {
  const n = N(), l = n.td, f = td.form, b = tdBereich(), el = $("#td-d"), opt = (v, t, a) => `<option value="${esc(v)}" ${v === a ? "selected" : ""}>${esc(t)}</option>`;
  const kats = [...new Set(b.eintraege.map((e) => e.kategorie).filter(Boolean))].sort(natCmp);
  el.innerHTML = `<h2>${f.neu ? esc(fmt(l.neu_t, { n: bName(b) })) : `${esc(f.nr || "")} ${n.bearbeiten}`}</h2>${b.id === "" ? `<div class="help">${l.oeff}</div>` : ""}
    <form id="td-form" class="n-form"><label>${n.titel}<input type="text" name="titel" value="${esc(f.titel)}" required maxlength="200"></label>
      <div class="n-felder"><label>${l.status}<select name="status">${td.d.status.map((s) => opt(s, l.st[s], f.status)).join("")}</select></label>
        <label>${l.prio}<select name="prio">${opt("", l.keine, f.prio)}${td.d.prio.map((s) => opt(s, l.pr[s], f.prio)).join("")}</select></label>
        <label>${l.kategorie}<input type="text" name="kategorie" list="td-kat" value="${esc(f.kategorie)}"><datalist id="td-kat">${kats.map((k) => `<option value="${esc(k)}">`).join("")}</datalist></label></div>
      <label id="td-wa">${l.auf}<input type="text" name="wartet_auf" value="${esc(f.wartet_auf)}"></label>
      <label>${n.text}<textarea name="text" class="bs-edit">${esc(f.text)}</textarea></label>
      <div class="bs-bar"><button class="btn" type="submit">${n.speichern}</button><button type="button" class="btn2" id="td-x">${n.abbrechen}</button><span class="msg" id="td-m"></span></div></form>`;
  const form = $("#td-form"), wa = () => { const w = form.status.value === "wartet"; $("#td-wa").hidden = !w; form.wartet_auf.required = w; };
  wa(); form.status.onchange = wa;
  form.oninput = () => { notizOffen = true; };
  $("#td-x").onclick = () => { if (!notizFrei()) return; td.form = null; tdDetail(); };
  form.onsubmit = (ev) => { ev.preventDefault(); tdSpeichern(Object.assign(Object.fromEntries(new FormData(form)), f.neu ? {} : { datei: f.datei, version: f.version })); };
  if (f.neu) form.titel.focus();
}

async function tdSpeichern(v) {
  try {
    const r = await api("/api/todos", { method: "POST", body: JSON.stringify(Object.assign({ bereich: td.bereich }, v)) });
    notizOffen = false; td.form = null; td.datei = r.datei;
    td.d = await api("/api/todos");
    if (view === "todos") tdZeichnen();
  } catch (e) { if ($("#td-m")) $("#td-m").innerHTML = `<span class="bad">${esc(e.message)}</span>`; }
}

// ---------------------------------------------------------------- Wissen

const wi = { d: null, b: null, pfad: null, q: "", seite: null, zu: new Set(["regeln", "beschreibungen"]), timer: null };
async function renderWissen(bereich, pfad, ort) {
  const n = N();
  if (pfad !== undefined) { wi.b = bereich; wi.pfad = pfad; }
  $("#app").innerHTML = `<div class="notiz"><section class="card n-links"><h2>${n.wi.t}</h2><p class="muted">${n.laden}</p></section><section class="card n-rechts" id="wi-d"><p class="muted">${n.wi.waehlen}</p></section></div>`;
  try { wi.d = await api("/api/wissen"); } catch (e) { if (view === "wissen") $(".n-links p").outerHTML = `<p class="bad">${esc(e.message)}</p>`; return; }
  if (view !== "wissen") return;
  wiBaum();
  if (wi.pfad) wiOeffne(wi.b, wi.pfad, ort); else history.replaceState(null, "", "#wissen");
}
const wiName = (b) => ({ regeln: N().wi.regeln, beschreibungen: N().wi.beschreibungen })[b.id] || bName(b);

function wiBaum() {
  const n = N(), l = n.wi;
  // Vom Projekt nur das gewählte: die Regeln und Beschreibungen gehören auch dazu
  const bs = wi.d.bereiche.filter((b) => b.art !== "projekt" || b.id === pid || b.id === wi.b);
  $(".n-links").innerHTML = `<h2>${l.t}</h2><div class="help">${l.help}</div>
    <div class="n-tools"><input type="text" id="wi-q" placeholder="${l.suche}" value="${esc(wi.q)}" aria-label="${l.suche}"><button type="button" class="btn" id="wi-neu">${l.neu}</button></div>
    <div class="n-liste" id="wi-l"></div>`;
  const baum = () => {
    $("#wi-l").innerHTML = bs.map((b) => `<details data-b="${esc(b.id)}" ${wi.zu.has(b.id) ? "" : "open"}><summary class="n-grp" title="${esc(b.ordner || "")}">${esc(wiName(b))} <small>${b.dateien.length}</small>${b.art === "lesen" ? ` <span class="pill skip">${l.lesen}</span>` : ""}${b.vorhanden || b.art === "projekt" || b.art === "anwendung" ? "" : ` <span class="pill warn">${l.fehlt}</span>`}</summary>
      ${b.dateien.map((f) => { const o = b.art === "regeln" || b.art === "beschreibungen" ? "" : f.pfad.split("/").slice(0, -1).join("/"); return `<button type="button" class="n-e ${b.id === wi.b && f.pfad === wi.pfad ? "on" : ""}" data-p="${esc(f.pfad)}"><span class="n-t">${esc(f.titel.replace(/`/g, ""))}${o ? `<small>${esc(o)}</small>` : ""}</span>${l.kip[f.ki] ? `<span class="pill ${f.ki === "nein" ? "skip" : "rev"}">${l.kip[f.ki]}</span>` : ""}</button>`; }).join("") || `<p class="muted n-leer">${l.leer}</p>`}</details>`).join("");
    $$("#wi-l details").forEach((d) => {
      d.ontoggle = () => { if (d.open) wi.zu.delete(d.dataset.b); else wi.zu.add(d.dataset.b); };
      d.querySelectorAll("[data-p]").forEach((x) => x.onclick = () => { if (notizFrei()) wiOeffne(d.dataset.b, x.dataset.p); });
    });
  };
  const suche = async () => {
    const q = wi.q.trim();
    if (q.length < 2) return baum();
    try {
      const r = await api("/api/wissen/suche?q=" + encodeURIComponent(q));
      if (!$("#wi-l") || wi.q.trim() !== q) return;
      $("#wi-l").innerHTML = `<div class="n-grp">${r.treffer.length ? fmt(l.treffer, { n: r.treffer.length }) : l.nichts}</div>${r.treffer.map((x, i) => `<button type="button" class="n-e" data-i="${i}"><span class="n-t">${esc(x.titel)}${x.ort ? ` › ${esc(x.ort)}` : ""}<small>${esc(x.name)} · ${esc(x.text.replace(/[|*#`]+/g, " ").replace(/\s+/g, " "))}</small></span></button>`).join("")}`;
      $$("#wi-l [data-i]").forEach((b) => b.onclick = () => { if (!notizFrei()) return; const x = r.treffer[Number(b.dataset.i)]; wiOeffne(x.bereich, x.pfad, x.ort); });
    } catch (e) { if ($("#wi-l")) $("#wi-l").innerHTML = `<p class="bad">${esc(e.message)}</p>`; }
  };
  $("#wi-q").oninput = (e) => { wi.q = e.target.value; clearTimeout(wi.timer); wi.timer = setTimeout(suche, 250); };
  $("#wi-neu").onclick = () => { if (notizFrei()) wiForm(null); };
  if (wi.q) suche(); else baum();
}

async function wiOeffne(b, pfad, ort) {
  const n = N(), l = n.wi, el = $("#wi-d");
  wi.b = b; wi.pfad = pfad;
  $$("#wi-l details .n-e").forEach((x) => x.classList.toggle("on", x.dataset.p === pfad && x.closest("details").dataset.b === b));
  history.replaceState(null, "", "#" + new URLSearchParams({ wissen: b, seite: pfad }));
  el.innerHTML = `<p class="muted">${n.laden}</p>`;
  let s;
  try { s = await api(`/api/wissen/seite?${new URLSearchParams({ bereich: b, pfad })}`); } catch (e) { el.innerHTML = `<p class="bad">${esc(e.message)}</p>`; return; }
  if (wi.b !== b || wi.pfad !== pfad || !$("#wi-d")) return;
  const text = ohneKopf(s.text);
  el.innerHTML = `<div class="n-kopf"><h2>${esc(s.titel)}</h2><div class="bs-bar n-btn">${s.schreibbar ? `<button type="button" class="btn2" id="wi-b">${n.bearbeiten}</button>` : `<span class="pill skip">${l.lesen}</span>`}${b === "beschreibungen" ? `<button type="button" class="btn2" id="wi-o">${l.auf_objekt}</button>` : ""}</div></div>
    ${b === "regeln" ? `<div class="help">${l.regeln_h}</div>` : ""}<div id="wi-toc"></div>
    ${s.code ? `<pre class="code">${esc(text)}</pre>` : `<div class="md" id="wi-md"></div>`}<div class="msg" id="wi-m"></div>${s.datei ? `<div class="help n-fuss">${n.datei}: ${esc(s.datei)}</div>` : ""}`;
  if ($("#wi-b")) $("#wi-b").onclick = () => wiForm(s);
  if ($("#wi-o")) $("#wi-o").onclick = () => { linSetzen(projQuelle(P()), [], [], pfad); go("lineage"); };
  if (s.code) return;
  const md = $("#wi-md");
  if (b === "beschreibungen") { md.className = "bs-text"; md.innerHTML = bsHtml(text); return; }
  // Der Titel steht schon oben
  mdZeigen(md, text.replace(/^\s*# (.*)\r?\n/, (m, t) => (t.trim() === s.titel ? "" : m)), (h) => wiLink(b, pfad, h));
  const hs = [...md.querySelectorAll("h1,h2,h3")];
  if (hs.length > 5) {
    $("#wi-toc").innerHTML = `<details class="n-toc"><summary>${l.inhalt}</summary>${hs.map((h, i) => `<button type="button" class="link t-${h.tagName}" data-h="${i}">${esc(h.textContent)}</button>`).join("")}</details>`;
    $$("#wi-toc [data-h]").forEach((x) => x.onclick = () => hs[Number(x.dataset.h)].scrollIntoView({ block: "start" }));
  }
  if (ort) mdSprung(md, ort.split(" › ").pop());
}

// Relativer Link auf eine andere Seite desselben Ordners
function wiLink(b, von, href) {
  const [p, anker] = href.split("#"), teile = von.split("/").slice(0, -1);
  let aussen = p.startsWith("/");
  for (const t of decodeURIComponent(p).split("/")) { if (t === "..") { if (!teile.length) aussen = true; teile.pop(); } else if (t && t !== ".") teile.push(t); }
  const z = teile.join("/"), da = (wi.d.bereiche.find((x) => x.id === b) || { dateien: [] }).dateien.some((f) => f.pfad === z);
  if (!aussen && da) wiOeffne(b, z, anker && decodeURIComponent(anker));
  else $("#wi-m").textContent = fmt(N().wi.aussen, { p: href });
}

function wiForm(s) {
  const n = N(), l = n.wi, el = $("#wi-d"), ziele = wi.d.bereiche.filter((b) => b.art === "anwendung" || (b.art === "projekt" && (b.id === pid || b.id === wi.b)));
  const start = ziele.some((b) => b.id === pid && pid) ? pid : "";
  el.innerHTML = `<h2>${s ? esc(s.titel) : l.neu.replace("+ ", "")}</h2><form id="wi-form" class="n-form">
      ${s ? "" : `<div class="n-felder"><label>${l.in_neu}<select name="bereich">${ziele.map((b) => `<option value="${esc(b.id)}" ${b.id === start ? "selected" : ""}>${esc(bName(b))}</option>`).join("")}</select></label><label>${n.titel}<input type="text" name="titel" required maxlength="200"></label></div><label>${l.ki}<select name="ki">${Object.entries(l.kis).map(([v, t]) => `<option value="${v}">${t}</option>`).join("")}</select></label><div class="help">${l.ki_h}</div>`}
      <div class="help" id="wi-oe" hidden>${n.td.oeff}</div><label>${s ? "Markdown" : n.text}<textarea name="text" class="bs-edit n-gross">${esc(s ? s.text : "")}</textarea></label>
      <div class="bs-bar"><button class="btn" type="submit">${n.speichern}</button><button type="button" class="btn2" id="wi-x">${n.abbrechen}</button><span class="msg" id="wi-m"></span></div></form>`;
  const form = $("#wi-form");
  form.oninput = () => { notizOffen = true; };
  const oe = () => { $("#wi-oe").hidden = (s ? wi.b : form.bereich.value) !== ""; };
  oe(); if (!s) form.bereich.onchange = oe;
  $("#wi-x").onclick = () => { if (!notizFrei()) return; if (wi.pfad) wiOeffne(wi.b, wi.pfad); else el.innerHTML = `<p class="muted">${l.waehlen}</p>`; };
  form.onsubmit = async (ev) => {
    ev.preventDefault();
    const titel = s ? "" : form.titel.value.trim(), b = s ? wi.b : form.bereich.value;
    const v = s ? { bereich: b, pfad: wi.pfad, version: s.version, text: form.text.value }
      : { bereich: b, titel, text: `${form.ki.value === "ja" ? "" : `---\nki: ${form.ki.value}\n---\n`}# ${titel}\n\n${form.text.value}` };
    try {
      const r = await api("/api/wissen", { method: "POST", body: JSON.stringify(v) });
      notizOffen = false; wi.q = "";
      if (view === "wissen") renderWissen(b, r.pfad);
    } catch (e) { if ($("#wi-m")) $("#wi-m").innerHTML = `<span class="bad">${esc(e.message)}</span>`; }
  };
  if (!s) form.titel.focus();
}

// ---------------------------------------------------------------- Einstellungen: Ordner

async function renderPfade(meldung) {
  const l = N().pf, el = $("#pfade");
  if (!el) return;
  let d;
  try { d = await api("/api/pfade"); } catch (e) { el.innerHTML = `<p class="bad">${esc(e.message)}</p>`; return; }
  if (!$("#pfade")) return;
  const anz = (x) => (x.dateien ? (x.dateien === 1 ? l.eine : fmt(l.dateien, { n: x.dateien })) : l.noch);
  const zelle = (b, art) => { const x = b[art]; return `<td><div class="mkn">${esc(x.pfad)}</div><small>${anz(x)}${x.pfad === x.standard ? ` · ${l.std}` : ""}</small> <button type="button" class="link" data-b="${esc(b.id)}" data-a="${art}">${l.aendern}</button></td>`; };
  el.innerHTML = `<h3>${l.t}</h3><div class="help">${l.help}</div><div class="scroll-x"><table class="pf"><thead><tr><th>${l.bereich}</th><th>${l.todos}</th><th>${l.wissen}</th></tr></thead>
    <tbody>${d.bereiche.filter((b) => !b.archiviert).map((b) => `<tr><td><b>${esc(bName(b))}</b></td>${zelle(b, "todos")}${zelle(b, "wissen")}</tr>`).join("")}</tbody></table></div>
    <div id="pf-form"></div><div class="msg" id="pf-m">${meldung ? `<span class="ok">${esc(meldung)}</span>` : ""}</div>
    ${d.nur_lesen.length ? `<div class="help">${l.lesen}<br>${d.nur_lesen.map(esc).join("<br>")}</div>` : ""}`;
  $$("#pfade [data-a]").forEach((x) => x.onclick = () => {
    const b = d.bereiche.find((y) => y.id === x.dataset.b), art = x.dataset.a, p = b[art];
    $("#pf-m").textContent = "";
    $("#pf-form").innerHTML = `<form class="n-form pf-f"><b>${esc(bName(b))}: ${l[art]}</b><label>${l.neu}<input type="text" name="pfad" value="${esc(p.pfad)}" spellcheck="false"></label>
      ${p.dateien ? `<label class="check"><input type="checkbox" name="mit" checked><span>${fmt(l.mit, { n: p.dateien === 1 ? l.eine : fmt(l.dateien, { n: p.dateien }) })}</span></label><div class="help" id="pf-h" hidden>${l.ohne}</div>` : ""}
      <div class="bs-bar"><button class="btn" type="submit">${N().speichern}</button>${p.pfad === p.standard ? "" : `<button type="button" class="btn2" id="pf-std">${l.std_b}</button>`}<button type="button" class="btn2" id="pf-x">${N().abbrechen}</button></div></form>`;
    const f = $("#pf-form form");
    const los = async (pfad) => {
      $$("#pf-form button").forEach((y) => { y.disabled = true; });
      try {
        const r = await api("/api/pfade", { method: "POST", body: JSON.stringify({ bereich: b.id, art, pfad, verschieben: !!(f.mit && f.mit.checked) }) });
        renderPfade(r.verschoben === 1 ? l.ok1 : r.verschoben ? fmt(l.okn, { n: r.verschoben }) : l.ok);
      } catch (e) { $$("#pf-form button").forEach((y) => { y.disabled = false; }); $("#pf-m").innerHTML = `<span class="bad">${esc(e.message)}</span>`; }
    };
    if (f.mit) f.mit.onchange = () => { $("#pf-h").hidden = f.mit.checked; };
    f.onsubmit = (ev) => { ev.preventDefault(); los(f.pfad.value.trim()); };
    if ($("#pf-std")) $("#pf-std").onclick = () => los("");
    $("#pf-x").onclick = () => { $("#pf-form").innerHTML = ""; };
    f.pfad.focus(); f.scrollIntoView({ block: "nearest" });
  });
}
