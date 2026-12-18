// mAIgrate – Web-Oberfläche. Ohne Bibliotheken; spricht die JSON-API des Dienstes.
"use strict";

// ---------------------------------------------------------------- Texte (Deutsch, Englisch)

const TEXT = {
  de: {
    nav_runs: "Läufe", nav_settings: "Einstellungen",
    nav_start: "Neuer Lauf", nav_results: "Ergebnisse", nav_nl: "Nachlieferung",
    nl_t: "Nachlieferung: fehlende Objekte aus dem Altsystem",
    nl_help: "Hier stehen die Objekte, für die im Chat «Nachliefern» gewählt wurde. Die Reihenfolge ist die Priorität: mit den Pfeilen verschieben. Status und Notiz speichern sofort. Die Liste liegt bei den lokalen Regeln (nachlieferung.json), nicht im Repo.",
    nl_empty: "Die Liste ist leer. Einträge entstehen im Chat eines Laufs mit «Nachliefern».",
    nl_md: "Als Markdown herunterladen", nl_all: "auch verworfene zeigen", nl_del: "Entfernen", nl_del_q: "Eintrag entfernen?",
    nl_cols: ["Nr", "Objekt", "Art", "Wirkung", "Status", "Notiz", ""], nl_notiz: "Notiz, z. B. angefragt bei …",
    nl_status: { offen: "offen", angefragt: "angefragt", geliefert: "geliefert", verworfen: "verworfen" },
    nl_erfasst: "Erfasst", nl_geaendert: "geändert", nl_up: "nach oben", nl_down: "nach unten", nl_top: "ganz nach oben",
    chat_erk: "Erklären lassen (LLM)",
    cv_t: "Code", cv_show: "Code zeigen", cv_stelle: "Stelle {i} von {n}", cv_obj: "in {m} Objekten", cv_alle: "alle {n} Stellen →",
    cv_modes: { heute: "Heute", weglassen: "Weglassen", nachliefern: "Nachliefern", ersetzen: "Ersetzen" }, cv_vorschau: "Vorschau:",
    cv_ms: "MS SQL (alt)", cv_td: "Teradata (neu)", cv_lade: "Code wird gesucht …", cv_none: "Zu dieser Rückfrage gibt es keine Stelle im Code.",
    cv_ungefaehr: "Die Teradata-Stelle ist ungefähr: gesucht über die Anweisungen davor.", cv_nicht: "Die Stelle ist in Teradata nicht zu finden.",
    cv_leer: "Kein Teradata-Code: das Objekt ist nicht übersetzt.", cv_offen: "-- hier fehlt der Aufruf (Entscheid offen): ", cv_entf: "-- entfällt: ",
    cv_ersatz_leer: "‹Ersatz im Feld der Rückfrage eingeben›", cv_leg: { rot: "entfällt", gruen: "neu", gelb: "betroffen, offen", grau: "Umgebung" },
    cv_back: "← zurück zum Chat", cv_alle_db: "alle Datenbanken", cv_filter: "Objekt filtern …", cv_more: "weitere {n} zeigen",
    cv_entscheid: "Entscheid", cv_erledigt: "Diese Rückfrage ist schon entschieden.", cv_kopf: "Alle Stellen: {name}", cv_anzahl: "{n} Stellen in {m} Objekten.",
    tbl_note: "Die Tabelle wird so angelegt. Das ist nicht ideal, aber kein Fehler und kein Abbruch.",
    why: { nopi: "NO PRIMARY INDEX ist Regel 3 für den Primary Index: kein Primary Key und kein Unique Index in der Quelle. Teradata verteilt die Zeilen dann ohne Schlüssel auf die AMPs. Laden geht schnell, Joins und Zugriffe über einen Schlüssel brauchen mehr Arbeit. Besser: einen fachlichen Schlüssel in maigrate.local.toml unter [primary_index] vorgeben, z. B. \"DB.TABELLE\" = [\"SPALTE\"].",
      filtered: "Teradata kennt keine Filtered Indexes, der Index fehlt deshalb. Die Tabelle funktioniert. Bei einem Unique-Index prüft Teradata die Eindeutigkeit nicht; das muss der Ladeprozess sicherstellen." },
    rev_t: "Fachlich prüfen", rev_help: "Teradata prüft nur Syntax und Namen. mAIgrate hat die LLM-Fassung mit der Regel-Fassung verglichen (Spalten, Objekte, Literale, Joins, Filter, UNION) und das LLM ein zweites Mal gefragt. Ein Befund heisst: von Hand prüfen, nicht: falsch.",
    rev_ok: "fachlich ohne Befund", rev_pill: "prüfen",
    chat_q: "Rückfragen von mAIgrate", chat_q_help: "Entscheide zu Regeln speichert mAIgrate in den lokalen Regeln (rules.toml); der nächste Lauf kennt sie. Neu übersetzen startet einen eigenen Lauf nur für das Objekt.",
    chat_q_none: "Keine offenen Rückfragen.", chat_t: "Fragen an mAIgrate", chat_empty: "Noch keine Nachrichten. Beispiele: «status», «Warum ist MG_DB.V nicht eingespielt?», «Übersetze MG_DB.V neu, mit LEFT JOIN statt INNER JOIN».",
    chat_ph: "Frage oder Auftrag …", chat_send: "Senden", chat_think: "mAIgrate denkt …", chat_do: "Ausführen",
    chat_help: "Das LLM sieht Status, Objektnamen und Fehlermeldungen, keine Tabelleninhalte. Vorschläge laufen erst auf Klick.",
    chat_nollm: "Kein LLM konfiguriert: nur «status» und die Rückfragen gehen.",
    chat_in: { note: "Begründung (optional)", sql: "Ersatz-Ausdruck", target: "Ersatz-Objekt", hinweis: "Hinweis fürs LLM (optional)" },
    chat_need: "Bitte zuerst das Feld ausfüllen.", chat_who: { benutzer: "Du", maigrate: "mAIgrate", entscheid: "Entscheid" },
    chat_open: "Lauf öffnen", gezielt: "gezielt",
    act: { neu_uebersetzen: "neu übersetzen", regel_call: "Regel Aufruf", regel_missing: "Regel fehlendes Objekt" },
    live_t: "Jetzt", live_idle: "Wartet auf das nächste Objekt …", done_t: "Fertige Objekte", newest: "neueste zuerst",
    click_obj: "Objekt anklicken: Gründe, MS SQL und Teradata nebeneinander.", no_obj: "Für dieses Objekt gibt es noch keinen Code im Bericht.",
    lineage: "Reihenfolge der Datenbanken (Lineage, Quelle vor Ziel)", phase_c: "Abschnitt", st_err: "Fehler",
    active_t: "Laufende und wartende Läufe", no_active: "Gerade läuft nichts.", recent: "Zuletzt fertig", to_results: "Alle Ergebnisse ansehen",
    grp: { all: "Alle", deploy: "Auf Teradata eingespielt", check: "Geprüft", test: "Objekttest", translate: "Nur übersetzt", plan: "Nur geplant" },
    line: { views: "Views", procs: "Proc.", rule: "über Regeln", ok: "ok", bad: "nicht ok", read: "gelesen", err: "Fehler", planned: "nichts gesendet" },
    ov: { by_kind: "Nach Objektart", total: "Gesamt", rule: "über Regeln", llm: "LLM nötig / Hinweis", miss: "Objekt fehlt / manuell",
      run: "im Lauf", ok_rule: "ok über Regeln", ok_llm: "ok mit LLM", rev: "LLM: fachlich prüfen", bad: "nicht ok", skip: "nicht gesendet", calls: "LLM-Aufrufe",
      t_ok: "Test ok", t_bad: "Test Fehler", sum: "Summe", trans: "Übersetzung", deploy: "Auf Teradata", test: "Objekttest",
      click: "Auf eine Zahl klicken: Die Objekte dahinter erscheinen gruppiert nach Grund. Gruppe anklicken für die Objekte, Objekt anklicken für den Code.",
      by: "gruppiert nach", g_missing: "fehlendem Objekt", g_reason: "Grund", g_err: "Fehler", g_db: "Datenbank", g_calls: "LLM-Aufrufen und Versuchen",
      all_objs: "alle Objekte zeigen", objs: "Objekte", planned: "Nur geplant: Nichts wurde an Teradata gesendet.",
      calls_n: (n, a) => `${n} LLM-Aufrufe, ${a} Versuche auf Teradata`, none: "keine" },
    connected: "verbunden", offline: "Dienst nicht erreichbar",
    new_run: "Neuer Lauf",
    s1: "Quelle", s1_help: "Zip-Datei mit den exportierten MS-SQL-Skripten.",
    upload: "Zip hochladen …", uploading: "lade hoch …", other_path: "Anderen Pfad auf dem Server eingeben",
    path_ph: "Pfad zu Zip oder Verzeichnis auf dem Server", no_sources: "Noch keine Zip-Datei. Bitte hochladen.",
    s2: "Umfang", whole: "Ganze Quelle", some: "Nur ausgewählte Ordner",
    s2_help: "Häkchen entfernen bei Ordnern, die nicht übersetzt werden sollen, z. B. Ladeprozesse. Unterordner lassen sich danach einzeln wieder wählen.",
    files: "Dateien", loading: "lade …", all_on: "alle", all_off: "keine",
    advanced: "Erweitert: Muster (für Fachleute)",
    adv_help: "Ein Muster je Zeile. «Nur»: nur diese Dateien lesen. «Ohne»: diese weglassen. * steht für beliebige Zeichen ohne /, ** auch über Ordner hinweg. «ordner/*» = nur Dateien direkt im Ordner. Beispiel: **/3-Ladeprozesse",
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
    tabs: { gesamt: "Gesamtansicht", objekte: "Objekte", chat: "Chat", lauf: "Statements", objekttest: "Objekttest", bericht: "Bericht", fortschritt: "Fortschritt", dateien: "Dateien" },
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
    st_table: { Ok: "ok", Warnung: "ok, mit Hinweis", Manuell: "manuell" },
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
    nav_start: "New run", nav_results: "Results", nav_nl: "Delivery",
    nl_t: "Delivery: objects missing from the export",
    nl_help: "Objects for which «deliver» was chosen in the chat. The order is the priority: move with the arrows. Status and note save at once. The list lives next to the local rules (nachlieferung.json), not in the repo.",
    nl_empty: "The list is empty. Entries are added in a run's chat with «deliver».",
    nl_md: "Download as Markdown", nl_all: "show discarded too", nl_del: "Remove", nl_del_q: "Remove entry?",
    nl_cols: ["No", "Object", "Kind", "Impact", "Status", "Note", ""], nl_notiz: "Note, e.g. requested from …",
    nl_status: { offen: "open", angefragt: "requested", geliefert: "delivered", verworfen: "discarded" },
    nl_erfasst: "Added", nl_geaendert: "changed", nl_up: "up", nl_down: "down", nl_top: "to the top",
    chat_erk: "Explain (LLM)",
    cv_t: "Code", cv_show: "Show code", cv_stelle: "Site {i} of {n}", cv_obj: "in {m} objects", cv_alle: "all {n} sites →",
    cv_modes: { heute: "Today", weglassen: "Drop", nachliefern: "Deliver", ersetzen: "Replace" }, cv_vorschau: "Preview:",
    cv_ms: "MS SQL (old)", cv_td: "Teradata (new)", cv_lade: "Searching code …", cv_none: "This question has no site in the code.",
    cv_ungefaehr: "The Teradata site is approximate: found via the statements before it.", cv_nicht: "The site cannot be found in Teradata.",
    cv_leer: "No Teradata code: the object is not translated.", cv_offen: "-- call missing here (decision open): ", cv_entf: "-- dropped: ",
    cv_ersatz_leer: "‹enter the replacement in the question›", cv_leg: { rot: "dropped", gruen: "new", gelb: "affected, open", grau: "context" },
    cv_back: "← back to chat", cv_alle_db: "all databases", cv_filter: "Filter objects …", cv_more: "show {n} more",
    cv_entscheid: "Decision", cv_erledigt: "This question is already decided.", cv_kopf: "All sites: {name}", cv_anzahl: "{n} sites in {m} objects.",
    tbl_note: "The table is created like this. Not ideal, but no error and no abort.",
    why: { nopi: "NO PRIMARY INDEX is rule 3 for the primary index: no primary key and no unique index in the source. Teradata then spreads the rows over the AMPs without a key. Loading is fast; joins and key lookups need more work. Better: set a business key in maigrate.local.toml under [primary_index], e.g. \"DB.TABLE\" = [\"COLUMN\"].",
      filtered: "Teradata has no filtered indexes, so the index is left out. The table works. For a unique index Teradata does not check uniqueness; the load process has to ensure it." },
    rev_t: "Check the logic", rev_help: "Teradata only checks syntax and names. mAIgrate compared the LLM version with the rule version (columns, objects, literals, joins, filters, UNION) and asked the LLM a second time. A finding means: check by hand, not: wrong.",
    rev_ok: "no findings", rev_pill: "check",
    chat_q: "Questions from mAIgrate", chat_q_help: "Rule decisions are saved in the local rules (rules.toml); the next run knows them. Translate again starts a separate run for that object only.",
    chat_q_none: "No open questions.", chat_t: "Ask mAIgrate", chat_empty: "No messages yet. Examples: «status», «Why was MG_DB.V not deployed?», «Translate MG_DB.V again, with LEFT JOIN instead of INNER JOIN».",
    chat_ph: "Question or task …", chat_send: "Send", chat_think: "mAIgrate is thinking …", chat_do: "Run",
    chat_help: "The LLM sees status, object names and error messages, no table contents. Proposals only run when you click.",
    chat_nollm: "No LLM configured: only «status» and the questions work.",
    chat_in: { note: "Reason (optional)", sql: "Replacement expression", target: "Replacement object", hinweis: "Note for the LLM (optional)" },
    chat_need: "Please fill in the field first.", chat_who: { benutzer: "You", maigrate: "mAIgrate", entscheid: "Decision" },
    chat_open: "Open run", gezielt: "targeted",
    act: { neu_uebersetzen: "translate again", regel_call: "rule for call", regel_missing: "rule for missing object" },
    live_t: "Now", live_idle: "Waiting for the next object …", done_t: "Finished objects", newest: "newest first",
    click_obj: "Click an object: reasons, MS SQL and Teradata side by side.", no_obj: "The report has no code for this object yet.",
    lineage: "Database order (lineage, source before target)", phase_c: "Section", st_err: "error",
    active_t: "Running and queued runs", no_active: "Nothing is running.", recent: "Recently finished", to_results: "See all results",
    grp: { all: "All", deploy: "Deployed to Teradata", check: "Checked", test: "Object test", translate: "Translated only", plan: "Planned only" },
    line: { views: "views", procs: "procs", rule: "by rules", ok: "ok", bad: "not ok", read: "read", err: "errors", planned: "nothing sent" },
    ov: { by_kind: "By object kind", total: "Total", rule: "by rules", llm: "needs LLM / note", miss: "object missing / manual",
      run: "in run", ok_rule: "ok by rules", ok_llm: "ok with LLM", rev: "LLM: check logic", bad: "not ok", skip: "not sent", calls: "LLM calls",
      t_ok: "test ok", t_bad: "test errors", sum: "Total", trans: "Translation", deploy: "On Teradata", test: "Object test",
      click: "Click a number: the objects behind it appear grouped by reason. Click a group for its objects, an object for its code.",
      by: "grouped by", g_missing: "missing object", g_reason: "reason", g_err: "error", g_db: "database", g_calls: "LLM calls and tries",
      all_objs: "show all objects", objs: "objects", planned: "Planned only: nothing was sent to Teradata.",
      calls_n: (n, a) => `${n} LLM calls, ${a} tries on Teradata`, none: "none" },
    connected: "connected", offline: "Service not reachable",
    new_run: "New run",
    s1: "Source", s1_help: "Zip file with the exported MS SQL scripts.",
    upload: "Upload zip …", uploading: "uploading …", other_path: "Enter another path on the server",
    path_ph: "Path to zip or folder on the server", no_sources: "No zip file yet. Please upload one.",
    s2: "Scope", whole: "Whole source", some: "Selected folders only",
    s2_help: "Untick folders that should not be translated, e.g. load processes. Subfolders can then be ticked again one by one.",
    files: "files", loading: "loading …", all_on: "all", all_off: "none",
    advanced: "Advanced: patterns (for experts)",
    adv_help: "One pattern per line. “Only”: read only these files. “Without”: leave these out. * matches any characters except /, ** across folders. “folder/*” = only files directly in the folder. Example: **/3-Ladeprozesse",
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
    tabs: { gesamt: "Overview", objekte: "Objects", chat: "Chat", lauf: "Statements", objekttest: "Object test", bericht: "Report", fortschritt: "Progress", dateien: "Files" },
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
    st_table: { Ok: "ok", Warnung: "ok, with note", Manuell: "manual" },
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

let info = null, jobs = [], current = null, cache = {}, view = "start", group = "all";
let wantObjekt = new URLSearchParams(location.hash.slice(1)).get("objekt");
const form = { quelle: localStorage.getItem("quelle") || "", scope: "whole", tree: [], off: new Set(), open: new Set(), kind: "translate" };

// ---------------------------------------------------------------- Rahmen

// Ansichten: «Neuer Lauf» (Formular, laufende Läufe), «Ergebnisse» (Läufe nach Art, ein Lauf im Detail), «Einstellungen»
function shell() {
  const t = T();
  $("#nav-start").textContent = t.nav_start;
  $("#nav-ergebnisse").textContent = t.nav_results;
  $("#nav-einstellungen").textContent = t.nav_settings;
  $("#nav-nachlieferung").textContent = t.nav_nl;
  $$("nav button").forEach((b) => b.classList.toggle("on", b.dataset.view === view));
  document.documentElement.lang = lang;
  if (view === "einstellungen") return renderSettings();
  if (view === "nachlieferung") return renderNachlieferung();
  if (view === "stellen") return renderStellen();
  if (view === "start") {
    if (current && current.timer) clearTimeout(current.timer);
    history.replaceState(null, "", "#");
    $("#app").innerHTML = `<div class="layout start"><section class="card" id="formcard"></section>
      <div class="side"><section class="card"><h2>${t.active_t}</h2><ul id="active" class="jobs"></ul></section>
      <section class="card"><h2>${t.recent}</h2><ul id="recent" class="jobs"></ul>
        <button class="link" id="to-res" type="button">${t.to_results} →</button></section>
      <section class="card welcome"><h2>${t.welcome_t}</h2><ol>${t.welcome.map((w) => `<li>${esc(w)}</li>`).join("")}</ol></section></div></div>`;
    $("#to-res").onclick = () => go("ergebnisse");
    renderForm();
    renderJobs();
    return;
  }
  $("#app").innerHTML = `<div class="layout"><aside><section class="card"><h2>${t.nav_results}</h2>
      <div class="chips" id="chips"></div><div id="jobs"></div></section></aside><main id="main"></main></div>`;
  renderJobs();
  const id = current ? current.id : (jobs.find((j) => j.status === "fertig") || jobs[0] || {}).id;
  if (id) openJob(id, current && current.tab); else $("#main").innerHTML = `<div class="card"><p class="muted">${t.no_runs}</p></div>`;
}

function go(v, id, tab) {
  view = v;
  if (id) current = { id, tab, events: [] };
  shell();
}

async function loadInfo() {
  try {
    info = await api("/api/info");
    $("#conn").innerHTML = `<span class="dot ok"></span>${T().connected} · ${esc(info.praefix || "")} · ${esc(info.llm || "LLM " + T().off)}`;
  } catch (e) { $("#conn").innerHTML = `<span class="dot bad"></span>${T().offline}`; }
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
      <div class="cards">${["translate", "check", "deploy", "test"].map((x) => `<label class="k-${x}"><input type="radio" name="kind" value="${x}" ${k === x ? "checked" : ""}>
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
  $("#t-none").onclick = () => { form.tree.forEach((n) => form.off.add(n.pfad)); drawTree(); };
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

// Ordnerbaum: Häkchen je Ordner. Abwählen gilt für den Ordner samt Unterordnern; einzelne
// Unterordner lassen sich danach wieder wählen. Der Ordner darüber zeigt dann «teilweise».
const parentOf = (p) => p.split("/").slice(0, -1).join("/");
const sub = (p) => form.tree.filter((n) => n.pfad === p || n.pfad.startsWith(p + "/"));
const kids = (p) => form.tree.filter((n) => parentOf(n.pfad) === p);
const allOff = (p) => sub(p).every((n) => form.off.has(n.pfad));
const mixed = (p) => { const s = sub(p); return s.some((n) => form.off.has(n.pfad)) && s.some((n) => !form.off.has(n.pfad)); };
const visible = (n) => { for (let q = parentOf(n.pfad); q; q = parentOf(q)) if (!form.open.has(q)) return false; return true; };
// Dateien direkt im Ordner (die Zahlen der API zählen Unterordner mit)
const direct = (n) => n.dateien - kids(n.pfad).reduce((a, c) => a + c.dateien, 0);

// Abgewählte Ordner als «Ohne»-Muster: ganz abgewählt → Ordner; teilweise → nur Dateien direkt darin (ordner/*)
function excludes() {
  const out = [];
  const walk = (n) => {
    if (allOff(n.pfad)) { out.push(n.pfad); return; }
    if (form.off.has(n.pfad) && direct(n) > 0) out.push(n.pfad + "/*");
    kids(n.pfad).forEach(walk);
  };
  form.tree.filter((n) => n.depth === 1).forEach(walk);
  return out;
}

function drawTree() {
  const el = $("#tree");
  if (!el) return;
  el.innerHTML = form.tree.filter(visible).map((n) => {
    const k = kids(n.pfad).length > 0;
    const name = n.pfad.split("/").pop();
    return `<div class="n ${allOff(n.pfad) ? "off" : ""}" style="padding-left:${(n.depth - 1) * 16}px">
      <button class="tg" data-t="${esc(n.pfad)}" type="button">${k ? (form.open.has(n.pfad) ? "▾" : "▸") : ""}</button>
      <input type="checkbox" data-c="${esc(n.pfad)}" ${form.off.has(n.pfad) ? "" : "checked"}>
      <span class="nm">${esc(name)}</span><span class="cnt">${n.dateien} ${T().files}</span></div>`;
  }).join("");
  $$("#tree [data-c]").forEach((c) => { c.indeterminate = mixed(c.dataset.c); });
  $$("#tree [data-t]").forEach((b) => b.onclick = () => { const p = b.dataset.t; form.open.has(p) ? form.open.delete(p) : form.open.add(p); drawTree(); });
  $$("#tree [data-c]").forEach((c) => c.onchange = () => {
    // Ordner samt Unterordnern an- oder abwählen
    sub(c.dataset.c).forEach((n) => (c.checked ? form.off.delete(n.pfad) : form.off.add(n.pfad)));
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
    if (top.length && top.every((n) => allOff(n.pfad))) { $("#form-msg").textContent = t.none_selected; return; }
    ohne.push(...excludes());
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
    go("ergebnisse", r.id, "fortschritt");
  } catch (e) { $("#form-msg").textContent = e.message; }
}

// ---------------------------------------------------------------- Liste der Läufe

async function loadJobs() {
  try { jobs = await api("/api/jobs"); } catch (e) { return; }
  renderJobs();
}

// Gruppe eines Laufs: Was ist wirklich bis Teradata gekommen?
const groupOf = (j) => {
  const k = j.request.kind;
  if (k === "deploy") return j.request.deploy.dry_run ? "plan" : "deploy";
  return k;
};
const GROUPS = ["deploy", "check", "test", "translate", "plan"];

// Eine Zeile Ergebnis je Lauf
function resultLine(j) {
  const l = T().line, z = j.zusammenfassung || {};
  if (j.status !== "fertig") return "";
  const u = z["übersetzung"];
  if (groupOf(j) === "plan") return l.planned;
  if (z.lauf) {
    const r = z.lauf, p = [];
    if (r.views) p.push(`${r.views_ok}/${r.views} ${l.views} ${l.ok}`);
    if (r.procs) p.push(`${r.procs_ok}/${r.procs} ${l.procs} ${l.ok}`);
    if (!p.length) p.push(`${r.ok} ${l.ok}`);
    if (r.fehler) p.push(`<span class="bad">${r.fehler} ${l.bad}</span>`);
    return p.join(" · ");
  }
  if (z.test) return `${z.test.gelesen} ${l.read} · <span class="${z.test.fehler ? "bad" : "st-Ok"}">${z.test.fehler} ${l.err}</span>`;
  if (u) return `${u.views.regel}/${u.views.gesamt} ${l.views} · ${u.procedures.regel}/${u.procedures.gesamt} ${l.procs} ${l.rule}`;
  return "";
}

function jobItem(j) {
  const t = T();
  const q = j.request.quelle.split("/").filter(Boolean).pop();
  const scope = j.request.nur.length || j.request.ohne.length ? " · " + (lang === "de" ? "Teil" : "part") : "";
  const res = resultLine(j);
  return `<li data-id="${j.id}" class="k-${groupOf(j)} ${current && current.id === j.id && view === "ergebnisse" ? "sel" : ""}">
    <div class="t"><b>#${j.id} ${t["k_" + j.request.kind] || esc(j.request.kind)}</b>
    <span class="badge s-${esc(j.status)}">${esc(t.status[j.status] || j.status)}${j.position != null ? " (" + (j.position + 1) + ")" : ""}</span></div>
    ${res ? `<div class="r">${res}</div>` : ""}
    <div class="q" title="${esc(j.request.quelle)}">${esc(q)}${scope} · ${esc(zeit(j.erstellt))} · ${esc(dauer(j.gestartet, j.beendet))}</div></li>`;
}

function renderJobs() {
  const t = T();
  const wire = (el) => $$("li[data-id]", el).forEach((li) => li.onclick = () => {
    const id = Number(li.dataset.id);
    if (view === "ergebnisse") openJob(id); else go("ergebnisse", id);
  });
  if (view === "start") {
    const act = jobs.filter((j) => j.status === "läuft" || j.status === "wartet");
    const a = $("#active"), r = $("#recent");
    if (!a) return;
    a.innerHTML = act.map(jobItem).join("") || `<li class="muted">${t.no_active}</li>`;
    r.innerHTML = jobs.filter((j) => !act.includes(j)).slice(0, 5).map(jobItem).join("") || `<li class="muted">${t.no_runs}</li>`;
    wire(a); wire(r);
    return;
  }
  const el = $("#jobs");
  if (!el) return;
  const n = (g) => jobs.filter((j) => g === "all" || groupOf(j) === g).length;
  $("#chips").innerHTML = ["all", ...GROUPS].filter((g) => g === "all" || n(g))
    .map((g) => `<button class="${group === g ? "on" : ""}" data-g="${g}" type="button">${t.grp[g]} <small>${n(g)}</small></button>`).join("");
  $$("#chips button").forEach((b) => b.onclick = () => { group = b.dataset.g; renderJobs(); });
  const list = (g) => jobs.filter((j) => groupOf(j) === g);
  const gs = group === "all" ? GROUPS : [group];
  el.innerHTML = gs.filter((g) => list(g).length).map((g) => `<h4 class="grp-h g-${g}">${t.grp[g]}</h4><ul class="jobs">${list(g).map(jobItem).join("")}</ul>`).join("")
    || `<p class="muted">${t.no_runs}</p>`;
  wire(el);
}

// ---------------------------------------------------------------- Ein Lauf

const TABS = ["gesamt", "objekte", "chat", "lauf", "objekttest", "bericht", "fortschritt", "dateien"];
const tabsFor = (j) => TABS.filter((k) => (k !== "lauf" || ["deploy", "check"].includes(j.request.kind)) && (k !== "objekttest" || j.request.kind === "test"));

async function openJob(id, tab) {
  if (current && current.timer) clearTimeout(current.timer);
  current = { id, events: [], tab, job: null };
  cache = {};
  $$("#jobs li").forEach((li) => li.classList.toggle("sel", Number(li.dataset.id) === id));
  $("#main").innerHTML = `<div class="card"><div id="jobhead"></div><div class="tabs" id="tabs"></div><div id="tab"></div></div>`;
  await poll();
  if (!current.job) return;
  const running = current.job.status === "läuft" || current.job.status === "wartet";
  const ok = tabsFor(current.job);
  if (!current.tab || !ok.includes(current.tab)) current.tab = running ? "fortschritt" : "gesamt";
  $("#tabs").innerHTML = ok.map((k) => `<button data-tab="${k}">${T().tabs[k]}</button>`).join("");
  $$("#tabs button").forEach((b) => b.onclick = () => showTab(b.dataset.tab));
  showTab(current.tab);
}

async function poll() {
  if (!current) return;
  const id = current.id;
  let j;
  try { j = await api(`/api/jobs/${id}?from=${current.events.length}`); } catch (e) { return; }
  if (!current || current.id !== id || view !== "ergebnisse") return;
  current.events.push(...j.events);
  const was = current.job && (current.job.status === "läuft" || current.job.status === "wartet");
  current.job = j;
  renderHead();
  if (current.tab === "fortschritt") renderProgress();
  const running = j.status === "läuft" || j.status === "wartet";
  if (was && !running) { cache = {}; loadJobs(); openJob(id, "gesamt"); return; }
  if (running) current.timer = setTimeout(poll, 1000);
}

function renderHead() {
  const t = T(), j = current.job, r = j.request;
  const opts = [];
  if (r.nur.length) opts.push(t.only + " " + r.nur.join(", "));
  const short = (l) => (l.length > 3 ? `${l.length} ${lang === "de" ? "Ordner/Muster" : "folders/patterns"}` : l.map((x) => x.split("/").slice(-2).join("/")).join(", "));
  if (r.ohne.length) opts.push(t.without + " " + short(r.ohne));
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
  if (r.objekte && r.objekte.length) opts.push(`${t.gezielt}: ${r.objekte.join(", ")}${r.hinweis ? ` («${r.hinweis}»)` : ""}`);
  $("#jobhead").className = "jobhead k-" + groupOf(j);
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
  $$("#tabs button").forEach((b) => b.classList.toggle("on", b.dataset.tab === k));
  ({ gesamt: renderOverall, objekte: renderObjects, lauf: renderRun, objekttest: renderTest, bericht: renderReport,
     fortschritt: renderProgress, dateien: renderFiles, chat: renderChat })[k]();
}

// Fortschritt: Abschnitte mit Balken, aktuelles Objekt, fertige Objekte (anklickbar), Meldungen
function renderProgress() {
  const t = T();
  const phases = [], log = [], done = [];
  let now = null, lastInfo = "";
  for (const e of current.events) {
    if (e.event === "phase") { phases.push({ name: e.name, total: e.total, done: 0, bad: 0 }); if (e.total) log.push(`${e.name}: ${e.total}`); now = null; }
    else if (e.event === "done") {
      const p = phases[phases.length - 1];
      if (p) { p.done = e.index; if (!e.ok) p.bad++; }
      done.push(e);
      if (now && now.object === e.object) now = null;
      if (!e.ok || (p && p.total <= 50)) {
        const st = e.ok ? "ok" : e.skipped ? t.kp.skipped : "FEHLER";
        log.push(`  [${e.index}/${e.total}] ${e.object} ${st}${e.detail ? ": " + e.detail : ""}`);
      }
    } else if (e.event === "working") { now = e; log.push(`  … ${e.object}: ${e.what}`); }
    else if (e.event === "info") { log.push(e.text); lastInfo = e.text; }
  }
  const el = $("#tab");
  if (!el || current.tab !== "fortschritt") return;
  if (!$("#prog")) el.innerHTML = `<div id="prog"></div><div id="detail"></div>`;
  const running = current.job.status === "läuft";
  const last = phases[phases.length - 1];
  const live = running ? `<div class="live"><span class="pulse"></span><div><div class="muted">${t.live_t}${last ? " · " + esc(last.name) + (last.total ? ` ${last.done}/${last.total}` : "") : ""}</div>
      ${now ? `<button class="link big" data-o="${esc(now.object)}" type="button">${esc(now.object)}</button> <span class="muted">${esc(now.what)}</span>` : `<span class="muted">${esc(lastInfo || t.live_idle)}</span>`}</div></div>` : "";
  const bars = phases.filter((p) => p.total).map((p) => {
    const okw = p.total ? 100 * (p.done - p.bad) / p.total : 0, badw = p.total ? 100 * p.bad / p.total : 0;
    return `<div class="phase"><div class="t">${esc(p.name)}
      <span class="muted">${p.done}/${p.total}${p.bad ? ` · <span class="bad">${p.bad} ${t.kp.notok}</span>` : ""}</span></div>
      <div class="bar"><div class="b-ok" style="width:${okw}%"></div><div class="b-bad" style="width:${badw}%"></div></div></div>`;
  }).join("") || (running ? "" : `<p class="muted">${current.job.status === "wartet" ? t.waiting : t.no_phases}</p>`);
  const rows = done.slice(-300).reverse();
  const list = rows.length ? `<h3>${t.done_t} <small class="muted">${done.length} · ${t.newest}</small></h3><div class="help">${t.click_obj}</div>
    <div class="scroll short"><table><thead><tr><th>${t.phase_c}</th><th>${t.col.object}</th><th>${t.col.state}</th><th>${t.col.reason}</th></tr></thead><tbody>
    ${rows.map((e) => `<tr class="click" data-o="${esc(e.object)}"><td class="muted">${esc(e.phase)}</td><td>${esc(e.object)}</td>
      <td>${e.ok ? `<span class="pill ok">ok</span>` : e.skipped ? `<span class="pill skip">${t.kp.skipped}</span>` : `<span class="pill bad">${t.st_err}</span>`}</td>
      <td class="muted">${esc(e.detail || "")}</td></tr>`).join("")}</tbody></table></div>` : "";
  // Scroll-Stand der Liste und offene Meldungen behalten (die Anzeige wird jede Sekunde neu gebaut)
  const sc = $("#prog .scroll"), top = sc ? sc.scrollTop : 0, det = $("#prog details");
  const openLog = det ? det.open : !running;
  $("#prog").innerHTML = live + bars + list
    + `<details ${openLog ? "open" : ""}><summary>${t.messages}</summary><div class="log">${esc(log.slice(-400).join("\n")) || "–"}</div></details>`;
  const l = $("#prog .log"); if (l) l.scrollTop = l.scrollHeight;
  const sc2 = $("#prog .scroll"); if (sc2) sc2.scrollTop = top;
  $$("#prog [data-o]").forEach((x) => x.onclick = () => showObject(x.dataset.o));
}

// Chat zum Lauf (C1, C2): Rückfragen mit Antworten, freie Fragen, Vorschläge als Knöpfe
const actLabel = (a) => {
  const t = T();
  if (a.art === "neu_uebersetzen") return `${t.act.neu_uebersetzen}: ${(a.objekte || []).join(", ")}${a.hinweis ? ` («${a.hinweis}»)` : ""}`;
  if (a.art === "regel_call") return `${t.act.regel_call} ${a.name}: ${a.action}${a.note ? ` (${a.note})` : ""}`;
  if (a.art === "regel_missing") return `${t.act.regel_missing} ${a.name}: ${a.sql || a.target || a.note || ""}`;
  return a.art;
};

async function renderChat(thinking) {
  const t = T(), el = $("#tab");
  if (!el.querySelector(".chat")) el.innerHTML = `<p class="muted">${t.loading}</p>`;
  let d;
  try { d = await api(`/api/jobs/${current.id}/chat`); } catch (e) { el.innerHTML = `<p class="bad">${esc(e.message)}</p>`; return; }
  if (current.tab !== "chat") return;
  if (!d.fragen.some((q) => q.id === chatCode.sel)) { const f = d.fragen.find(hatCode); chatCode.sel = f ? f.id : null; chatCode.pos = 0; chatCode.mode = "heute"; }
  const qs = d.fragen.map((q, i) => q.id !== chatCode.sel ? `<div class="q q-${esc(q.art)} zu" data-sel="${i}"><b>${esc(q.titel)}</b>${hatCode(q) ? ` <small class="muted">· ${t.cv_show}</small>` : ""}</div>`
    : `<div class="q q-${esc(q.art)} sel"><b>${esc(q.titel)}</b><p class="qtext">${esc(q.text)}</p><div class="qopts">
      ${d.llm && q.erklaeren ? `<div class="qopt"><button type="button" class="btn2" data-erk="${i}">${t.chat_erk}</button></div>` : ""}
      ${q.optionen.map((o, k) => `<div class="qopt">${o.eingabe ? `<input data-in="${i}-${k}" placeholder="${esc(o.eingabe_label || t.chat_in[o.eingabe] || "")}">` : ""}
        <button type="button" data-q="${i}" data-o="${k}">${esc(o.label)}</button></div>`).join("")}</div></div>`).join("");
  const msgs = d.verlauf.map((m, i) => `<div class="cmsg m-${esc(m.rolle)}"><div class="who">${esc(m.rolle === "benutzer" && m.name ? m.name : t.chat_who[m.rolle] || m.rolle)} <small class="muted">${zeit(m.zeit)}</small></div>
      <div class="txt">${esc(m.text)}</div>
      ${(m.aktionen || []).map((a, k) => `<button type="button" class="act" data-m="${i}" data-a="${k}">${t.chat_do}: ${esc(actLabel(a))}</button>`).join("")}
      ${m.lauf ? `<button type="button" class="link" data-lauf="${m.lauf}">${t.chat_open} #${m.lauf}</button>` : ""}</div>`).join("");
  const selQ = d.fragen.find((q) => q.id === chatCode.sel && hatCode(q));
  el.innerHTML = `<div class="chat ${selQ ? "mit-code" : ""}"><div class="qs"><h3>${t.chat_q} <small class="muted">${d.fragen.length}</small></h3><div class="help">${t.chat_q_help}</div>
      ${qs || `<p class="muted">${t.chat_q_none}</p>`}</div>
    ${selQ ? `<div class="code"></div>` : ""}
    <div class="conv"><h3>${t.chat_t}</h3><div class="msgs">${msgs || `<p class="muted">${esc(t.chat_empty)}</p>`}${thinking ? `<div class="cmsg m-maigrate"><span class="pulse"></span> ${t.chat_think}</div>` : ""}</div>
      <form id="chatf"><input id="chatin" placeholder="${t.chat_ph}" autocomplete="off" ${thinking ? "disabled" : ""}><button ${thinking ? "disabled" : ""}>${t.chat_send}</button></form>
      <div class="help">${d.llm ? t.chat_help : t.chat_nollm}</div><p id="chatmsg"></p></div></div>`;
  const box = $(".chat .msgs"); if (box) box.scrollTop = box.scrollHeight;
  $$(".chat [data-sel]").forEach((b) => b.onclick = () => { chatCode.sel = d.fragen[Number(b.dataset.sel)].id; chatCode.pos = 0; chatCode.mode = "heute"; renderChat(); });
  if (selQ) {
    const qi = d.fragen.indexOf(selQ);
    const ersatzVon = () => { const k = selQ.optionen.findIndex((o) => o.eingabe === "sql" || o.eingabe === "target"); const i = k < 0 ? null : $(`.chat [data-in="${qi}-${k}"]`); return i ? i.value.trim() : ""; };
    codeSpalte(selQ, ersatzVon).then((draw) => {
      $$(`.chat [data-in^="${qi}-"]`).forEach((i) => i.oninput = () => { if (draw && chatCode.mode === "ersetzen") draw(); });
    });
  }
  const run = async (aktion, frage) => {
    try {
      const r = await api(`/api/jobs/${current.id}/chat/aktion`, { method: "POST", body: JSON.stringify({ aktion, frage }) });
      if (r.lauf) loadJobs();
      renderChat();
    } catch (e) { $("#chatmsg").innerHTML = `<span class="bad">${esc(e.message)}</span>`; }
  };
  $$(".chat [data-q]").forEach((b) => b.onclick = () => {
    const q = d.fragen[Number(b.dataset.q)], o = q.optionen[Number(b.dataset.o)];
    const a = Object.assign({}, o.aktion);
    if (o.eingabe) {
      const v = $(`.chat [data-in="${b.dataset.q}-${b.dataset.o}"]`).value.trim();
      if (!v && (o.eingabe === "sql" || o.eingabe === "target")) { $("#chatmsg").innerHTML = `<span class="bad">${t.chat_need}</span>`; return; }
      if (v) a[o.eingabe] = v;
    }
    run(a, q.id);
  });
  $$(".chat .act").forEach((b) => b.onclick = () => run(d.verlauf[Number(b.dataset.m)].aktionen[Number(b.dataset.a)], null));
  $$(".chat [data-lauf]").forEach((b) => b.onclick = () => { location.hash = `#lauf=${b.dataset.lauf}`; go("ergebnisse", Number(b.dataset.lauf)); });
  const sendText = async (text) => {
    renderChat(true);
    try { await api(`/api/jobs/${current.id}/chat`, { method: "POST", body: JSON.stringify({ text }) }); }
    catch (e) { /* Fehler steht im Verlauf oder unten */ }
    if (current.tab === "chat") renderChat();
  };
  $$(".chat [data-erk]").forEach((b) => b.onclick = () => sendText(d.fragen[Number(b.dataset.erk)].erklaeren));
  $("#chatf").onsubmit = async (ev) => {
    ev.preventDefault();
    const text = $("#chatin").value.trim();
    if (!text) return;
    renderChat(true);
    try { await api(`/api/jobs/${current.id}/chat`, { method: "POST", body: JSON.stringify({ text }) }); }
    catch (e) { /* Fehler steht im Verlauf oder unten */ }
    if (current.tab === "chat") renderChat();
  };
  if (!thinking) { const i = $("#chatin"); if (i) i.focus(); }
}

// Code zu Rückfragen (U9, U16): MS SQL neben Teradata, farbig, mit Vorschau je Antwort.
// B: dritte Spalte im Chat (eine Stelle, ‹ › blättert). C: eigene Ansicht mit allen Stellen.
const stCache = {};
const chatCode = { sel: null, pos: 0, mode: "heute" };
const hatCode = (q) => q.art === "aufruf" || q.art === "fehlt";
const fmt = (s, o) => s.replace(/\{(\w+)\}/g, (m, k) => (k in o ? o[k] : m));

async function stellenLaden(job, q) {
  const k = `${job}|${q.art}|${q.name}`;
  if (!stCache[k]) stCache[k] = api(`/api/jobs/${job}/stellen?art=${encodeURIComponent(q.art)}&name=${encodeURIComponent(q.name)}`).catch((e) => { delete stCache[k]; throw e; });
  return stCache[k];
}

// Aufruf einer Function durch den Ersatz-Ausdruck ersetzen ({1}, {2} = Argumente)
function ersetzeFunc(line, name, expr) {
  const m = new RegExp(`([\\w$#]+\\.)*${name.replace(/[$#]/g, "\\$&")}\\s*\\(`, "i").exec(line);
  if (!m) return null;
  let i = m.index + m[0].length, depth = 1, q = false, cur = "", args = [];
  for (; i < line.length && depth > 0; i++) {
    const c = line[i];
    if (c === "'") q = !q;
    if (!q && c === "(") depth++;
    if (!q && c === ")") { depth--; if (depth === 0) break; }
    if (!q && depth === 1 && c === ",") { args.push(cur.trim()); cur = ""; continue; }
    cur += c;
  }
  if (cur.trim()) args.push(cur.trim());
  const neu = expr.replace(/\{(\d+)\}/g, (x, k) => args[k - 1] ?? x);
  return line.slice(0, m.index) + neu + line.slice(i + 1);
}
function ersetzeObj(line, name, ziel) {
  const re = new RegExp(`([\\w$#]+\\.)*${name.replace(/[$#]/g, "\\$&")}\\b`, "i");
  return re.test(line) ? line.replace(re, ziel) : null;
}

const MODES = (q) => q.art === "aufruf" ? ["heute", "weglassen", "nachliefern"] : ["heute", "ersetzen", "nachliefern"];

// Zwei Spalten: Quelle und Ziel einer Stelle. mode: heute | weglassen | nachliefern | ersetzen
function diffHtml(st, q, mode, ersatz) {
  const t = T(), short = (q.name || "").split(".").pop();
  const row = (n, text, cls) => `<tr class="${cls || ""}"><td class="ln">${n}</td><td class="lc">${esc(text) || " "}</td></tr>`;
  const qm = st.quelle.mark, srcCls = mode === "weglassen" ? "c-rot" : "c-gelb";
  const src = st.quelle.zeilen.map((l, i) => row(st.quelle.start + i, l, i >= qm[0] && i <= qm[1] ? srcCls : "")).join("");
  const stmt = st.quelle.zeilen.slice(qm[0], qm[1] + 1).map((x) => x.trim()).join(" ");
  const z = st.ziel, rows = [];
  let hinweis = "";
  const func = q.objektart === "Function";
  z.zeilen.forEach((l, i) => {
    const n = z.start + i;
    if (z.mark && i >= z.mark[0] && i <= z.mark[1]) {
      if (mode === "heute") rows.push(row(n, l, "c-gelb"));
      else if (mode === "weglassen") rows.push(row(n, l, "c-rot c-weg"));
      else if (mode === "nachliefern") rows.push(row(n, l, "c-gruen"));
      else {
        const neu = ersatz ? (func ? ersetzeFunc(l, short, ersatz) : ersetzeObj(l, short, ersatz)) : null;
        rows.push(row(n, l, "c-rot c-weg"));
        rows.push(row("", neu ?? (ersatz ? l : t.cv_ersatz_leer), "c-gruen"));
      }
    } else rows.push(row(n, l, ""));
    if (z.anker === i) {
      if (mode === "heute") rows.push(row("", t.cv_offen + stmt, "c-gelb c-virt"));
      else if (mode === "weglassen") rows.push(row("", t.cv_entf + stmt, "c-rot c-weg c-virt"));
      else if (mode === "nachliefern" && st.call) rows.push(row("", "  " + st.call, "c-gruen"));
    }
  });
  if (!z.zeilen.length) hinweis = t.cv_leer;
  else if (!st.genau && z.anker == null) hinweis = t.cv_nicht;
  else if (!st.genau) hinweis = t.cv_ungefaehr;
  return `<div class="diff"><div class="dside"><div class="dh">${t.cv_ms} <small class="muted">${esc(st.objekt)} · ${esc(st.typ)}</small></div>
      <div class="dcode"><table class="code-t">${src}</table></div></div>
    <div class="dside"><div class="dh">${t.cv_td}</div><div class="dcode"><table class="code-t">${rows.join("")}</table></div>
      ${hinweis ? `<div class="help">${hinweis}</div>` : ""}</div></div>`;
}

const legende = () => { const l = T().cv_leg; return `<span class="leg"><i class="c-rot"></i>${l.rot} <i class="c-gruen"></i>${l.gruen} <i class="c-gelb"></i>${l.gelb} <i class="c-grau"></i>${l.grau}</span>`; };
const modeBtns = (q, mode) => `<span class="modes">${T().cv_vorschau} ${MODES(q).map((m) => `<button type="button" class="btn2 ${m === mode ? "on" : ""}" data-mode="${m}">${T().cv_modes[m]}</button>`).join("")}</span>`;

// B: Code-Spalte im Chat
async function codeSpalte(q, ersatzVon) {
  const t = T(), box = $(".chat .code");
  if (!box) return;
  if (!q) { box.innerHTML = ""; return; }
  box.innerHTML = `<h3>${t.cv_t}: ${esc(q.name)}</h3><p class="muted">${t.cv_lade}</p>`;
  let d;
  try { d = await stellenLaden(current.id, q); } catch (e) { box.innerHTML = `<h3>${t.cv_t}</h3><p class="bad">${esc(e.message)}</p>`; return; }
  if (chatCode.sel !== q.id) return;
  const draw = () => {
    if (!d.stellen.length) { box.innerHTML = `<h3>${t.cv_t}: ${esc(q.name)}</h3><p class="muted">${t.cv_none}</p>`; return; }
    const i = Math.min(chatCode.pos, d.stellen.length - 1), st = d.stellen[i];
    box.innerHTML = `<h3>${t.cv_t}: ${esc(q.name)}</h3>
      <div class="cv-nav"><button type="button" class="btn2" data-nav="-1" ${i ? "" : "disabled"}>‹</button>
        <span>${fmt(t.cv_stelle, { i: i + 1, n: d.gesamt })} <small class="muted">${fmt(t.cv_obj, { m: d.objekte })}</small></span>
        <button type="button" class="btn2" data-nav="1" ${i < d.stellen.length - 1 ? "" : "disabled"}>›</button>
        <button type="button" class="link" id="cv-alle">${fmt(t.cv_alle, { n: d.gesamt })}</button></div>
      <div class="cv-bar">${modeBtns(q, chatCode.mode)} ${legende()}</div>
      ${diffHtml(st, q, chatCode.mode, ersatzVon())}`;
    $$(".chat .code [data-nav]").forEach((b) => b.onclick = () => { chatCode.pos = i + Number(b.dataset.nav); draw(); });
    $$(".chat .code [data-mode]").forEach((b) => b.onclick = () => { chatCode.mode = b.dataset.mode; draw(); });
    $("#cv-alle").onclick = () => { stellenView = { job: current.id, art: q.art, name: q.name }; go("stellen"); };
  };
  draw();
  return draw;
}

// C: alle Stellen einer Rückfrage, mit Filter und Entscheid
let stellenView = null;
async function renderStellen() {
  const t = T(), sv = stellenView;
  if (!sv) return go("ergebnisse");
  history.replaceState(null, "", `#stellen=${sv.job}&art=${encodeURIComponent(sv.art)}&name=${encodeURIComponent(sv.name)}`);
  $("#app").innerHTML = `<div class="card stv"><button type="button" class="link" id="stv-back">${t.cv_back}</button>
    <h2>${esc(fmt(t.cv_kopf, { name: sv.name }))}</h2><p class="muted">${t.cv_lade}</p></div>`;
  $("#stv-back").onclick = () => go("ergebnisse", sv.job, "chat");
  let d, c;
  try { [d, c] = await Promise.all([stellenLaden(sv.job, sv), api(`/api/jobs/${sv.job}/chat`)]); }
  catch (e) { $(".stv p").outerHTML = `<p class="bad">${esc(e.message)}</p>`; return; }
  const q = c.fragen.find((x) => x.art === sv.art && x.name === sv.name) || { art: sv.art, name: sv.name, optionen: [] };
  let mode = "heute", db = "", filt = "", shown = 50;
  const card = $(".stv");
  const opts = q.optionen.map((o, k) => `<div class="qopt">${o.eingabe ? `<input data-in="${k}" placeholder="${esc(o.eingabe_label || t.chat_in[o.eingabe] || "")}">` : ""}
      <button type="button" data-o="${k}">${esc(o.label)}</button></div>`).join("");
  card.innerHTML = `<button type="button" class="link" id="stv-back">${t.cv_back}</button>
    <h2>${esc(fmt(t.cv_kopf, { name: sv.name }))}</h2>
    <p>${fmt(t.cv_anzahl, { n: d.gesamt, m: d.objekte })}</p>
    ${q.titel ? `<div class="stv-ent"><b>${t.cv_entscheid}:</b> ${esc(q.titel)}<div class="qopts">${opts}</div></div>` : `<p class="muted">${t.cv_erledigt}</p>`}
    <p id="stvmsg"></p>
    <div class="cv-bar"><select id="stv-db"><option value="">${t.cv_alle_db}</option>${d.datenbanken.map((x) => `<option>${esc(x)}</option>`).join("")}</select>
      <input id="stv-f" placeholder="${t.cv_filter}"> ${modeBtns(q, mode)} ${legende()}</div>
    <div id="stv-list"></div>`;
  $("#stv-back").onclick = () => go("ergebnisse", sv.job, "chat");
  const ersatz = () => { const i = $$(".stv [data-in]").find((x) => q.optionen[Number(x.dataset.in)].eingabe !== "note"); return i ? i.value.trim() : ""; };
  const list = () => {
    const sel = d.stellen.filter((st) => (!db || st.db === db) && (!filt || st.objekt.toLowerCase().includes(filt)));
    $("#stv-list").innerHTML = sel.slice(0, shown).map((st) => `<div class="stv-st">${diffHtml(st, q, mode, ersatz())}</div>`).join("")
      + (sel.length > shown ? `<button type="button" class="btn2" id="stv-more">${fmt(t.cv_more, { n: Math.min(50, sel.length - shown) })}</button>` : "");
    const m = $("#stv-more"); if (m) m.onclick = () => { shown += 50; list(); };
  };
  $("#stv-db").onchange = (e) => { db = e.target.value; shown = 50; list(); };
  $("#stv-f").oninput = (e) => { filt = e.target.value.trim().toLowerCase(); shown = 50; list(); };
  $$(".stv [data-mode]").forEach((b) => b.onclick = () => { mode = b.dataset.mode; $$(".stv [data-mode]").forEach((x) => x.classList.toggle("on", x === b)); list(); });
  $$(".stv [data-in]").forEach((i) => i.oninput = () => { if (mode === "ersetzen") list(); });
  $$(".stv [data-o]").forEach((b) => b.onclick = async () => {
    const o = q.optionen[Number(b.dataset.o)], a = Object.assign({}, o.aktion);
    if (o.eingabe) {
      const v = $(`.stv [data-in="${b.dataset.o}"]`).value.trim();
      if (!v && (o.eingabe === "sql" || o.eingabe === "target")) { $("#stvmsg").innerHTML = `<span class="bad">${t.chat_need}</span>`; return; }
      if (v) a[o.eingabe] = v;
    }
    try { await api(`/api/jobs/${sv.job}/chat/aktion`, { method: "POST", body: JSON.stringify({ aktion: a, frage: q.id }) }); go("ergebnisse", sv.job, "chat"); }
    catch (e) { $("#stvmsg").innerHTML = `<span class="bad">${esc(e.message)}</span>`; }
  });
  list();
}

// Nachliefer-Liste (U9, U16): priorisierbar, mit Status und Notiz
let nlAlle = false;
async function renderNachlieferung() {
  const t = T();
  history.replaceState(null, "", "#nachlieferung");
  $("#app").innerHTML = `<div class="card nl"><h2>${t.nl_t}</h2><div class="help">${t.nl_help}</div><p class="muted">${t.loading}</p></div>`;
  let d;
  try { d = await api("/api/nachlieferung"); } catch (e) { $(".nl p").outerHTML = `<p class="bad">${esc(e.message)}</p>`; return; }
  draw(d.eintraege);
  function draw(list) {
    const rows = list.map((e, i) => ({ e, i })).filter(({ e }) => nlAlle || e.status !== "verworfen");
    const body = rows.map(({ e, i }, nr) => `<tr class="st-${esc(e.status)}">
        <td class="num">${nr + 1}</td>
        <td><button type="button" class="link nl-open" data-i="${i}">${esc(e.name)}</button></td>
        <td>${esc(e.art)}</td><td>${esc(e.wirkung)}</td>
        <td><select data-st="${i}">${d.status.map((s) => `<option value="${s}" ${s === e.status ? "selected" : ""}>${t.nl_status[s] || s}</option>`).join("")}</select></td>
        <td><input data-no="${i}" value="${esc(e.notiz)}" placeholder="${t.nl_notiz}"></td>
        <td class="nl-btn"><button type="button" title="${t.nl_top}" data-mv="${i}" data-to="0">⤒</button>
          <button type="button" title="${t.nl_up}" data-mv="${i}" data-to="${Math.max(0, i - 1)}">↑</button>
          <button type="button" title="${t.nl_down}" data-mv="${i}" data-to="${i + 1}">↓</button>
          <button type="button" title="${t.nl_del}" data-del="${i}">✕</button></td></tr>
      <tr class="nl-det" data-det="${i}" hidden><td></td><td colspan="6"><div class="muted">${t.nl_erfasst}: ${esc(e.erfasst)}${e.geaendert ? ` · ${t.nl_geaendert}: ${esc(e.geaendert)}` : ""}</div><pre>${esc(e.beschreibung)}</pre></td></tr>`).join("");
    $(".nl").innerHTML = `<h2>${t.nl_t}</h2><div class="help">${t.nl_help}</div>
      <div class="row" style="gap:14px;margin:8px 0"><button type="button" class="btn2" id="nl-md">${t.nl_md}</button>
        <label><input type="checkbox" id="nl-all" ${nlAlle ? "checked" : ""}> ${t.nl_all}</label><span id="nl-msg"></span></div>
      ${rows.length ? `<table class="grid"><thead><tr>${t.nl_cols.map((c) => `<th>${c}</th>`).join("")}</tr></thead><tbody>${body}</tbody></table>` : `<p class="muted">${t.nl_empty}</p>`}`;
    const post = async (b) => {
      try { const r = await api("/api/nachlieferung", { method: "POST", body: JSON.stringify(b) }); d.eintraege = r.eintraege; draw(r.eintraege); }
      catch (e) { $("#nl-msg").innerHTML = `<span class="bad">${esc(e.message)}</span>`; }
    };
    const nm = (i) => list[Number(i)].name;
    $$(".nl [data-st]").forEach((x) => x.onchange = () => post({ name: nm(x.dataset.st), status: x.value }));
    $$(".nl [data-no]").forEach((x) => x.onchange = () => post({ name: nm(x.dataset.no), notiz: x.value }));
    $$(".nl [data-mv]").forEach((x) => x.onclick = () => post({ name: nm(x.dataset.mv), nach: Number(x.dataset.to) }));
    $$(".nl [data-del]").forEach((x) => x.onclick = () => { if (confirm(t.nl_del_q)) post({ name: nm(x.dataset.del), loeschen: true }); });
    $$(".nl .nl-open").forEach((x) => x.onclick = () => { const r = $(`.nl [data-det="${x.dataset.i}"]`); r.hidden = !r.hidden; });
    $("#nl-all").onchange = (ev) => { nlAlle = ev.target.checked; draw(list); };
    $("#nl-md").onclick = async () => {
      try {
        const md = await api("/api/nachlieferung.md");
        const a = document.createElement("a");
        a.href = URL.createObjectURL(new Blob([md], { type: "text/markdown" }));
        a.download = "nachlieferung_fehlende_objekte.md"; a.click(); URL.revokeObjectURL(a.href);
      } catch (e) { $("#nl-msg").innerHTML = `<span class="bad">${esc(e.message)}</span>`; }
    };
  }
}

// Objekt aus dem Fortschritt («MG_DB.NAME») im Bericht suchen und Quelle/Ziel zeigen
async function showObject(name) {
  const data = await loadRows(true);
  const k = name.toLowerCase();
  const r = data && data.rows.find((x) => (x.db + "." + x.name).toLowerCase() === k);
  if (r) detail(r);
  else { $("#detail").innerHTML = `<p class="muted">${esc(name)}: ${T().no_obj}</p>`; }
}

async function file(path) {
  const key = current.id + ":" + path;
  if (!(key in cache)) {
    let v = null;
    try { v = await api(`/api/jobs/${current.id}/datei?pfad=${encodeURIComponent(path)}`); } catch (e) { /* fehlt */ }
    const running = current.job && (current.job.status === "läuft" || current.job.status === "wartet");
    if (v !== null || !running) cache[key] = v; else return null;
  }
  return cache[key];
}
const kpi = (n, l, cls = "") => `<div class="kpi"><div class="n ${cls}">${n ?? "–"}</div><div class="l">${l}</div></div>`;

async function renderReport() {
  const t = T(), el = $("#tab");
  const md = await file("bericht.md");
  el.innerHTML = md ? `<pre class="code tall">${esc(md)}</pre>` : `<p class="muted">${t.no_report}</p>`;
}

const stand = (art, s) => {
  const t = T();
  if (art === "View" || art === "Procedure") return t.st[s] || s;
  if (art === "Tabelle") return t.st_table[s] || s;
  if (art === "Skript") return { Ok: t.st.Ok, Warnung: t.st_other.Warnung, Manuell: t.st.Manuell }[s] || s;
  return t.st_other[s] || s;
};

const stCls = (r) => (r.art === "Tabelle" && r.status === "Warnung" ? "st-Hinweis" : "st-" + r.status);
const errText = (e) => (e ? (e.code ? `[${e.code}] ` : "") + e.message : "");
const ARTEN = ["Tabelle", "View", "Procedure", "Function", "Trigger", "Synonym", "Sequence", "Skript"];

// Alle Objekte eines Laufs mit Stand der Übersetzung, des Einspielens und des Objekttests
async function loadRows(fresh) {
  const running = current.job && (current.job.status === "läuft" || current.job.status === "wartet");
  if (cache.rows && !(fresh && running)) return cache.rows;
  const b = await file("bericht.json");
  if (!b) return null;
  const run = (await file("einspielen.json")) || (await file("pruefung.json"));
  const test = await file("objekttest.json");
  const rows = [];
  const add = (r) => rows.push(Object.assign({ missing: [], llm: [], manual: [], dep: null, test: null }, r));
  // Tabellen: «Warnung» heisst hier «wird angelegt, mit Hinweis», kein Fehler
  for (const t of b.tables || []) add({ art: "Tabelle", db: t.database, name: t.name, status: t.status,
    manual: (t.messages || []).filter((m) => m.level !== "Info").map((m) => m.text),
    llm: (t.messages || []).filter((m) => m.level === "Warnung").map((m) => m.text.replace(/ (UX|IX|X)_\w+ /, " … ")),
    gruende: (t.messages || []).map((m) => (m.level === "Info" ? "Info: " : m.level === "Warnung" ? "Hinweis: " : "") + m.text).concat(t.deferred || []),
    ziel: t.ddl, quelle: t.source_sql || null, loc: t.loc });
  for (const v of b.views || []) add({ art: "View", db: v.database, name: v.name, status: v.status, missing: v.missing, llm: v.llm_reasons,
    gruende: [...v.llm_reasons.map((r) => "LLM: " + r), ...v.missing.map((m) => "fehlt: " + m)], ziel: v.sql, quelle: v.source_sql, loc: v.loc });
  for (const p of b.procs || []) add({ art: "Procedure", db: p.database, name: p.name, status: p.status, missing: p.missing, llm: p.llm_reasons,
    gruende: [...p.llm_reasons.map((r) => "LLM: " + r), ...p.missing.map((m) => "fehlt: " + m), ...p.notes.map((n) => "Hinweis: " + n)], ziel: p.sql, quelle: p.source_sql, loc: p.loc });
  for (const o of b.objects || []) add({ art: o.kind, db: o.database, name: o.name, status: o.status, missing: o.missing, llm: o.llm_reasons, manual: o.manual,
    gruende: [...o.manual, ...o.missing.map((m) => "fehlt: " + m), ...o.llm_reasons.map((r) => "offen: " + r), ...o.notes.map((n) => "Hinweis: " + n)],
    ziel: o.sql.join(";\n\n"), quelle: o.source_sql, loc: o.loc });
  for (const s of b.scripts || []) {
    const g = [], miss = new Set(), llm = new Set();
    s.batches.forEach((x) => {
      x.missing.forEach((m) => { miss.add(m); g.push(`Zeile ${x.loc.line} fehlt: ${m}`); });
      x.llm_reasons.forEach((r) => { llm.add(r); g.push(`Zeile ${x.loc.line} offen: ${r}`); });
    });
    add({ art: "Skript", db: s.database, name: s.file.split("/").pop(), status: s.status, gruende: g, missing: [...miss], llm: [...llm],
      ziel: s.batches.map((x) => `-- Batch ab Zeile ${x.loc.line}${x.mode === "procedure" ? " (temporäre Procedure)" : ""}\n` + x.sql.join("\n")).join("\n\n"),
      quelle: null, loc: { file: s.file, line: 1 } });
  }
  const key = (r) => (r.db + "." + r.name).toLowerCase();
  if (run) {
    const vp = {};
    for (const o of [...(run.views || []), ...(run.procs || [])]) vp[(o.database + "." + o.name).toLowerCase()] = o;
    // Tabellen, Functions, Trigger …: Statements je Objekt; DROP und GRANT nur, wenn sie scheitern
    const st = {};
    for (const s of run.steps || []) {
      if (/^(DROP|GRANT)/.test(s.action) && s.ok) continue;
      (st[s.object.toLowerCase()] = st[s.object.toLowerCase()] || []).push(s);
    }
    for (const r of rows) {
      const d = vp[key(r)];
      if (d) {
        const llm = d.origin === "llm";
        // Nur planen: nichts gesendet, also weder ok noch Fehler
        r.dep = { state: run.dry_run || d.note ? "skip" : !d.ok ? "bad" : llm ? "ok_llm" : "ok_rule", calls: d.llm_requests || 0, tries: d.attempts || 0, review: d.review || null,
          err: d.note || (run.dry_run ? T().ov.planned : errText(d.error)) };
        r.ziel = d.sql || r.ziel;
        if (d.error) r.gruende.unshift("Teradata: " + errText(d.error));
        if (d.note) r.gruende.unshift(d.note);
        continue;
      }
      const ss = st[key(r)];
      if (ss) {
        const bad = ss.find((s) => !s.ok);
        const sent = ss.some((s) => s.executed);
        // Fehler zuerst: ein gescheitertes DROP zählt, auch wenn CREATE danach nicht gesendet wurde
        r.dep = { state: run.dry_run ? "skip" : bad && bad.executed ? "bad" : !sent ? "skip" : bad ? "bad" : "ok_rule", calls: 0, tries: ss.length,
          err: bad ? (bad.error ? errText(bad.error) : bad.lint.join("; ")) : "" };
        if (bad) r.gruende.unshift("Teradata: " + r.dep.err);
      }
    }
  }
  if (test) {
    const tv = {};
    for (const x of test.tested || []) tv[(x.database + "." + x.name).toLowerCase()] = x;
    for (const r of rows) {
      const x = tv[key(r)];
      if (x) { r.test = { ok: x.ok, err: errText(x.error) }; if (!x.ok) r.gruende.unshift("Objekttest: " + r.test.err); }
    }
  }
  cache.rows = { rows, run, test, dry: !!(run && run.dry_run) };
  return cache.rows;
}

// Kategorien der Gesamtansicht: Filter und Gruppierung für den Drill-down
const CATS = {
  total: { f: () => true, g: (r) => [r.db], by: "g_db" },
  rule: { f: (r) => r.status === "Ok", g: (r) => [r.db], by: "g_db" },
  llm: { f: (r) => r.status === "Warnung", g: (r) => (r.llm.length ? r.llm : r.gruende.slice(0, 1)), by: "g_reason" },
  miss: { f: (r) => r.status === "Manuell", g: (r) => (r.missing.length ? r.missing : r.manual.length ? r.manual : r.gruende.slice(0, 1)), by: "g_missing" },
  run: { f: (r) => !!r.dep, g: (r) => [r.db], by: "g_db" },
  ok_rule: { f: (r) => r.dep && r.dep.state === "ok_rule", g: (r) => [r.db], by: "g_db" },
  ok_llm: { f: (r) => r.dep && r.dep.state === "ok_llm", g: (r) => [T().ov.calls_n(r.dep.calls, r.dep.tries)], by: "g_calls" },
  rev: { f: (r) => r.dep && r.dep.review && r.dep.review.length > 0, g: (r) => r.dep.review.map((b) => b.replace(/'[^']*'/g, "'…'").replace(/\b\w+\.\w+\b/g, "…").replace(/ \d+×/g, "")), by: "g_reason" },
  bad: { f: (r) => r.dep && r.dep.state === "bad", g: (r) => [errGroup(r.dep.err)], by: "g_err" },
  skip: { f: (r) => r.dep && r.dep.state === "skip", g: (r) => [r.dep.err || "–"], by: "g_reason" },
  t_ok: { f: (r) => r.test && r.test.ok, g: (r) => [r.db], by: "g_db" },
  t_bad: { f: (r) => r.test && !r.test.ok, g: (r) => [errGroup(r.test.err)], by: "g_err" },
};
// Fehlermeldungen ohne Objektnamen gruppieren: Code und Anfang der Meldung
const errGroup = (e) => (e || "–").replace(/'[^']*'/g, "'…'").replace(/\b\w+\.\w+\b/g, "…").slice(0, 110);

async function renderOverall() {
  const t = T(), o = t.ov, el = $("#tab");
  el.innerHTML = `<p class="muted">${t.loading}</p>`;
  const data = await loadRows();
  if (!data) { el.innerHTML = `<p class="muted">${t.no_report}</p>`; return; }
  const { rows, run, test, dry } = data;
  const arten = ARTEN.filter((a) => rows.some((r) => r.art === a)).concat([...new Set(rows.map((r) => r.art))].filter((a) => !ARTEN.includes(a)));
  const cols = [["total", o.total, ""], ["rule", o.rule, "st-Ok"], ["llm", o.llm, "st-Warnung"], ["miss", o.miss, "st-Manuell"]];
  const runCols = run ? [["run", o.run, ""], ["ok_rule", o.ok_rule, "st-Ok"], ["ok_llm", o.ok_llm, "st-Ok"], ["rev", o.rev, "st-Hinweis"], ["bad", o.bad, "bad"], ["skip", o.skip, "muted"]] : [];
  const testCols = test ? [["t_ok", o.t_ok, "st-Ok"], ["t_bad", o.t_bad, "bad"]] : [];
  const cell = (art, c, cls) => {
    const n = rows.filter((r) => (!art || r.art === art) && CATS[c].f(r)).length;
    const k = art === "Tabelle" && c === "llm" ? "st-Hinweis" : cls;
    return n ? `<td class="num"><button class="cell ${k}" data-art="${esc(art || "")}" data-c="${c}">${n}</button></td>` : `<td class="num muted">·</td>`;
  };
  const calls = (art) => {
    const n = rows.filter((r) => (!art || r.art === art) && r.dep).reduce((s, r) => s + r.dep.calls, 0);
    return `<td class="num ${n ? "" : "muted"}">${n || "·"}</td>`;
  };
  const line = (art) => `<tr class="${art ? "" : "sum"}"><td>${art ? esc(t.art[art] || art) : o.sum}</td>${cols.map(([c, , cls]) => cell(art, c, cls)).join("")}
    ${runCols.length ? runCols.map(([c, , cls]) => cell(art, c, cls)).join("") + calls(art) : ""}${testCols.map(([c, , cls]) => cell(art, c, cls)).join("")}</tr>`;
  const ab = (current.job.zusammenfassung || {}).lauf;
  const order = ((current.job.zusammenfassung || {})["übersetzung"] || {}).reihenfolge || [];
  const chain = order.length > 1 ? `<h3>${t.lineage}</h3><div class="chain">${order.map((d, i) => `<span class="db" style="--h:${Math.round(275 - 90 * i / Math.max(1, order.length - 1))}">${esc(d)}</span>`).join(`<span class="arr">→</span>`)}</div>` : "";
  el.innerHTML = `${dry ? `<p class="box-warn">${o.planned}</p>` : ""}${chain}${ab && ab.abgebrochen ? `<p class="bad">${t.aborted}: ${esc(ab.abgebrochen)}</p>` : ""}<h3>${o.by_kind}</h3><div class="help">${o.click}</div>
    <div class="scroll-x"><table class="ov"><thead>
      <tr><th></th><th colspan="4" class="band b-trans">${o.trans}</th>${run ? `<th colspan="6" class="band b-dep">${o.deploy}</th>` : ""}${test ? `<th colspan="2" class="band b-test">${o.test}</th>` : ""}</tr>
      <tr><th>${t.col.kind}</th>${cols.map(([, l]) => `<th class="num">${l}</th>`).join("")}${runCols.map(([, l]) => `<th class="num">${l}</th>`).join("")}${run ? `<th class="num">${o.calls}</th>` : ""}
      ${testCols.map(([, l]) => `<th class="num">${l}</th>`).join("")}</tr></thead>
    <tbody>${arten.map(line).join("")}${line("")}</tbody></table></div>
    <div id="drill"></div>`;
  $$("#tab .cell").forEach((b) => b.onclick = () => {
    $$("#tab .cell").forEach((x) => x.classList.remove("on")); b.classList.add("on");
    drill(rows, b.dataset.art, b.dataset.c);
  });
  const h = new URLSearchParams(location.hash.slice(1));
  if (h.get("c")) { const b = $(`#tab .cell[data-art="${CSS.escape(h.get("art") || "")}"][data-c="${CSS.escape(h.get("c"))}"]`); if (b) b.click(); }
}

// Drill-down: Kategorie → Gruppen (nach Grund, fehlendem Objekt, Fehler …) → Objekte → Code
function drill(rows, art, c, grp) {
  const t = T(), o = t.ov, cat = CATS[c];
  const sel = rows.filter((r) => (!art || r.art === art) && cat.f(r));
  const label = { total: o.total, rule: o.rule, llm: o.llm, miss: o.miss, run: o.run, ok_rule: o.ok_rule, ok_llm: o.ok_llm, rev: o.rev, bad: o.bad, skip: o.skip, t_ok: o.t_ok, t_bad: o.t_bad }[c];
  history.replaceState(null, "", `#lauf=${current.id}&tab=gesamt&art=${encodeURIComponent(art)}&c=${c}`);
  const groups = new Map();
  for (const r of sel) for (const g of new Set(cat.g(r))) { if (!groups.has(g)) groups.set(g, []); groups.get(g).push(r); }
  const gl = [...groups.entries()].sort((a, b) => b[1].length - a[1].length || String(a[0]).localeCompare(String(b[0])));
  const max = gl.length ? gl[0][1].length : 1;
  const head = `<b>${esc(art ? t.art[art] || art : o.sum)}</b> › <b>${esc(label)}</b> (${sel.length}) › `;
  const crumb = grp === undefined
    ? `<div class="crumb">${head}${o.by} ${o[cat.by]} · <button class="link" id="d-all" type="button">${o.all_objs}</button></div>`
    : `<div class="crumb">${head}<button class="link" id="d-back" type="button">${o.by} ${o[cat.by]}</button> › <b>${esc(grp === null ? o.all_objs : grp)}</b></div>`;
  let body;
  if (grp === undefined) {
    body = `<div class="groups">${gl.map(([g, rs], i) => `<div class="g click" data-i="${i}"><span class="gn">${esc(g)}</span>
      <span class="gb"><span style="width:${(100 * rs.length / max).toFixed(1)}%"></span></span><span class="num">${rs.length}</span></div>`).join("")}</div>`;
  } else {
    const list = grp === null ? sel : groups.get(grp) || [];
    body = objTable(list, rows);
  }
  $("#drill").innerHTML = `<div class="drill">${crumb}${body}<div id="detail"></div></div>`;
  if ($("#d-all")) $("#d-all").onclick = () => drill(rows, art, c, null);
  if ($("#d-back")) $("#d-back").onclick = () => drill(rows, art, c);
  $$("#drill .g").forEach((d) => d.onclick = () => drill(rows, art, c, gl[Number(d.dataset.i)][0]));
  wireObjTable(rows);
  $("#drill").scrollIntoView({ behavior: "smooth", block: "start" });
}

function objTable(list, rows) {
  const t = T(), c = t.col;
  const dep = list.some((r) => r.dep), tst = list.some((r) => r.test);
  return `<div class="scroll"><table><thead><tr><th>${c.kind}</th><th>${c.db}</th><th>${c.name}</th><th>${c.state}</th>
    ${dep ? `<th>${c.deploy}</th>` : ""}${tst ? `<th>${t.test_t}</th>` : ""}<th>${c.reason}</th></tr></thead><tbody class="objs">
    ${list.slice(0, 1500).map((r) => `<tr class="click" data-i="${rows.indexOf(r)}"><td>${esc(t.art[r.art] || r.art)}</td><td>${esc(r.db)}</td><td>${esc(r.name)}</td>
      <td class="${stCls(r)}">${esc(stand(r.art, r.status))}</td>${dep ? `<td>${depText(r)}</td>` : ""}
      ${tst ? `<td>${r.test ? (r.test.ok ? `<span class="st-Ok">ok</span>` : `<span class="bad">${t.kp.t_err}</span>`) : ""}</td>` : ""}
      <td class="muted">${esc((r.gruende[0] || "") + (r.gruende.length > 1 ? ` (+${r.gruende.length - 1})` : ""))}</td></tr>`).join("")}</tbody></table></div>`;
}

function depText(r) {
  if (!r.dep) return "";
  const o = T().ov;
  return { ok_rule: `<span class="st-Ok">${o.ok_rule}</span>`, ok_llm: `<span class="st-Ok">${o.ok_llm}</span> <small class="muted">${r.dep.calls}×</small>${r.dep.review && r.dep.review.length ? ` <span class="pill rev">${T().rev_pill}</span>` : ""}`,
    bad: `<span class="bad">${o.bad}</span>`, skip: `<span class="muted">${o.skip}</span>` }[r.dep.state];
}

function wireObjTable(rows) {
  $$("tbody.objs tr").forEach((tr) => tr.onclick = () => {
    $$("tbody.objs tr").forEach((x) => x.classList.remove("sel")); tr.classList.add("sel");
    detail(rows[Number(tr.dataset.i)]);
  });
}

async function renderObjects() {
  const t = T(), el = $("#tab");
  el.innerHTML = `<p class="muted">${t.loading}</p>`;
  const data = await loadRows();
  if (!data) { el.innerHTML = `<p class="muted">${t.no_report}</p>`; return; }
  const { rows, run } = data;
  const arten = [...new Set(rows.map((r) => r.art))];
  el.innerHTML = `<div class="filters">
      <select id="f-art"><option value="">${t.all_kinds}</option>${arten.map((a) => `<option value="${esc(a)}">${esc(t.art[a] || a)}</option>`).join("")}</select>
      <select id="f-st"><option value="">${t.any_state}</option><option value="Ok">${t.st_ok}</option><option value="Warnung">${t.st_warn}</option><option value="Manuell">${t.st_man}</option>
        ${run ? `<option value="E-ok">${t.deployed}</option><option value="E-bad">${t.dep_bad}</option>` : ""}</select>
      <input id="f-q" type="text" placeholder="${t.search}"><span class="muted" id="f-n"></span></div>
    <div id="objlist"></div><div id="detail"></div>`;
  const draw = () => {
    const a = $("#f-art").value, st = $("#f-st").value, q = $("#f-q").value.toLowerCase();
    const shown = rows.filter((r) => (!a || r.art === a)
      && (!st || (st === "E-ok" ? r.dep && r.dep.state.startsWith("ok") : st === "E-bad" ? r.dep && r.dep.state === "bad" : r.status === st))
      && (!q || (r.db + "." + r.name + " " + r.gruende.join(" ")).toLowerCase().includes(q)));
    $("#f-n").textContent = `${shown.length} ${t.of} ${rows.length}`;
    $("#objlist").innerHTML = objTable(shown, rows);
    wireObjTable(rows);
  };
  $("#f-art").onchange = draw; $("#f-st").onchange = draw; $("#f-q").oninput = draw;
  draw();
  const hit = wantObjekt && rows.find((r) => r.db + "." + r.name === wantObjekt);
  wantObjekt = null;
  if (hit) detail(hit);
}

function detail(r) {
  const t = T();
  if (!$("#detail")) return;
  if (current.tab === "objekte") history.replaceState(null, "", `#lauf=${current.id}&tab=objekte&objekt=${encodeURIComponent(r.db + "." + r.name)}`);
  $("#detail").innerHTML = `<h3>${esc(t.art[r.art] || r.art)} ${esc(r.db)}.${esc(r.name)} <span class="${stCls(r)}">${esc(stand(r.art, r.status))}</span>
      ${r.dep ? " · " + depText(r) : ""}</h3>
    <div class="muted">${esc(r.loc ? r.loc.file + ":" + r.loc.line : "")}${r.dep && r.dep.state === "ok_llm" ? " · " + esc(t.ov.calls_n(r.dep.calls, r.dep.tries)) : ""}</div>
    ${r.gruende.length ? `<ul class="reasons">${r.gruende.map((g) => `<li>${esc(g)}</li>`).join("")}</ul>` : ""}
    ${r.art === "Tabelle" && r.status === "Warnung" ? `<div class="box-info"><b>${t.tbl_note}</b>
      ${r.gruende.some((g) => /NO PRIMARY INDEX/.test(g)) ? `<p>${esc(t.why.nopi)}</p>` : ""}
      ${r.gruende.some((g) => /Filtered Index/.test(g)) ? `<p>${esc(t.why.filtered)}</p>` : ""}</div>` : ""}
    ${r.dep && r.dep.review ? (r.dep.review.length ? `<div class="box-info"><b>${t.rev_t}</b><ul>${r.dep.review.map((b) => `<li>${esc(b)}</li>`).join("")}</ul><p class="muted">${esc(t.rev_help)}</p></div>`
      : `<p class="st-Ok">${t.rev_ok}</p>`) : ""}
    <div class="${r.quelle ? "split" : ""}">${r.quelle ? `<div><b>MS SQL</b><pre class="code">${esc(r.quelle)}</pre></div>` : ""}
      <div><b>Teradata</b><pre class="code">${esc(r.ziel || t.no_sql)}</pre></div></div>`;
  $("#detail").scrollIntoView({ behavior: "smooth", block: "start" });
}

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
    localStorage.removeItem("token"); me = null; view = "start";
    await askToken(); await loadInfo(); await loadSources(); await loadJobs(); shell();
  };
}

// ---------------------------------------------------------------- Start

$$("nav button").forEach((b) => b.onclick = () => go(b.dataset.view));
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
  // Link auf einen Lauf (#lauf=…&tab=…) öffnet die Ergebnisse, sonst «Neuer Lauf»
  const h = new URLSearchParams(location.hash.slice(1));
  if (h.get("lauf")) go("ergebnisse", Number(h.get("lauf")), h.get("tab"));
  else if (h.has("nachlieferung")) go("nachlieferung");
  else if (h.get("stellen")) { stellenView = { job: Number(h.get("stellen")), art: h.get("art"), name: h.get("name") }; go("stellen"); }
  else shell();
  setInterval(loadJobs, 3000);
})();
