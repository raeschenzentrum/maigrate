// mAIgrate – Web-Oberfläche. Ohne Bibliotheken; spricht die JSON-API des Dienstes.
"use strict";

// ---------------------------------------------------------------- Texte (Deutsch, Englisch)

const TEXT = {
  de: {
    nav_runs: "Läufe", nav_settings: "Einstellungen",
    pj: { nav: "Projekte", t: "Projekte", help: "Jedes Projekt hat eine eigene Quelle und eigene Läufe, Regeln, Merklisten, Nachlieferungen und Beschreibungen. Ein neues Zip auf dem Server bekommt von selbst ein Projekt.",
      wahl: "Projekt", verwalten: "Projekte verwalten …", ohne: "Ohne Projekt", ohne_h: "Läufe, deren Quelle zu keinem Projekt gehört (zum Beispiel über die API gestartet).",
      name: "Projekt", quelle: "Quelle", laeufe: "Läufe", letzter: "Letzter Lauf", mk: "Merkliste offen", nl: "Nachlieferung offen", auf: "Öffnen", um: "Umbenennen", um_q: "Neuer Name des Projekts",
      ers: "Zip ersetzen …", ers_q: "Neues Zip für «{n}» hochladen? Läufe, Regeln und Listen bleiben. Hat das neue Zip denselben Namen, wird das alte überschrieben.", arch: "Archivieren", holen: "Zurückholen", archt: "Archivierte Projekte",
      neu: "Neues Projekt", neu_zip: "Zip hochladen …", neu_pfad: "Oder Zip oder Ordner auf dem Server", anlegen: "Anlegen", fehlt: "fehlt auf dem Server", ordner: "Ordner", keine: "Noch kein Projekt. Bitte ein Zip hochladen.", waehlen: "Bitte oben ein Projekt wählen.", aktiv: "gewählt", fremd: "Projekt" },
    nav_start: "Neuer Lauf", nav_results: "Ergebnisse", nav_nl: "Nachlieferung", nav_lin: "Lineage", nav_mk: "Merkliste",
    mk: { t: "Merkliste", help: "Skripte, Objekte und Code-Stellen, die Dir beim Durchsehen auffallen. Rechtsklick auf einen Namen, ein Objekt oder Code setzt ihn auf die Liste. Im selben Menü wählst Du die Liste oder legst eine neue an. Die Reihenfolge ist die Priorität. Alle Listen liegen bei den lokalen Regeln (merkliste.json), nicht im Repo.",
      l_neu: "＋ Neue Merkliste anlegen …", l_neu_kurz: "＋ Neue Liste", l_name: "Name der neuen Liste", l_ok: "Anlegen", l_auf: "Aufnehmen in «{l}»", l_wahl: "Liste", l_um: "Umbenennen", l_um_q: "Neuer Name der Liste:", l_weg: "Liste löschen",
      l_weg_q: "Liste «{l}» mit {n} Einträgen löschen? Das lässt sich nicht rückgängig machen.", l_move: "In eine andere Liste verschieben",
      empty: "Die Liste ist leer.", cols: ["Nr", "Eintrag", "Art", "Notiz", "Status", ""], add: "Aufnehmen", add_ph: "Name eines Skripts oder Objekts …", note_ph: "Notiz, z. B. warum", done: "auch erledigte zeigen",
      st: { offen: "offen", erledigt: "erledigt" }, open: "Öffnen", show: "Code zeigen", del_q: "Eintrag entfernen?", art: { Code: "Code", Name: "Name", Datenbank: "Datenbank" },
      m_obj: "Objekt {n}", m_name: "Name {n}", m_sel: "Markierter Code", m_txt: "Markierter Text", m_line: "Zeile {n}", m_copy: "Kopieren",
      ok: "In «{l}» aufgenommen: {n}", dup: "Steht schon in «{l}»: {n}", z: "Zeile", zn: "Zeilen" },
    li: { t: "Lineage der Quelle", tz: "Lineage des Ziels", seite: { quelle: "Quelle (MS SQL)", ziel: "Ziel (Teradata)" }, runz: "Lineage des Ziels", objz: "im Ziel", lauf: "Code aus Lauf #{n}", ohneLauf: "Code nach den heutigen Regeln, ohne Lauf",
      helpz: "Gelesen aus dem übersetzten Teradata-Code, nur für Deine Auswahl. Weggelassene Aufrufe gibt es hier nicht mehr. Verweise auf fehlende Objekte zeigt das Häkchen «ausserhalb der Auswahl». Die Pfeile zeigen in Richtung der Daten.",
      paketz: "SSIS-Paket aus der Quelle. mAIgrate übersetzt es nicht. Für Teradata muss dieser Ladeschritt neu gebaut werden.",
      todo: "Dieses Objekt ist noch nicht fertig übersetzt (-- TODO im Code). Seine Verweise können unvollständig sein.", codez: "Teradata-Code",
      help: "Gelesen aus dem MS-SQL-Code, nur für Deine Auswahl. Die Pfeile zeigen in Richtung der Daten: gelesene Tabelle → View → Procedure → geschriebene Tabelle.",
      open: "Lineage der Auswahl ansehen →", run: "Lineage der Quelle", obj: "Lineage dieses Objekts", change: "Auswahl ändern", all: "alles", dbs: "Datenbanken", lade: "Lineage wird gelesen …",
      search: "Objekt suchen …", none: "Nichts gefunden.", outside: "auch Objekte ausserhalb der Auswahl", outn: "{n} Verweise führen aus der Auswahl hinaus (nicht gewählt oder fehlt im Zip).", calls: "Procedure-Aufrufe",
      depth: "Stufen", alle: "alle", more: "+{n} weitere", pre: "Woher", post: "Wohin", focus: "Objekt", empty: "In der Auswahl gibt es keine Verweise von oder zu diesem Objekt.", leer: "Zur Auswahl gehören keine Objekte.",
      v_etl: "Beladung (ETL)", v_alle: "Alle Verweise", etl: "ETL", ebeladen: "geladen durch Procedure, Skript oder SSIS", eview: "nur gelesen durch View", ohne: "ohne Beladung", ohneT: "Kein Objekt im Zip schreibt in diese Tabelle.",
      etlhelp: "Dicke Pfeile sind ETL: so viele Procedures (P), Skripte (S) oder SSIS-Schritte laden Daten von einer Datenbank in die andere, auch über Views dazwischen. Ein Klick auf einen Pfeil zeigt sie. Ein Klick auf eine Datenbank zeigt ihre Objekte.",
      bel: "{a} von {n} Tabellen beladen", belalle: "alle {n} Tabellen beladen", durch: "Beladen durch", steuer: "Steuer-Datenbanken zeigen ({l})", korr: "Korrektur-Skripte zeigen ({n})", korrT: "Skripte, die nur Tabellen ändern, die schon eine Procedure oder SSIS lädt, oder die in Tabellen schreiben, die im Zip fehlen.", pfeil: "ETL von {a} nach {b}", pfeilv: "Views in {b}, die {a} lesen", lq: "liest", lz: "lädt", lv: "über Views", lin: "liegt in",
      e: { liest: "liest", schreibt: "schreibt", ruft: "ruft auf", function: "nutzt Function" }, fehlt: "fehlt im Zip", aussen: "ausserhalb der Auswahl", dyn: "Dieses Objekt enthält dynamisches SQL. Verweise darin erkennt mAIgrate nicht.",
      code: "MS-SQL-Code", nocode: "Kein Code: das Objekt fehlt im Zip.", c_in: "gelesen oder aufgerufen", c_out: "geschrieben", n_in: "Vorgänger", n_out: "Nachfolger", dbclick: "Ein Klick auf eine Datenbank zeigt ihre Objekte. Die Zahl am Pfeil zählt die Verweise.", back: "← alle Datenbanken" },
    bs: { t: "Beschreibung", neu: "Beschreibung erstellen", leer: "Für dieses Objekt gibt es noch keine Beschreibung. Das LLM liest den Code und die erkannten Verweise und erklärt sie.", pruefen: "Mit KI prüfen", schreiben: "Neu schreiben", edit: "Bearbeiten", ok: "Als geprüft markieren", save: "Speichern", cancel: "Abbrechen",
      stand: { entwurf: "Entwurf", "geprüft": "geprüft", veraltet: "veraltet" }, schritt: { wartet: "wartet auf das LLM", schreibt: "LLM schreibt", "prüft": "LLM prüft gegen den Code", verbessert: "LLM verbessert den Text" }, weiter: "Du kannst weiterarbeiten, das Ergebnis wird gespeichert.",
      code: "Der Code wurde seit der Beschreibung geändert.", verweise: "Die Verweise haben sich geändert: andere Ein- oder Ausgänge, Aufrufe oder Aufrufer.", quelle: "Die Beschreibung gehört zu einer anderen Quelle: {q}.",
      fehlend: "Im Text nicht genannt: {n}", unbekannt: "Im Code nicht gefunden: {n}", kurz: "Der Code ist zu lang für das LLM. Es hat nur den Anfang gelesen.", kein: "Kein LLM eingerichtet. Du kannst selbst eine Beschreibung schreiben.",
      stimmt: "Die KI hat keine Abweichung gefunden.", vt: "Vorschlag der KI", va: "Abweichungen zum Code", alt: "Heute gespeichert", neuT: "Vorschlag", nimm: "Übernehmen", weg: "Verwerfen", hand: "Der gespeicherte Text wurde von Hand geändert. Wirklich durch den Vorschlag ersetzen?", handV: "Der gespeicherte Text wurde von Hand geändert. Er wird nur ersetzt, wenn Du den Vorschlag übernimmst.",
      von: "geschrieben von {m}", manuell: "von Hand geändert", selbst: "von Hand geschrieben", gep: "geprüft: {w}", ki: "KI-Prüfung ohne Abweichung: {w}", fmt: "**Titel** auf eigener Zeile, «- » für Listen, `Name` für Namen aus dem Code.", selbstNeu: "Selbst schreiben" },
    nl_t: "Nachlieferung: fehlende Objekte aus dem Altsystem",
    nl_help: "Hier stehen die Objekte, für die im Chat «Nachliefern» gewählt wurde. Die Reihenfolge ist die Priorität: mit den Pfeilen verschieben. Status und Notiz speichern sofort. Die Liste liegt bei den lokalen Regeln (nachlieferung.json), nicht im Repo.",
    nl_empty: "Die Liste ist leer. Einträge entstehen im Chat eines Laufs mit «Nachliefern».",
    nl_md: "Als Markdown herunterladen", nl_all: "auch verworfene zeigen", nl_del: "Entfernen", nl_del_q: "Eintrag entfernen?",
    nl_cols: ["Nr", "Objekt", "Art", "Wirkung", "Status", "Notiz", ""], nl_notiz: "Notiz, z. B. angefragt bei …",
    nl_status: { offen: "offen", angefragt: "angefragt", geliefert: "geliefert", verworfen: "verworfen" },
    nl_erfasst: "Erfasst", nl_geaendert: "geändert", nl_up: "nach oben", nl_down: "nach unten", nl_top: "ganz nach oben",
    chat_erk: "Erklären lassen (LLM)",
    ue_help: "Ein Klick auf eine Zahl zeigt die Objekte darunter. Ein Klick auf ein Objekt zeigt den Code alt und neu mit Befunden, Rückfragen und Chat.",
    ue_db: "Datenbank · Objekttyp", ue_fragen: "Rückfragen", ue_leer: "Keine Objekte.", ue_alle: "alle Objekte der Zahl",
    ob_back: "← zurück zur Liste", ob_von: "{i} von {n}", ob_befunde: "Befunde", ob_keine: "Keine Befunde.", ob_fragen: "Rückfragen",
    ob_weitere: "Gleiche Frage in {n} weiteren Objekten →", ob_chat: "Chat zu diesem Objekt", ob_mehr: "mehr",
    ob_chat_leer: "Noch keine Fragen zu diesem Objekt. Beispiel: «Warum fehlt hier das Fehlerprotokoll?»",
    ob_chat_help: "Das LLM sieht den Code dieses Objekts, seine Befunde und den Stand des Laufs, keine Tabelleninhalte. Vorschläge laufen erst auf Klick.",
    ob_quelle_fehlt: "Kein MS-SQL-Quelltext.", mehr: "Mehr:",
    s2_lade: "Inhalt der Quelle wird gelesen …", s2_db: "Datenbank", s2_sum: "Gewählt", s2_none: "Bitte mindestens eine Datenbank und einen Objekttyp wählen.",
    sel_db: "Datenbanken", sel_art: "Objekttypen",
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
    ram_geladen: "geladen", ram_aus: "nicht geladen", ram_datei: (gb) => `Modell ${gb} GB`, ram_gpu: (b, g) => `GPU ${b} / ${g} GB`,
    ram_t: (o, gtt) => `Alle 3 Minuten neu, während das LLM arbeitet alle 10 Sekunden. GPU: belegter Speicher der ganzen GPU, laut Server.${gtt ? ` Dazu ${gtt} GB Arbeitsspeicher, den die GPU mitbenutzt (GTT).` : ""} Ollama selbst meldet für das Modell ${o} GB; auf GPUs mit gemeinsamem Speicher ist das zu wenig.`,
    ram_t_ohne: (o) => `Alle 3 Minuten neu, während das LLM arbeitet alle 10 Sekunden. Ollama meldet für das Modell ${o} GB; auf GPUs mit gemeinsamem Speicher ist das zu wenig. Den echten Wert zeigt mAIgrate mit [llm] gpu_url.`,
    new_run: "Neuer Lauf",
    s1: "Quelle", s1_help: "Zip-Datei mit den exportierten MS-SQL-Skripten.",
    upload: "Zip hochladen …", uploading: "lade hoch …", other_path: "Anderen Pfad auf dem Server eingeben",
    path_ph: "Pfad zu Zip oder Verzeichnis auf dem Server", no_sources: "Noch keine Zip-Datei. Bitte hochladen.",
    s2: "Datenbanken und Objekttypen",
    s2_help: "Häkchen bei den Datenbanken (Zeilen) und Objekttypen (Spalten), die übersetzt werden sollen. mAIgrate liest dafür die ganze Quelle. So kennen Views und Procedures auch die Tabellen anderer Datenbanken.",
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
    welcome: ["Oben das Projekt wählen. Ein neues Projekt entsteht unter «Projekte» mit einer Zip-Datei.", "Datenbanken und Objekttypen wählen.",
      "«Übersetzen» starten. Die Übersicht zeigt je Datenbank und Objekttyp, was über Regeln geht, was das LLM braucht, was fehlt und wo Rückfragen offen sind. Ein Klick auf eine Zahl zeigt die Objekte, ein Klick auf ein Objekt den Code alt und neu.",
      "Danach «Einspielen» mit einer Stichprobe und den «Objekttest»."],
    tabs: { uebersicht: "Übersicht", lauf: "Statements", objekttest: "Objekttest", bericht: "Bericht", fortschritt: "Fortschritt", dateien: "Dateien" },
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
    art: { Tabelle: "Tabelle", View: "View", Procedure: "Procedure", Function: "Function", Trigger: "Trigger", Synonym: "Synonym", Sequence: "Sequence", Skript: "Skript", Paket: "SSIS-Paket" },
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
    pj: { nav: "Projects", t: "Projects", help: "Each project has its own source and its own runs, rules, watch lists, deliveries and descriptions. A new zip on the server gets a project automatically.",
      wahl: "Project", verwalten: "Manage projects …", ohne: "Without project", ohne_h: "Runs whose source belongs to no project (for example started through the API).",
      name: "Project", quelle: "Source", laeufe: "Runs", letzter: "Last run", mk: "Open watch list items", nl: "Open deliveries", auf: "Open", um: "Rename", um_q: "New name of the project",
      ers: "Replace zip …", ers_q: "Upload a new zip for “{n}”? Runs, rules and lists are kept. If the new zip has the same name, the old one is overwritten.", arch: "Archive", holen: "Restore", archt: "Archived projects",
      neu: "New project", neu_zip: "Upload zip …", neu_pfad: "Or a zip or folder on the server", anlegen: "Create", fehlt: "missing on the server", ordner: "Folder", keine: "No project yet. Please upload a zip.", waehlen: "Please choose a project at the top.", aktiv: "selected", fremd: "Project" },
    nav_start: "New run", nav_results: "Results", nav_nl: "Delivery", nav_lin: "Lineage", nav_mk: "Watch list",
    mk: { t: "Watch list", help: "Scripts, objects and code you notice while browsing. Right-click a name, an object or code to add it. The same menu lets you pick the list or create a new one. The order is the priority. All lists live next to the local rules (merkliste.json), not in the repo.",
      l_neu: "＋ Create new watch list …", l_neu_kurz: "＋ New list", l_name: "Name of the new list", l_ok: "Create", l_auf: "Add to “{l}”", l_wahl: "List", l_um: "Rename", l_um_q: "New name of the list:", l_weg: "Delete list",
      l_weg_q: "Delete list “{l}” with {n} entries? This cannot be undone.", l_move: "Move to another list",
      empty: "The list is empty.", cols: ["No", "Entry", "Kind", "Note", "Status", ""], add: "Add", add_ph: "Name of a script or object …", note_ph: "Note, e.g. why", done: "show done too",
      st: { offen: "open", erledigt: "done" }, open: "Open", show: "Show code", del_q: "Remove entry?", art: { Code: "Code", Name: "Name", Datenbank: "Database" },
      m_obj: "Object {n}", m_name: "Name {n}", m_sel: "Selected code", m_txt: "Selected text", m_line: "Line {n}", m_copy: "Copy",
      ok: "Added to “{l}”: {n}", dup: "Already in “{l}”: {n}", z: "line", zn: "lines" },
    li: { t: "Source lineage", tz: "Target lineage", seite: { quelle: "Source (MS SQL)", ziel: "Target (Teradata)" }, runz: "Target lineage", objz: "in the target", lauf: "Code from run #{n}", ohneLauf: "Code by today's rules, without a run",
      helpz: "Read from the translated Teradata code, only for your selection. Dropped calls no longer exist here. References to missing objects show with the tick «outside the selection». Arrows follow the data.",
      paketz: "SSIS package from the source. mAIgrate does not translate it. This load step has to be rebuilt for Teradata.",
      todo: "This object is not fully translated yet (-- TODO in the code). Its references may be incomplete.", codez: "Teradata code",
      help: "Read from the MS SQL code, only for your selection. Arrows follow the data: table read → view → procedure → table written.",
      open: "Show lineage of the selection →", run: "Source lineage", obj: "Lineage of this object", change: "Change selection", all: "everything", dbs: "Databases", lade: "Reading lineage …",
      search: "Find object …", none: "Nothing found.", outside: "also objects outside the selection", outn: "{n} references leave the selection (not selected or missing in the zip).", calls: "Procedure calls",
      depth: "Levels", alle: "all", more: "+{n} more", pre: "From", post: "To", focus: "Object", empty: "Within the selection nothing refers to or from this object.", leer: "The selection contains no objects.",
      v_etl: "Loads (ETL)", v_alle: "All references", etl: "ETL", ebeladen: "loaded by procedure, script or SSIS", eview: "only read by a view", ohne: "not loaded", ohneT: "No object in the zip writes to this table.",
      etlhelp: "Thick arrows are ETL: that many procedures (P), scripts (S) or SSIS steps load data from one database into the other, also through views in between. Click an arrow to see them. Click a database to see its objects.",
      bel: "{a} of {n} tables loaded", belalle: "all {n} tables loaded", durch: "Loaded by", steuer: "show control databases ({l})", korr: "show correction scripts ({n})", korrT: "Scripts that only change tables already loaded by a procedure or SSIS, or that write to tables missing in the zip.", pfeil: "ETL from {a} to {b}", pfeilv: "Views in {b} reading {a}", lq: "reads", lz: "loads", lv: "through views", lin: "lives in",
      e: { liest: "reads", schreibt: "writes", ruft: "calls", function: "uses function" }, fehlt: "missing in the zip", aussen: "outside the selection", dyn: "This object contains dynamic SQL. References inside it are not detected.",
      code: "MS SQL code", nocode: "No code: the object is missing in the zip.", c_in: "read or called", c_out: "written", n_in: "Predecessors", n_out: "Successors", dbclick: "Click a database to see its objects. The number on an arrow counts the references.", back: "← all databases" },
    bs: { t: "Description", neu: "Create description", leer: "There is no description of this object yet. The LLM reads the code and the detected references and explains them (in German).", pruefen: "Check with AI", schreiben: "Write again", edit: "Edit", ok: "Mark as checked", save: "Save", cancel: "Cancel",
      stand: { entwurf: "draft", "geprüft": "checked", veraltet: "outdated" }, schritt: { wartet: "waiting for the LLM", schreibt: "LLM is writing", "prüft": "LLM is checking against the code", verbessert: "LLM is improving the text" }, weiter: "You can go on working, the result will be saved.",
      code: "The code has changed since this description.", verweise: "The references have changed: other inputs, outputs, calls or callers.", quelle: "The description belongs to another source: {q}.",
      fehlend: "Not mentioned in the text: {n}", unbekannt: "Not found in the code: {n}", kurz: "The code is too long for the LLM. It has only read the beginning.", kein: "No LLM configured. You can write a description yourself.",
      stimmt: "The AI found no difference.", vt: "Suggestion of the AI", va: "Differences to the code", alt: "Saved today", neuT: "Suggestion", nimm: "Accept", weg: "Discard", hand: "The saved text was edited by hand. Really replace it with the suggestion?", handV: "The saved text was edited by hand. It is only replaced if you accept the suggestion.",
      von: "written by {m}", manuell: "edited by hand", selbst: "written by hand", gep: "checked: {w}", ki: "AI check without difference: {w}", fmt: "**Title** on its own line, “- ” for lists, `name` for names from the code.", selbstNeu: "Write it yourself" },
    nl_t: "Delivery: objects missing from the export",
    nl_help: "Objects for which «deliver» was chosen in the chat. The order is the priority: move with the arrows. Status and note save at once. The list lives next to the local rules (nachlieferung.json), not in the repo.",
    nl_empty: "The list is empty. Entries are added in a run's chat with «deliver».",
    nl_md: "Download as Markdown", nl_all: "show discarded too", nl_del: "Remove", nl_del_q: "Remove entry?",
    nl_cols: ["No", "Object", "Kind", "Impact", "Status", "Note", ""], nl_notiz: "Note, e.g. requested from …",
    nl_status: { offen: "open", angefragt: "requested", geliefert: "delivered", verworfen: "discarded" },
    nl_erfasst: "Added", nl_geaendert: "changed", nl_up: "up", nl_down: "down", nl_top: "to the top",
    chat_erk: "Explain (LLM)",
    ue_help: "Click a number to list the objects below. Click an object to see old and new code with findings, questions and chat.",
    ue_db: "Database · object type", ue_fragen: "Questions", ue_leer: "No objects.", ue_alle: "all objects of the number",
    ob_back: "← back to the list", ob_von: "{i} of {n}", ob_befunde: "Findings", ob_keine: "No findings.", ob_fragen: "Questions",
    ob_weitere: "Same question in {n} more objects →", ob_chat: "Chat about this object", ob_mehr: "more",
    ob_chat_leer: "No questions about this object yet. Example: «Why is the error log missing here?»",
    ob_chat_help: "The LLM sees this object's code, its findings and the run status, no table contents. Proposals only run when you click.",
    ob_quelle_fehlt: "No MS SQL source.", mehr: "More:",
    s2_lade: "Reading the source …", s2_db: "Database", s2_sum: "Selected", s2_none: "Select at least one database and one object type.",
    sel_db: "Databases", sel_art: "Object types",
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
    ram_geladen: "loaded", ram_aus: "not loaded", ram_datei: (gb) => `model ${gb} GB`, ram_gpu: (b, g) => `GPU ${b} / ${g} GB`,
    ram_t: (o, gtt) => `Refreshed every 3 minutes, every 10 seconds while the LLM is working. GPU: memory used on the whole GPU, according to the server.${gtt ? ` Plus ${gtt} GB of system memory the GPU also uses (GTT).` : ""} Ollama itself reports ${o} GB for the model; on GPUs with shared memory that is too low.`,
    ram_t_ohne: (o) => `Refreshed every 3 minutes, every 10 seconds while the LLM is working. Ollama reports ${o} GB for the model; on GPUs with shared memory that is too low. mAIgrate shows the real value with [llm] gpu_url.`,
    new_run: "New run",
    s1: "Source", s1_help: "Zip file with the exported MS SQL scripts.",
    upload: "Upload zip …", uploading: "uploading …", other_path: "Enter another path on the server",
    path_ph: "Path to zip or folder on the server", no_sources: "No zip file yet. Please upload one.",
    s2: "Databases and object types",
    s2_help: "Tick the databases (rows) and object types (columns) to translate. mAIgrate reads the whole source, so views and procedures know the tables of other databases.",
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
    welcome: ["Choose the project at the top. Create a new project under “Projects” with a zip file.", "Choose databases and object types.",
      "Start “Translate”. The overview shows per database and object type what works by rules, what needs the LLM, what is missing and where questions are open. Click a number for the objects, click an object for old and new code.",
      "Then “Deploy” with a sample and the “Object test”."],
    tabs: { uebersicht: "Overview", lauf: "Statements", objekttest: "Object test", bericht: "Report", fortschritt: "Progress", dateien: "Files" },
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
    art: { Tabelle: "Table", View: "View", Procedure: "Procedure", Function: "Function", Trigger: "Trigger", Synonym: "Synonym", Sequence: "Sequence", Skript: "Script", Paket: "SSIS package" },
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
  if (pid && !headers["X-Projekt"]) headers["X-Projekt"] = pid;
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

// Projekt: `pid` ist das gewählte, leer heisst «ohne Projekt». `jobs` sind nur seine Läufe.
let projekte = [], ohneProjekt = 0, pid = localStorage.getItem("projekt") || "", alleJobs = [];
let info = null, jobs = [], current = null, cache = {}, view = "start", group = "all";
let wantObjekt = new URLSearchParams(location.hash.slice(1)).get("objekt");
const form = { quelle: "", inhalt: null, dbOn: new Set(), artOn: new Set(), kind: "translate" };

// ---------------------------------------------------------------- Rahmen

// Ansichten: «Neuer Lauf» (Formular, laufende Läufe), «Ergebnisse» (Läufe nach Art, ein Lauf im Detail), «Einstellungen»
function shell(tab) {
  const t = T();
  $("#nav-projekte").textContent = t.pj.nav;
  $("#nav-start").textContent = t.nav_start;
  projKopf();
  $("#nav-ergebnisse").textContent = t.nav_results;
  $("#nav-einstellungen").textContent = t.nav_settings;
  $("#nav-nachlieferung").textContent = t.nav_nl;
  $("#nav-lineage").textContent = t.nav_lin;
  $("#nav-merkliste").textContent = t.nav_mk;
  $("#nav-todos").textContent = N().td.t;
  $("#nav-wissen").textContent = N().wi.t;
  $$("nav button").forEach((b) => b.classList.toggle("on", b.dataset.view === view));
  document.documentElement.lang = lang;
  if (view === "einstellungen") return renderSettings();
  if (view === "projekte") return renderProjekte();
  if (view === "nachlieferung") return renderNachlieferung();
  if (view === "lineage") return renderLineage();
  if (view === "merkliste") return renderMerkliste();
  if (view === "todos") return renderTodos(tab);
  if (view === "wissen") return tab ? renderWissen(...tab) : renderWissen();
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
  if (!notizFrei()) return;
  view = v;
  const j = id && alleJobs.find((x) => x.id === id);
  if (j) setProjekt(j.projekt);
  if (id) current = { id, tab, events: [] };
  shell(id ? undefined : tab);
}

async function loadInfo() {
  try {
    info = await api("/api/info");
    $("#conn").innerHTML = `<span class="dot ok"></span>${T().connected} · ${esc(info.praefix || "")} · ${esc(info.llm || "LLM " + T().off)}<span id="ram"></span>`; $("#conn").title = $("#conn").textContent;
    loadRam();
  } catch (e) { $("#conn").innerHTML = `<span class="dot bad"></span>${T().offline}`; }
}

// Speicher des LLM-Modells hinter dem Namen; nur bei Ollama. Alle 3 Minuten neu, solange das
// LLM arbeitet oder vor weniger als einer Minute gearbeitet hat alle 10 Sekunden. Ob es arbeitet,
// weiss der Dienst selbst; dafür fragt er Ollama nicht.
let ramZeit = 0;
async function ramTakt() {
  if (!info || !info.llm || document.hidden) return;
  let a;
  try { a = await api("/api/llm?kurz=1", {}, false); } catch (e) { return; }
  const aktiv = a.anfragen > 0 || (a.vor_s != null && a.vor_s < 60);
  if (Date.now() - ramZeit >= (aktiv ? 10000 : 180000)) loadRam();
}
async function loadRam() {
  const el = $("#ram");
  if (!el || !info || !info.llm || document.hidden) return;
  ramZeit = Date.now();
  let r;
  try { r = await api("/api/llm", {}, false); } catch (e) { el.textContent = ""; return; }
  if (!r) { el.textContent = ""; return; }
  const gb = (b) => (b / 1e9).toLocaleString(lang === "de" ? "de-CH" : "en", { maximumFractionDigits: 1 });
  // Belegt auf der GPU laut Server, sonst nur Modellgrösse und ob es geladen ist
  const k = (r.gpu || [])[0], teile = [];
  if (k) teile.push(T().ram_gpu(gb(k.vram_belegt), gb(k.vram_gesamt)));
  if (r.datei) teile.push(T().ram_datei(gb(r.datei)));
  teile.push(r.geladen ? T().ram_geladen : T().ram_aus);
  el.textContent = " · " + teile.join(", ");
  const o = r.bytes ? gb(r.bytes) : "?";
  el.title = k ? T().ram_t(o, k.gtt_belegt ? gb(k.gtt_belegt) : "") : T().ram_t_ohne(o);
  $("#conn").title = $("#conn").textContent;
}

// ---------------------------------------------------------------- Formular

async function loadProjekte() {
  const d = await api("/api/projekte");
  projekte = d.projekte; ohneProjekt = d.ohne_projekt;
  if (!P() && !(pid === "" && ohneProjekt && form.frei)) {
    // Erstes Mal: Projekt der zuletzt benutzten Quelle, sonst das mit dem neusten Lauf
    const alt = projVon(localStorage.getItem("quelle")), an = projekte.filter((p) => !p.archiviert);
    const p = alt || an.sort((x, y) => ((y.letzter || {}).id || 0) - ((x.letzter || {}).id || 0))[0];
    if (p) setProjekt(p.id); else { pid = ""; form.quelle = ""; }
  }
  if (P() && !form.quelle) form.quelle = projQuelle(P());
}
const P = () => projekte.find((p) => p.id === pid);
const projQuelle = (p) => ((p && p.quellen[0]) || {}).pfad || "";
const projVon = (quelle) => quelle && (projekte.find((p) => p.quellen.some((q) => q.pfad === quelle)) || projekte.find((p) => p.fruehere.includes(quelle)));
const projName = (id) => (projekte.find((p) => p.id === id) || { name: T().pj.ohne }).name;
// Eingaben, die je Projekt gelten
const lsP = (k) => localStorage.getItem(`${k}:${pid}`) || "";

// Projekt wechseln: alles, was zum alten gehört, aus dem Speicher nehmen
function setProjekt(id) {
  if (id === pid) return;
  pid = id;
  form.frei = !id;
  localStorage.setItem("projekt", id);
  if (current && current.timer) clearTimeout(current.timer);
  current = null; cache = {}; group = "all"; mkListen = [];
  Object.assign(form, { quelle: projQuelle(P()), inhalt: null, dbOn: new Set(), artOn: new Set() });
  Object.assign(lin, { quelle: "", dbs: [], arten: [], focus: null, db: null, g: null, lauf: null, pfeil: null, offen: new Set() });
  jobs = alleJobs.filter((j) => j.projekt === pid);
  mkApi().catch(() => {});
  projKopf();
}

// Auswahl oben in der Kopfzeile
function projKopf() {
  const el = $("#proj"), t = T().pj;
  el.title = t.wahl;
  const an = projekte.filter((p) => !p.archiviert || p.id === pid).sort((a, b) => natCmp(a.name, b.name));
  const html = an.map((p) => `<option value="${esc(p.id)}" ${p.id === pid ? "selected" : ""}>${esc(p.name)}</option>`).join("")
    + (pid ? "" : `<option value="" selected>${t.ohne}</option>`) + `<option value="*">${t.verwalten}</option>`;
  if (el.dataset.html !== html) { el.innerHTML = html; el.dataset.html = html; }
  el.value = pid;
}
$("#proj").onchange = (e) => {
  const id = e.target.value;
  if (id === "*") { e.target.value = pid; return go("projekte"); }
  if (!notizFrei()) { e.target.value = pid; return; }
  setProjekt(id);
  if (view === "projekte") view = "start";
  shell();
};

// Neue Zips, Läufe und Zähler nachladen, ohne das Formular neu zu zeichnen
async function refreshProjekte() {
  if (document.hidden || asking) return;
  const alt = JSON.stringify([projekte, ohneProjekt]), q = form.quelle;
  try { await loadProjekte(); } catch (e) { return; }
  if (JSON.stringify([projekte, ohneProjekt]) === alt) return;
  const sel = $("#proj");
  // Offene Auswahl nicht unter der Maus austauschen
  if (!(CSS.supports("selector(:open)") && sel.matches(":open"))) projKopf();
  if (view === "projekte" && !$("#pj-neu:focus-within")) renderProjekte();
  if (view === "start" && $("#q-info")) { if (q !== form.quelle) renderForm(); else $("#q-info").innerHTML = srcInfo(P()); }
}

// Name, Grösse und Datum der Quelle eines Projekts
function srcInfo(p) {
  const t = T().pj;
  return p ? p.quellen.map((q) => `<b title="${esc(q.pfad)}">${esc(q.name)}</b> <span class="muted">${[q.art === "ordner" ? t.ordner : q.bytes != null ? kb(q.bytes) : "", zeit(q.geaendert)].filter(Boolean).join(" · ")}</span>${q.vorhanden ? "" : ` <span class="pill warn">${t.fehlt}</span>`}`).join("<br>") : "";
}

async function projPost(id, b) {
  const r = await api("/api/projekte" + (id ? "/" + encodeURIComponent(id) : ""), { method: "POST", body: JSON.stringify(b) });
  await loadProjekte();
  return r.id;
}

// Zip hochladen: neues Projekt oder neue Fassung für `ersetzen`
let upZiel = null;
function hochladen(ersetzen, knopf, meldung, fertig) {
  if (ersetzen && !confirm(fmt(T().pj.ers_q, { n: projName(ersetzen) }))) return;
  upZiel = { ersetzen, knopf, meldung, fertig };
  $("#upload").click();
}
$("#upload").onchange = async (e) => {
  const f = e.target.files[0], z = upZiel;
  e.target.value = "";
  if (!f || !z) return;
  const text = z.knopf.textContent;
  z.meldung.textContent = ""; z.knopf.textContent = T().uploading; z.knopf.disabled = true;
  try {
    const r = await api(`/api/quellen?name=${encodeURIComponent(f.name)}${z.ersetzen ? "&ersetzen=1" : ""}`, { method: "POST", body: f, headers: z.ersetzen ? { "X-Projekt": z.ersetzen } : {} });
    await loadProjekte();
    if (r.projekt === pid) { form.quelle = projQuelle(P()); form.inhalt = null; lin.quelle = ""; lin.g = null; }
    z.fertig(r.projekt);
  } catch (err) { z.meldung.textContent = err.message; }
  z.knopf.textContent = text; z.knopf.disabled = false;
};

function renderProjekte() {
  const t = T(), l = t.pj;
  if (current && current.timer) clearTimeout(current.timer);
  history.replaceState(null, "", "#projekte");
  const reihe = (p) => {
    const j = p.letzter;
    return `<tr data-p="${esc(p.id)}" class="${p.id === pid ? "sel" : ""}"><td><button type="button" class="link" data-auf><b>${esc(p.name)}</b></button>${p.id === pid ? ` <span class="pill rev">${l.aktiv}</span>` : ""}</td>
      <td>${srcInfo(p)}</td><td class="num">${p.laeufe || "·"}</td>
      <td>${j ? `<button type="button" class="link" data-lauf="${j.id}">#${j.id} ${esc(t["k_" + j.kind] || j.kind)}</button> <span class="muted">${esc(t.status[j.status] || j.status)} · ${esc(zeit(j.erstellt))}</span>` : `<span class="muted">–</span>`}</td>
      <td class="num">${p.merkliste_offen || "·"}</td><td class="num">${p.nachlieferung_offen || "·"}</td>
      <td class="pj-a"><button type="button" class="link" data-um>${l.um}</button>${p.archiviert ? "" : `<button type="button" class="link" data-ers>${l.ers}</button>`}<button type="button" class="link" data-arch>${p.archiviert ? l.holen : l.arch}</button></td></tr>`;
  };
  const tab = (ps) => `<div class="scroll-x"><table class="pj"><thead><tr><th>${l.name}</th><th>${l.quelle}</th><th class="num">${l.laeufe}</th><th>${l.letzter}</th><th class="num">${l.mk}</th><th class="num">${l.nl}</th><th></th></tr></thead><tbody>${ps.map(reihe).join("")}</tbody></table></div>`;
  const s = [...projekte].sort((a, b) => natCmp(a.name, b.name)), an = s.filter((p) => !p.archiviert), ar = s.filter((p) => p.archiviert);
  $("#app").innerHTML = `<div class="card lin"><h2>${l.t}</h2><div class="help">${l.help}</div>
    ${an.length ? tab(an) : `<p class="muted">${l.keine}</p>`}
    ${ohneProjekt ? `<p><button type="button" class="link" id="pj-ohne">${l.ohne} (${ohneProjekt})</button> <span class="muted">${l.ohne_h}</span></p>` : ""}
    ${ar.length ? `<details><summary>${l.archt} (${ar.length})</summary>${tab(ar)}</details>` : ""}
    <div class="msg" id="pj-msg"></div>
    <div id="pj-neu"><h3>${l.neu}</h3><button type="button" class="btn" id="pj-up">${l.neu_zip}</button>
      <details><summary>${l.neu_pfad}</summary><form id="pj-form" class="row" style="gap:8px"><input type="text" id="pj-pfad" placeholder="${t.path_ph}"><button class="btn2" type="submit">${l.anlegen}</button></form></details></div></div>`;
  const msg = $("#pj-msg"), tu = async (f) => { msg.textContent = ""; try { await f(); } catch (e) { msg.textContent = e.message; } };
  const oeffne = (id) => { setProjekt(id); go("start"); };
  $$("[data-p]").forEach((tr) => {
    const id = tr.dataset.p, p = projekte.find((x) => x.id === id), on = (k, f) => { const b = $(`[data-${k}]`, tr); if (b) b.onclick = () => f(b); };
    on("auf", () => oeffne(id));
    on("lauf", (b) => go("ergebnisse", Number(b.dataset.lauf)));
    on("um", () => tu(async () => { const n = prompt(l.um_q, p.name); if (n && n.trim() !== p.name) { await projPost(id, { name: n }); projKopf(); renderProjekte(); } }));
    on("arch", () => tu(async () => { await projPost(id, { archiviert: !p.archiviert }); projKopf(); renderProjekte(); }));
    on("ers", (b) => hochladen(id, b, msg, () => renderProjekte()));
  });
  $("#pj-up").onclick = (e) => hochladen(null, e.target, msg, oeffne);
  $("#pj-form").onsubmit = (e) => { e.preventDefault(); tu(async () => oeffne(await projPost("", { quelle: $("#pj-pfad").value }))); };
  if ($("#pj-ohne")) $("#pj-ohne").onclick = () => { setProjekt(""); go("ergebnisse"); };
}

function renderForm() {
  const t = T();
  const k = form.kind;
  $("#formcard").innerHTML = `<h2>${t.new_run}</h2>
    <div class="step"><div class="step-h"><span class="num">1</span>${t.s1}</div>
      <div class="help">${t.s1_help}</div>
      <div id="q-info">${srcInfo(P()) || `<span class="muted">${projekte.length ? t.pj.waehlen : t.pj.keine}</span>`}</div>
      <div class="row" style="gap:14px;margin-top:8px">${P() ? `<button class="btn2" id="up-btn" type="button">${t.pj.ers}</button>` : ""}<button class="link" id="to-pj" type="button">${t.pj.verwalten}</button></div>
      <div class="msg" id="up-msg"></div></div>
    <div class="step"><div class="step-h"><span class="num">2</span>${t.s2}</div>
      <div class="help">${t.s2_help}</div><div id="inhalt"></div>
      <button class="link" id="to-lin" type="button">${t.li.open}</button>
      <details id="adv" ${lsP("nur") || lsP("ohne") ? "open" : ""}><summary>${t.advanced}</summary>
        <div class="help">${t.adv_help}</div>
        <div class="grid2"><label>${t.only}<textarea id="nur" rows="2">${esc(lsP("nur") || "")}</textarea></label>
        <label>${t.without}<textarea id="ohne" rows="2">${esc(lsP("ohne") || "")}</textarea></label></div></details></div>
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
  loadInhalt();
}

function wireForm() {
  if ($("#up-btn")) $("#up-btn").onclick = (e) => hochladen(pid, e.target, $("#up-msg"), () => renderForm());
  $("#to-pj").onclick = () => go("projekte");
  $$("input[name=kind]").forEach((r) => r.onchange = () => { form.kind = r.value; $("#opts").hidden = !(r.value === "deploy" || r.value === "test");
    $("#o-deploy").hidden = r.value !== "deploy"; $("#o-test").hidden = r.value !== "test"; updateFull(); });
  $$("input[name=what], #vs, #ps, #ts, #dry").forEach((x) => { x.oninput = updateFull; x.onchange = updateFull; });
  $("#go").onclick = submit;
  $("#to-lin").onclick = () => { linAusFormular(); go("lineage"); };
  updateFull();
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
  const quelle = form.quelle;
  if (!quelle) { $("#form-msg").textContent = t.need_source; return; }
  const lines = (id) => $(id).value.split("\n").map((s) => s.trim()).filter(Boolean);
  const nur = lines("#nur");
  const ohne = lines("#ohne");
  const req = { kind: form.kind, projekt: pid, quelle, nur, ohne };
  // Auswahl: alles gewählt = keine Einschränkung
  if (form.inhalt && form.inhalt.src === quelle) {
    if (!form.dbOn.size || !form.artOn.size) { $("#form-msg").textContent = t.s2_none; return; }
    if (form.dbOn.size < form.inhalt.dbs.length) req.datenbanken = [...form.dbOn];
    if (form.artOn.size < form.inhalt.arten.length) req.arten = [...form.artOn];
  }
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
  localStorage.setItem(`nur:${pid}`, $("#nur").value);
  localStorage.setItem(`ohne:${pid}`, $("#ohne").value);
  try {
    const r = await api("/api/jobs", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(req) });
    await loadJobs();
    go("ergebnisse", r.id, "fortschritt");
  } catch (e) { $("#form-msg").textContent = e.message; }
}

// ---------------------------------------------------------------- Liste der Läufe

async function loadJobs() {
  try { alleJobs = (await api("/api/jobs")).map((j) => Object.assign(j, { projekt: j.request.projekt || "" })); } catch (e) { return; }
  jobs = alleJobs.filter((j) => j.projekt === pid);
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
    ${j.projekt !== pid ? `<div class="r">${t.pj.fremd}: ${esc(projName(j.projekt))}</div>` : ""}
    <div class="q" title="${esc(j.request.quelle)}">${esc(q)}${scope} · ${esc(zeit(j.erstellt))} · ${esc(dauer(j.gestartet, j.beendet))}</div></li>`;
}

function renderJobs() {
  const t = T();
  const wire = (el) => $$("li[data-id]", el).forEach((li) => li.onclick = () => {
    const id = Number(li.dataset.id);
    if (view === "ergebnisse") openJob(id); else go("ergebnisse", id);
  });
  if (view === "start") {
    // Die Warteschlange gilt für alle Projekte, darum hier auch die Läufe der anderen
    const act = alleJobs.filter((j) => j.status === "läuft" || j.status === "wartet");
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

const TABS = ["uebersicht", "fortschritt", "lauf", "objekttest", "bericht", "dateien"];
// Alte Links (#tab=gesamt, objekte, chat) zeigen die Übersicht
const tabAlt = (k) => (["gesamt", "objekte", "chat"].includes(k) ? "uebersicht" : k);
const tabsFor = (j) => TABS.filter((k) => (k !== "lauf" || ["deploy", "check"].includes(j.request.kind)) && (k !== "objekttest" || j.request.kind === "test"));

async function openJob(id, tab) {
  if (current && current.timer) clearTimeout(current.timer);
  current = { id, events: [], tab: tabAlt(tab), job: null };
  cache = {};
  ui.sel = null; ui.list = []; ui.idx = -1;
  $$("#jobs li").forEach((li) => li.classList.toggle("sel", Number(li.dataset.id) === id));
  $("#main").innerHTML = `<div class="card"><div id="jobhead"></div><div class="tabs" id="tabs"></div><div id="tab"></div></div>`;
  await poll();
  if (!current.job) return;
  const running = current.job.status === "läuft" || current.job.status === "wartet";
  const ok = tabsFor(current.job);
  if (!current.tab || !ok.includes(current.tab)) current.tab = running ? "fortschritt" : "uebersicht";
  // Hauptansicht vorne, der Rest klein unter «Mehr»
  const haupt = running ? ["uebersicht", "fortschritt"] : ["uebersicht"];
  $("#tabs").innerHTML = haupt.map((k) => `<button data-tab="${k}">${T().tabs[k]}</button>`).join("")
    + `<span class="mehr"><span class="muted">${T().mehr}</span>${ok.filter((k) => !haupt.includes(k)).map((k) => `<button data-tab="${k}">${T().tabs[k]}</button>`).join("")}</span>`;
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
  if (was && !running) { cache = {}; loadJobs(); openJob(id, "uebersicht"); return; }
  if (running) current.timer = setTimeout(poll, 1000);
}

function renderHead() {
  const t = T(), j = current.job, r = j.request;
  const opts = [];
  if (r.datenbanken && r.datenbanken.length) opts.push(`${t.sel_db}: ${r.datenbanken.join(", ")}`);
  if (r.arten && r.arten.length) opts.push(`${t.sel_art}: ${r.arten.map((a) => t.art[a] || a).join(", ")}`);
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
    ${j.fehler ? `<p class="bad">${esc(j.fehler)}</p>` : ""}
    ${r.kind === "translate" || j.status === "fertig" ? `<button class="link" id="run-lin" type="button">${t.li.run} →</button>${r.kind === "test" ? "" : ` · <button class="link" id="run-linz" type="button">${t.li.runz} →</button>`}` : ""}`;
  const rz = $("#run-linz");
  if (rz) rz.onclick = () => { linSetzen(r.quelle, r.datenbanken, r.arten, null, "ziel", j.id); go("lineage"); };
  const rl = $("#run-lin");
  if (rl) rl.onclick = () => { linSetzen(r.quelle, r.datenbanken, r.arten); go("lineage"); };
  const c = $("#cancel");
  if (c) c.onclick = async () => { await api(`/api/jobs/${j.id}`, { method: "DELETE" }); loadJobs(); poll(); };
}

function showTab(k) {
  k = tabAlt(k);
  current.tab = k;
  if (k !== "uebersicht") layoutBreit(false);
  // Die Übersicht schreibt Auswahl und Objekt selbst in die Adresse
  if (k !== "uebersicht") history.replaceState(null, "", `#lauf=${current.id}&tab=${k}`);
  $$("#tabs button").forEach((b) => b.classList.toggle("on", b.dataset.tab === k));
  ({ uebersicht: renderUebersicht, lauf: renderRun, objekttest: renderTest, bericht: renderReport,
     fortschritt: renderProgress, dateien: renderFiles })[k]();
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


// Code zu Rückfragen (U9, U16): MS SQL neben Teradata, farbig, mit Vorschau je Antwort.
// B: dritte Spalte im Chat (eine Stelle, ‹ › blättert). C: eigene Ansicht mit allen Stellen.
const stCache = {};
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


const legende = () => { const l = T().cv_leg; return `<span class="leg"><i class="c-rot"></i>${l.rot} <i class="c-gruen"></i>${l.gruen} <i class="c-gelb"></i>${l.gelb} <i class="c-grau"></i>${l.grau}</span>`; };
const modeBtns = (q, mode) => `<span class="modes">${T().cv_vorschau} ${MODES(q).map((m) => `<button type="button" class="btn2 ${m === mode ? "on" : ""}" data-mode="${m}">${T().cv_modes[m]}</button>`).join("")}</span>`;


// C: alle Stellen einer Rückfrage, mit Filter und Entscheid

// ---------------------------------------------------------------- Übersicht und Objektseite
// Ablauf: Übersicht nach Datenbank und Objekttyp → Klick auf eine Zahl zeigt die Objekte →
// Klick auf ein Objekt zeigt den Code alt und neu, farbig, mit Befunden, Rückfragen und Chat.

const ui = { sel: null, list: [], idx: -1, mode: {}, chatBusy: false };
const escRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const hasWord = (line, w) => new RegExp(`(^|[^\\w$#])${escRe(w)}($|[^\\w$#])`, "i").test(line);
const kurzName = (m) => m.replace(/\s*\(.*\)\s*$/, "").split(".").pop();
// Schlüssel eines Objekts wie in der Stellen-API (Quellname) und im Chat (Zielname)
const quellKey = (r) => (r.art === "Skript" ? r.name : `${r.sdb}.${r.sname}`).toUpperCase();
const zielKey = (r) => (r.art === "Skript" ? r.name : `${r.db}.${r.name}`);

// Welche Rückfrage betrifft welches Objekt?
function fragenZuordnen(rows, fragen) {
  rows.forEach((r) => { r.fragen = []; });
  for (const q of fragen) {
    let hit;
    if (q.art === "aufruf") {
      const re = new RegExp(`\\bEXEC(UTE)?\\s+[\\w\\[\\].$#]*\\b${escRe(q.name)}\\b`, "i");
      const note = ("Aufruf " + q.name + " ").toUpperCase();
      hit = (r) => (r.quelle && re.test(r.quelle)) || r.notes.some((n) => n.toUpperCase().startsWith(note))
        || r.missing.some((m) => /\(Procedure\)/.test(m) && kurzName(m).toUpperCase() === q.name.toUpperCase());
    } else if (q.art === "fehlt") {
      const k = kurzName(q.name);
      hit = (r) => r.missing.some((m) => hasWord(m, k));
    } else {
      const obj = q.id.slice(q.id.indexOf(":") + 1);
      hit = (r) => zielKey(r).toUpperCase() === obj;
    }
    const rs = rows.filter(hit);
    rs.forEach((r) => r.fragen.push(q));
    q.anzahl = rs.length;
  }
}

async function renderUebersicht() {
  const t = T(), o = t.ov, el = $("#tab");
  layoutBreit(false);
  el.innerHTML = `<p class="muted">${t.loading}</p>`;
  const [data, chat] = await Promise.all([loadRows(), api(`/api/jobs/${current.id}/chat`).catch(() => ({ fragen: [], verlauf: [], llm: false }))]);
  if (current.tab !== "uebersicht") return;
  if (!data) { el.innerHTML = `<p class="muted">${t.no_report}</p>`; return; }
  current.chat = chat;
  const { rows, run, test, dry } = data;
  fragenZuordnen(rows, chat.fragen);
  const cols = [["total", o.total, ""], ["rule", o.rule, "st-Ok"], ["llm", o.llm, "st-Warnung"], ["miss", o.miss, "st-Manuell"]];
  const runCols = run ? [["ok_rule", o.ok_rule, "st-Ok"], ["ok_llm", o.ok_llm, "st-Ok"], ["rev", o.rev, "st-Hinweis"], ["bad", o.bad, "bad"], ["skip", o.skip, "muted"]] : [];
  const testCols = test ? [["t_ok", o.t_ok, "st-Ok"], ["t_bad", o.t_bad, "bad"]] : [];
  const all = [...cols, ...runCols, ...testCols, ["fragen", t.ue_fragen, "st-Warnung"]];
  const dbs = [...new Set(rows.map((r) => r.sdb))];
  const artenVon = (db) => ARTEN.filter((a) => rows.some((r) => r.sdb === db && r.art === a))
    .concat([...new Set(rows.filter((r) => r.sdb === db).map((r) => r.art))].filter((a) => !ARTEN.includes(a)));
  const cell = (db, art, c, cls) => {
    const n = rows.filter((r) => (!db || r.sdb === db) && (!art || r.art === art) && CATS[c].f(r)).length;
    const k = art === "Tabelle" && c === "llm" ? "st-Hinweis" : cls;
    const on = ui.sel && ui.sel.db === db && ui.sel.art === art && ui.sel.c === c && !ui.sel.frage ? " on" : "";
    return n ? `<td class="num"><button class="cell ${k}${on}" data-db="${esc(db)}" data-art="${esc(art)}" data-c="${c}">${n}</button></td>` : `<td class="num muted">·</td>`;
  };
  const line = (db, art, cls) => `<tr class="${cls}"><td>${art ? `<span class="ue-art">${esc(t.art[art] || art)}</span>` : db ? `<b>${esc(db)}</b>` : o.sum}</td>
    ${all.map(([c, , k]) => cell(db, art, c, k)).join("")}</tr>`;
  const body = dbs.map((db) => line(db, "", "ue-db") + artenVon(db).map((a) => line(db, a, "")).join("")).join("") + (dbs.length > 1 ? line("", "", "sum") : "");
  const ab = (current.job.zusammenfassung || {}).lauf;
  el.innerHTML = `${dry ? `<p class="box-warn">${o.planned}</p>` : ""}${ab && ab.abgebrochen ? `<p class="bad">${t.aborted}: ${esc(ab.abgebrochen)}</p>` : ""}
    <div class="help">${t.ue_help}</div>
    <div class="scroll-x"><table class="ov ue"><thead>
      <tr><th></th><th colspan="4" class="band b-trans">${o.trans}</th>${run ? `<th colspan="5" class="band b-dep">${o.deploy}</th>` : ""}${test ? `<th colspan="2" class="band b-test">${o.test}</th>` : ""}<th></th></tr>
      <tr><th>${t.ue_db}</th>${all.map(([, l]) => `<th class="num">${l}</th>`).join("")}</tr></thead>
    <tbody>${body}</tbody></table></div>
    <div id="ue-list"></div>`;
  $$("#tab .cell").forEach((b) => b.onclick = () => { ui.sel = { db: b.dataset.db, art: b.dataset.art, c: b.dataset.c }; renderUebersicht(); });
  // Auswahl aus der Adresse nur für denselben Lauf
  const h0 = new URLSearchParams(location.hash.slice(1));
  const h = Number(h0.get("lauf")) === current.id ? h0 : new URLSearchParams();
  if (!ui.sel && h.get("c")) ui.sel = { db: h.get("db") || "", art: h.get("art") || "", c: h.get("c"), frage: h.get("frage") || null };
  const want = h.get("objekt") || wantObjekt;
  wantObjekt = null;
  if (ui.sel) drawListe(rows); else hashUe();
  if (want) {
    // Ohne gewählte Zahl: das Objekt in der Liste aller Objekte öffnen
    if (!ui.sel) { ui.sel = { db: "", art: "", c: "total" }; ui.list = rows; }
    const pool = ui.sel ? ui.list : rows;
    let i = pool.findIndex((r) => zielKey(r).toUpperCase() === want.toUpperCase());
    if (i < 0) { ui.list = rows; ui.sel = ui.sel || { db: "", art: "", c: "total" }; i = rows.findIndex((r) => zielKey(r).toUpperCase() === want.toUpperCase()); }
    if (i >= 0) return openObjekt(i);
  }
}

function hashUe(objekt) {
  const s = ui.sel || {};
  const p = new URLSearchParams({ lauf: current.id, tab: "uebersicht" });
  if (s.c) { p.set("db", s.db || ""); p.set("art", s.art || ""); p.set("c", s.c); }
  if (s.frage) p.set("frage", s.frage);
  if (objekt) p.set("objekt", objekt);
  history.replaceState(null, "", "#" + p.toString());
}

function selLabel() {
  const t = T(), o = t.ov, s = ui.sel;
  const label = { total: o.total, rule: o.rule, llm: o.llm, miss: o.miss, ok_rule: o.ok_rule, ok_llm: o.ok_llm, rev: o.rev, bad: o.bad, skip: o.skip, t_ok: o.t_ok, t_bad: o.t_bad, fragen: t.ue_fragen }[s.c] || s.c;
  const q = s.frage && current.chat ? current.chat.fragen.find((x) => x.id === s.frage) : null;
  return [s.db || o.sum, s.art ? t.art[s.art] || s.art : "", q ? q.titel : label].filter(Boolean).join(" › ");
}

function drawListe(rows) {
  const t = T(), s = ui.sel;
  ui.list = rows.filter((r) => (!s.db || r.sdb === s.db) && (!s.art || r.art === s.art) && CATS[s.c].f(r) && (!s.frage || r.fragen.some((q) => q.id === s.frage)));
  hashUe();
  const dep = ui.list.some((r) => r.dep), tst = ui.list.some((r) => r.test), c = t.col;
  $("#ue-list").innerHTML = `<div class="drill"><div class="crumb"><b>${esc(selLabel())}</b> (${ui.list.length})
      ${s.frage ? ` · <button class="link" id="ue-ohne-frage" type="button">${t.ue_alle}</button>` : ""}</div>
    ${ui.list.length ? `<div class="scroll"><table><thead><tr><th>${c.kind}</th><th>${c.name}</th><th>${c.state}</th>${dep ? `<th>${c.deploy}</th>` : ""}${tst ? `<th>${t.test_t}</th>` : ""}
      <th>${t.ue_fragen}</th><th>${c.reason}</th></tr></thead><tbody class="objs">
      ${ui.list.slice(0, 2000).map((r, i) => `<tr class="click" data-i="${i}"${mk(mkZeile(r))}><td>${esc(t.art[r.art] || r.art)}</td><td>${esc(r.art === "Skript" ? r.name : r.sdb + "." + r.sname)}</td>
        <td class="${stCls(r)}">${esc(stand(r.art, r.status))}</td>${dep ? `<td>${depText(r)}</td>` : ""}
        ${tst ? `<td>${r.test ? (r.test.ok ? `<span class="st-Ok">ok</span>` : `<span class="bad">${t.kp.t_err}</span>`) : ""}</td>` : ""}
        <td class="num">${r.fragen.length ? `<span class="pill warn">${r.fragen.length}</span>` : ""}</td>
        <td class="muted">${esc((r.gruende[0] || "") + (r.gruende.length > 1 ? ` (+${r.gruende.length - 1})` : ""))}</td></tr>`).join("")}</tbody></table></div>`
      : `<p class="muted">${t.ue_leer}</p>`}</div>`;
  const b = $("#ue-ohne-frage"); if (b) b.onclick = () => { ui.sel.frage = null; drawListe(rows); };
  $$("#ue-list tbody.objs tr").forEach((tr) => tr.onclick = () => openObjekt(Number(tr.dataset.i)));
}

function layoutBreit(on) { const l = $(".layout"); if (l) l.classList.toggle("breit", on); }

// Zeile im Ziel-Code: die gleiche Zeile wie im Ausschnitt, nächste zur erwarteten Stelle
function zeileFinden(lines, text, erwartet) {
  const t = (text || "").trim();
  let best = -1;
  lines.forEach((l, i) => { if (l.trim() === t && (best < 0 || Math.abs(i - erwartet) < Math.abs(best - erwartet))) best = i; });
  return best >= 0 ? best : null;
}

// Markierungen für den ganzen Code eines Objekts
function markierungen(r, srcL, tgtL, stellen) {
  const fx = { src: new Map(), tgt: new Map(), ins: new Map() };
  const setze = (m, i, cls) => { if (i == null || i < 0) return; const prio = { "c-rot": 3, "c-gruen": 2, "c-gelb": 1 }; const alt = m.get(i); if (!alt || prio[cls.split(" ")[0]] >= prio[alt.split(" ")[0]]) m.set(i, cls); };
  // fehlende Objekte: gelb, wo der Name steht
  const namen = [...new Set(r.missing.map(kurzName))];
  srcL.forEach((l, i) => { if (namen.some((n) => hasWord(l, n))) setze(fx.src, i, "c-gelb"); });
  tgtL.forEach((l, i) => {
    if (namen.some((n) => hasWord(l, n))) setze(fx.tgt, i, "c-gelb");
    if (/--\s*TODO/i.test(l)) setze(fx.tgt, i, "c-gelb");
  });
  // Fehler aus Teradata oder Objekttest: rot, wo ein Name aus der Meldung steht
  const errs = [r.dep && r.dep.state === "bad" ? r.dep.err : "", r.test && !r.test.ok ? r.test.err : ""].filter(Boolean).join(" ");
  const tok = [...errs.matchAll(/'([^']{3,})'/g)].map((m) => m[1].split(".").pop()).filter((x) => /^[\w$#]+$/.test(x));
  if (tok.length) tgtL.forEach((l, i) => { if (tok.some((x) => hasWord(l, x))) setze(fx.tgt, i, "c-rot"); });
  // Rückfragen: Stellen mit Vorschau je Antwort
  for (const { q, sts } of stellen) {
    const mode = ui.mode[q.id] || "heute", short = kurzName(q.name || "");
    for (const st of sts) {
      const qm = st.quelle.mark;
      for (let k = qm[0]; k <= qm[1]; k++) setze(fx.src, st.quelle.start - 1 + k, mode === "weglassen" ? "c-rot" : "c-gelb");
      const stmt = st.quelle.zeilen.slice(qm[0], qm[1] + 1).map((x) => x.trim()).join(" ");
      const z = st.ziel;
      if (z.mark) {
        const i = zeileFinden(tgtL, z.zeilen[z.mark[0]], z.start - 1 + z.mark[0]);
        if (i == null) continue;
        if (mode === "heute") setze(fx.tgt, i, "c-gelb");
        else if (mode === "weglassen") setze(fx.tgt, i, "c-rot c-weg");
        else if (mode === "nachliefern") setze(fx.tgt, i, "c-gruen");
        else {
          const ersatz = (ui.ersatz && ui.ersatz[q.id]) || "";
          const neu = ersatz ? (q.objektart === "Function" ? ersetzeFunc(tgtL[i], short, ersatz) : ersetzeObj(tgtL[i], short, ersatz)) : null;
          setze(fx.tgt, i, "c-rot c-weg");
          fx.ins.set(i, [...(fx.ins.get(i) || []), { text: neu ?? (ersatz ? tgtL[i] : T().cv_ersatz_leer), cls: "c-gruen" }]);
        }
      } else if (z.anker != null) {
        const i = zeileFinden(tgtL, z.zeilen[z.anker], z.start - 1 + z.anker);
        if (i == null) continue;
        const add = (text, cls) => fx.ins.set(i, [...(fx.ins.get(i) || []), { text, cls }]);
        if (mode === "heute") add(T().cv_offen + stmt, "c-gelb c-virt");
        else if (mode === "weglassen") add(T().cv_entf + stmt, "c-rot c-weg c-virt");
        else if (mode === "nachliefern" && st.call) add("  " + st.call, "c-gruen");
      }
    }
  }
  return fx;
}

function codeTabelle(lines, marks, ins) {
  const row = (n, text, cls) => `<tr class="${cls || ""}"><td class="ln">${n}</td><td class="lc">${esc(text) || " "}</td></tr>`;
  return `<table class="code-t">${lines.map((l, i) => row(i + 1, l, marks.get(i)) + ((ins && ins.get(i)) || []).map((x) => row("", x.text, x.cls)).join("")).join("")}</table>`;
}

async function openObjekt(idx) {
  const t = T(), el = $("#tab");
  ui.idx = idx;
  const r = ui.list[idx];
  if (!r) return renderUebersicht();
  layoutBreit(true);
  hashUe(zielKey(r));
  if (r.art === "Skript" && r.quelle == null) {
    try { const d = await api(`/api/jobs/${current.id}/quelltext?datei=${encodeURIComponent(r.loc.file)}`); r.quelle = d.text; } catch (e) { r.quelle = ""; }
  }
  // Stellen der Rückfragen mit Code, nur dieses Objekt
  const stellen = [];
  for (const q of r.fragen.filter(hatCode)) {
    try {
      const d = await stellenLaden(current.id, q);
      stellen.push({ q, sts: d.stellen.filter((s) => s.objekt.toUpperCase() === quellKey(r)), d });
    } catch (e) { /* ohne Vorschau */ }
  }
  if (ui.idx !== idx || current.tab !== "uebersicht") return;
  const srcL = (r.quelle || "").split("\n"), tgtL = (r.ziel || "").split("\n");
  const fx = markierungen(r, srcL, tgtL, stellen);
  const befund = (g) => {
    const cls = /^(Teradata|Objekttest)/.test(g) ? "c-rot" : /^(fehlt|LLM|offen)|fehlt:/.test(g) || /^Zeile \d+ (fehlt|offen)/.test(g) ? "c-gelb" : "";
    return `<li class="${cls}">${esc(g)}</li>`;
  };
  const fragen = r.fragen.map((q) => {
    const mode = ui.mode[q.id] || "heute";
    const st = stellen.find((s) => s.q === q);
    const [kurz, ...rest] = (q.text || "").split("\n\n");
    return `<div class="q q-${esc(q.art)}" data-q="${esc(q.id)}"><b>${esc(q.titel)}</b><p class="qtext">${esc(kurz)}</p>
      ${rest.length ? `<details><summary>${t.ob_mehr}</summary><p class="qtext">${esc(rest.join("\n\n"))}</p></details>` : ""}
      ${hatCode(q) && st && st.sts.length ? `<div class="cv-bar">${modeBtns(q, mode)}</div>` : ""}
      <div class="qopts">${q.optionen.map((o, k) => `<div class="qopt">${o.eingabe ? `<input data-in="${k}" placeholder="${esc(o.eingabe_label || t.chat_in[o.eingabe] || "")}" value="${esc((o.eingabe === "sql" || o.eingabe === "target") && ui.ersatz ? ui.ersatz[q.id] || "" : "")}">` : ""}
        <button type="button" data-o="${k}">${esc(o.label)}</button></div>`).join("")}
        ${current.chat.llm && q.erklaeren ? `<div class="qopt"><button type="button" class="btn2" data-erk="1">${t.chat_erk}</button></div>` : ""}</div>
      ${q.anzahl > 1 ? `<button type="button" class="link" data-weitere="1">${fmt(t.ob_weitere, { n: q.anzahl - 1 })}</button>` : ""}</div>`;
  }).join("");
  const n = ui.list.length;
  el.innerHTML = `<div class="ob-nav"><button type="button" class="link" id="ob-back">${t.ob_back}: ${esc(selLabel())}</button>
      <span class="ob-step"><button type="button" class="btn2" data-step="-1" ${idx ? "" : "disabled"}>‹</button> ${fmt(t.ob_von, { i: idx + 1, n })}
      <button type="button" class="btn2" data-step="1" ${idx < n - 1 ? "" : "disabled"}>›</button></span></div>
    <h3${mk(mkZeile(r))}>${esc(t.art[r.art] || r.art)} ${esc(r.art === "Skript" ? r.name : r.sdb + "." + r.sname)} <span class="${stCls(r)}">${esc(stand(r.art, r.status))}</span>
      ${r.dep ? " · " + depText(r) : ""} <small class="muted">→ ${esc(r.db)}.${esc(r.art === "Skript" ? "" : r.name)}</small>
      <button type="button" class="link" id="ob-lin">${t.li.obj} →</button> · <button type="button" class="link" id="ob-linz">${t.li.objz} →</button></h3>
    <div id="ob-bs"></div>
    <div class="ob-grid"><div class="ob-code">
      <div class="cv-bar">${legende()}</div>
      <div class="diff"><div class="dside"><div class="dh">${t.cv_ms}</div><div class="dcode ob-pane" id="ob-src"${mk(Object.assign(mkZeile(r), { seite: "MS SQL" }))}>${r.quelle ? codeTabelle(srcL, fx.src) : `<p class="muted" style="padding:6px">${t.ob_quelle_fehlt}</p>`}</div></div>
        <div class="dside"><div class="dh">${t.cv_td}</div><div class="dcode ob-pane" id="ob-tgt"${mk(Object.assign(mkZeile(r), { seite: "Teradata" }))}>${codeTabelle(tgtL, fx.tgt, fx.ins)}</div></div></div></div>
    <div class="ob-side">
      <h4>${t.ob_befunde}</h4>${r.gruende.length ? `<ul class="befunde">${r.gruende.map(befund).join("")}</ul>` : `<p class="muted">${t.ob_keine}</p>`}
      ${r.art === "Tabelle" && r.status === "Warnung" ? `<div class="box-info">${t.tbl_note}</div>` : ""}
      ${r.dep && r.dep.review && r.dep.review.length ? `<div class="box-info"><b>${t.rev_t}</b><ul>${r.dep.review.map((b) => `<li>${esc(b)}</li>`).join("")}</ul></div>` : ""}
      ${fragen ? `<h4>${t.ob_fragen}</h4>${fragen}` : ""}<p id="obmsg"></p>
      <h4>${t.ob_chat}</h4><div id="ob-chat"></div></div></div>`;
  // Neues Objekt: oben beginnen, auch wenn die Liste weit unten stand
  const neu = `${current.id}:${zielKey(r)}`;
  if (ui.gezeigt !== neu) { ui.gezeigt = neu; scrollTo(0, 0); }
  // erste Markierung sichtbar machen
  for (const id of ["#ob-src", "#ob-tgt"]) {
    const p = $(id), m = p && p.querySelector("tr.c-rot, tr.c-gelb, tr.c-gruen");
    if (m) p.scrollTop = Math.max(0, m.offsetTop - 80);
  }
  const qid = r.art === "Skript" ? r.loc.file : `${r.sdb}.${r.sschema || "dbo"}.${r.sname}`.toUpperCase();
  bsZeigen($("#ob-bs"), current.job.request.quelle, qid, true);
  $("#ob-lin").onclick = () => {
    const q = current.job.request;
    linSetzen(q.quelle, q.datenbanken, q.arten, qid);
    go("lineage");
  };
  $("#ob-linz").onclick = () => {
    const q = current.job.request;
    linSetzen(q.quelle, q.datenbanken, q.arten, r.art === "Skript" ? r.loc.file : `${r.db}.${r.name}`.toUpperCase(), "ziel", q.kind === "test" ? null : current.id);
    go("lineage");
  };
  $("#ob-back").onclick = () => { ui.gezeigt = null; hashUe(); renderUebersicht().then(() => { const l = $("#ue-list"); if (l) l.scrollIntoView({ block: "start" }); }); };
  $$(".ob-step [data-step]").forEach((b) => b.onclick = () => openObjekt(idx + Number(b.dataset.step)));
  $$(".ob-side .q").forEach((card) => {
    const q = r.fragen.find((x) => x.id === card.dataset.q);
    card.querySelectorAll("[data-mode]").forEach((b) => b.onclick = () => { ui.mode[q.id] = b.dataset.mode; openObjekt(idx); });
    card.querySelectorAll("[data-in]").forEach((i) => i.oninput = () => {
      const o = q.optionen[Number(i.dataset.in)];
      if (o.eingabe === "sql" || o.eingabe === "target") { ui.ersatz = ui.ersatz || {}; ui.ersatz[q.id] = i.value.trim(); }
    });
    card.querySelectorAll("[data-in]").forEach((i) => i.onchange = () => { if ((ui.mode[q.id] || "") === "ersetzen") openObjekt(idx); });
    card.querySelectorAll("[data-o]").forEach((b) => b.onclick = async () => {
      const o = q.optionen[Number(b.dataset.o)], a = Object.assign({}, o.aktion);
      if (o.eingabe) {
        const v = card.querySelector(`[data-in="${b.dataset.o}"]`).value.trim();
        if (!v && (o.eingabe === "sql" || o.eingabe === "target")) { $("#obmsg").innerHTML = `<span class="bad">${t.chat_need}</span>`; return; }
        if (v) a[o.eingabe] = v;
      }
      try {
        const res = await api(`/api/jobs/${current.id}/chat/aktion`, { method: "POST", body: JSON.stringify({ aktion: a, frage: q.id }) });
        if (res.lauf) loadJobs();
        current.chat = await api(`/api/jobs/${current.id}/chat`);
        fragenZuordnen(cache.rows.rows, current.chat.fragen);
        openObjekt(idx);
      } catch (e) { $("#obmsg").innerHTML = `<span class="bad">${esc(e.message)}</span>`; }
    });
    const erk = card.querySelector("[data-erk]"); if (erk) erk.onclick = () => objChatSenden(r, q.erklaeren);
    const w = card.querySelector("[data-weitere]"); if (w) w.onclick = () => { ui.sel = { db: "", art: "", c: "fragen", frage: q.id }; renderUebersicht(); };
  });
  objChat(r);
}

// Chat zum Objekt: Verlauf mit diesem Objekt, Fragen gehen mit dem Code ans LLM
function objChat(r) {
  const t = T(), box = $("#ob-chat");
  if (!box) return;
  const key = zielKey(r);
  const v = (current.chat.verlauf || []).map((m, i) => ({ m, i })).filter(({ m }) => m.objekt === key);
  box.innerHTML = `<div class="msgs">${v.map(({ m, i }) => `<div class="cmsg m-${esc(m.rolle)}"><div class="who">${esc(m.rolle === "benutzer" && m.name ? m.name : t.chat_who[m.rolle] || m.rolle)} <small class="muted">${zeit(m.zeit)}</small></div>
      <div class="txt">${esc(m.text)}</div>${(m.aktionen || []).map((a, k) => `<button type="button" class="act" data-m="${i}" data-a="${k}">${t.chat_do}: ${esc(actLabel(a))}</button>`).join("")}
      ${(m.wissen || []).length ? `<div class="cw">${N().wi.t}: ${m.wissen.map((w, k) => `<button type="button" class="link" data-wm="${i}" data-wk="${k}">${esc(w.titel)}${w.ort ? ` › ${esc(w.ort.split(" › ").pop())}` : ""}</button>`).join(" · ")}</div>` : ""}
      ${m.lauf ? `<button type="button" class="link" data-lauf="${m.lauf}">${t.chat_open} #${m.lauf}</button>` : ""}</div>`).join("")
      || `<p class="muted">${esc(current.chat.llm ? t.ob_chat_leer : t.chat_nollm)}</p>`}${ui.chatBusy ? `<div class="cmsg m-maigrate"><span class="pulse"></span> ${t.chat_think}</div>` : ""}</div>
    <form id="ob-chatf"><input id="ob-chatin" placeholder="${t.chat_ph}" autocomplete="off" ${ui.chatBusy ? "disabled" : ""}><button ${ui.chatBusy ? "disabled" : ""}>${t.chat_send}</button></form>
    <div class="help">${current.chat.llm ? t.ob_chat_help : ""}</div>`;
  const m = box.querySelector(".msgs"); m.scrollTop = m.scrollHeight;
  box.querySelectorAll(".act").forEach((b) => b.onclick = async () => {
    try {
      const res = await api(`/api/jobs/${current.id}/chat/aktion`, { method: "POST", body: JSON.stringify({ aktion: current.chat.verlauf[Number(b.dataset.m)].aktionen[Number(b.dataset.a)], frage: null }) });
      if (res.lauf) loadJobs();
      current.chat = await api(`/api/jobs/${current.id}/chat`);
      objChat(r);
    } catch (e) { $("#obmsg").innerHTML = `<span class="bad">${esc(e.message)}</span>`; }
  });
  box.querySelectorAll("[data-wm]").forEach((b) => b.onclick = () => { const w = current.chat.verlauf[Number(b.dataset.wm)].wissen[Number(b.dataset.wk)]; go("wissen", null, [w.bereich, w.pfad, w.ort]); });
  box.querySelectorAll("[data-lauf]").forEach((b) => b.onclick = () => { location.hash = `#lauf=${b.dataset.lauf}`; go("ergebnisse", Number(b.dataset.lauf)); });
  $("#ob-chatf").onsubmit = (ev) => { ev.preventDefault(); const x = $("#ob-chatin").value.trim(); if (x) objChatSenden(r, x); };
}

async function objChatSenden(r, text) {
  ui.chatBusy = true; objChat(r);
  try { await api(`/api/jobs/${current.id}/chat`, { method: "POST", body: JSON.stringify({ text, objekt: zielKey(r) }) }); } catch (e) { /* steht im Verlauf */ }
  ui.chatBusy = false;
  try { current.chat = await api(`/api/jobs/${current.id}/chat`); } catch (e) { /* alter Stand */ }
  if (current.tab === "uebersicht" && ui.list[ui.idx] === r) objChat(r);
}

// ---------------------------------------------------------------- Beschreibung eines Objekts
// Text mit Titeln (**…**), Listen und `Namen`. `anders`: Zeilen, die in der anderen Fassung stehen;
// was dort fehlt, bekommt die Klasse `cls`.
const bsInl = (x) => esc(x).replace(/`([^`]+)`/g, "<code>$1</code>").replace(/\*\*([^*]+)\*\*/g, "<b>$1</b>");
function bsHtml(text, anders, cls) {
  const inl = bsInl;
  let html = "", liste = "";
  const zu = (neu) => { if (liste !== neu) { html += (liste ? `</${liste}>` : "") + (neu ? `<${neu}>` : ""); liste = neu; } };
  for (const roh of text.split("\n")) {
    const z = roh.trim();
    if (!z) { zu(""); continue; }
    const c = anders && !anders.has(z.replace(/^\d+\.\s*/, "")) ? ` class="${cls}"` : "";
    const titel = z.match(/^\*\*([^*]+)\*\*$/), ul = z.match(/^[-*] (.*)$/), ol = z.match(/^\d+\. (.*)$/);
    if (titel) { zu(""); html += `<h5${c}>${inl(titel[1])}</h5>`; }
    else if (ul) { zu("ul"); html += `<li${c}>${inl(ul[1])}</li>`; }
    else if (ol) { zu("ol"); html += `<li${c}>${inl(ol[1])}</li>`; }
    else { zu(""); html += `<p${c}>${inl(z)}</p>`; }
  }
  zu("");
  return html;
}
const bsZeilen = (t) => new Set(t.split("\n").map((x) => x.trim().replace(/^\d+\.\s*/, "")));

// Beschreibung in `el` zeigen. `id` ist das Objekt der Quelle (MS SQL), auch auf der Zielseite.
// `zu`: fertige Beschreibung zugeklappt zeigen.
async function bsZeigen(el, quelle, id, zu) {
  if (!el) return;
  const t = T(), b = t.bs;
  let d, edit = false;
  const url = `/api/beschreibung?quelle=${encodeURIComponent(quelle)}&id=${encodeURIComponent(id)}`;
  const tu = async (tat, mehr) => {
    try { d = await api("/api/beschreibung", { method: "POST", body: JSON.stringify(Object.assign({ quelle, id, tat }, mehr)) }); edit = false; male(); }
    catch (e) { const m = el.querySelector(".bs-msg"); if (m) m.innerHTML = `<span class="bad">${esc(e.message)}</span>`; }
  };
  const warte = () => setTimeout(async () => {
    if (!el.isConnected || edit) return;
    try { d = await api(url); } catch (e) { return warte(); }
    if (el.isConnected && !edit) male();
  }, 2000);
  const hinweis = (bef, kurz) => [bef && bef.fehlend.length ? fmt(b.fehlend, { n: bef.fehlend.join(", ") }) : "", bef && bef.unbekannt.length ? fmt(b.unbekannt, { n: bef.unbekannt.join(", ") }) : "", kurz ? b.kurz : ""]
    .filter(Boolean).map((x) => `<p class="box-warn">${esc(x)}</p>`).join("");
  function male() {
    const e = d.eintrag && d.eintrag.text ? d.eintrag : null, v = d.eintrag && d.eintrag.vorschlag, a = d.auftrag, laeuft = !!(a && a.laeuft), dis = laeuft ? "disabled" : "";
    const st = e ? `<span class="pill ${{ "geprüft": "ok", veraltet: "warn" }[d.stand] || "skip"}">${esc(b.stand[d.stand] || d.stand)}</span>` : "";
    const meta = e ? [e.modell ? fmt(b.von, { m: e.modell }) : b.selbst, e.von_hand && e.modell ? b.manuell : "", e.geaendert, e.geprueft ? fmt(b.gep, { w: e.geprueft }) : "", e.ki_geprueft ? fmt(b.ki, { w: e.ki_geprueft }) : ""].filter(Boolean).join(" · ") : "";
    const btn = (tat, text, cls) => `<button type="button" class="${cls || "btn2"}" data-tat="${tat}" ${dis}>${text}</button>`;
    let knoepfe = "";
    if (!edit) knoepfe = e ? (v ? "" : (d.llm ? btn("pruefen", b.pruefen, d.stand === "veraltet" ? "btn" : "btn2") : "") + btn("edit", b.edit) + (d.stand === "geprüft" ? "" : btn("geprueft", b.ok)) + (d.llm ? btn("erstellen", b.schreiben) : ""))
      : (d.llm ? btn("erstellen", b.neu, "btn") : "") + btn("edit", b.selbstNeu);
    let status = "";
    if (laeuft) status = `<p class="muted"><span class="pulse"></span> ${esc(b.schritt[a.schritt] || a.schritt)} … ${Math.max(0, Math.round(Date.now() / 1000 - a.seit))} s. ${b.weiter}</p>`;
    else if (a && a.fehler) status = `<p class="bad">${esc(a.fehler)}</p>`;
    else if (a && a.ergebnis === "stimmt" && e && e.ki_geprueft) status = `<p class="box-info">${b.stimmt}</p>`;
    const offen = el.querySelector("details") ? el.querySelector("details").open : !(zu && e && !v && d.stand !== "veraltet" && !laeuft);
    el.innerHTML = `<details class="bs" ${offen ? "open" : ""}><summary><b>${b.t}</b> ${st} <small class="muted">${esc(meta)}</small></summary>
      ${e && d.stand === "veraltet" ? `<p class="box-warn">${[d.geaendert.code ? b.code : "", d.geaendert.verweise ? b.verweise : "", d.andere_quelle ? esc(fmt(b.quelle, { q: d.andere_quelle })) : ""].filter(Boolean).join(" ")}</p>` : ""}
      ${status}
      ${edit ? `<textarea class="bs-edit" spellcheck="false">${esc(e ? e.text : "**Zweck**\n")}</textarea><div class="help">${esc(b.fmt)}</div>`
      : v && e ? `<div class="box-info"><b>${b.vt}</b> <small class="muted">${esc([v.modell, v.zeit].join(" · "))}</small>${v.abweichungen.length ? `<p>${b.va}:</p><ul>${v.abweichungen.map((x) => `<li>${bsInl(x.beschreibung)} <span class="muted">→ ${bsInl(x.code)}</span></li>`).join("")}</ul>` : ""}${e.von_hand ? `<p><b>${b.handV}</b></p>` : ""}</div>${hinweis(d.vorschlag_befund, v.gekuerzt)}
        <div class="diff bs-diff"><div class="dside"><div class="dh">${b.alt}</div><div class="bs-text">${bsHtml(e.text, bsZeilen(v.text), "c-alt")}</div></div><div class="dside"><div class="dh">${b.neuT}</div><div class="bs-text">${bsHtml(v.text, bsZeilen(e.text), "c-neu")}</div></div></div>`
      : e ? `${hinweis(d.befund, e.gekuerzt)}<div class="bs-text">${bsHtml(e.text)}</div>` : laeuft ? "" : `<p class="muted">${d.llm ? b.leer : b.kein}</p>`}
      <div class="bs-bar">${edit ? `${btn("save", b.save, "btn")}${btn("cancel", b.cancel)}` : v && e ? `${btn("uebernehmen", b.nimm, "btn")}${btn("verwerfen", b.weg)}` : knoepfe}<span class="bs-msg"></span></div></details>`;
    const ver = d.eintrag ? d.eintrag.version : 0;
    el.querySelectorAll("[data-tat]").forEach((x) => x.onclick = () => {
      const tat = x.dataset.tat;
      if (tat === "edit") { edit = true; male(); const f = el.querySelector("textarea"); f.style.height = Math.min(600, f.scrollHeight + 10) + "px"; f.focus(); return; }
      if (tat === "cancel") { edit = false; return male(); }
      if (tat === "uebernehmen" && e.von_hand && !confirm(b.hand)) return;
      tu(tat, { version: ver, text: tat === "save" ? el.querySelector("textarea").value : undefined, tat: tat === "save" ? "speichern" : tat });
    });
    if (laeuft) warte();
  }
  try { d = await api(url); } catch (e) { el.innerHTML = ""; return; }
  if (el.isConnected) male();
}

// ---------------------------------------------------------------- Lineage der Quelle
// Zwei Stufen: Datenbanken der Auswahl, dann ein Objekt mit Vorgängern und Nachfolgern.
const lin = { quelle: "", dbs: [], arten: [], focus: null, db: null, aussen: false, ruft: true, ansicht: "etl", steuer: false, korr: false, pfeil: null, tiefe: 2, offen: new Set(), g: null, seite: "quelle", lauf: null };
// `seite`: quelle oder ziel; `lauf`: Ziel-Code aus diesem Lauf statt nach den heutigen Regeln
function linSetzen(quelle, dbs, arten, focus, seite, lauf) {
  Object.assign(lin, { quelle, dbs: dbs || [], arten: arten || [], focus: focus || null, db: null, offen: new Set(), seite: seite || "quelle", lauf: lauf || null });
}
const linApi = () => `quelle=${encodeURIComponent(lin.quelle)}${lin.seite === "ziel" ? `&seite=ziel${lin.lauf ? `&lauf=${lin.lauf}` : ""}` : ""}`;
function linAusFormular() {
  const i = form.inhalt, alleDb = !i || form.dbOn.size === i.dbs.length, alleArt = !i || form.artOn.size === i.arten.length;
  linSetzen(form.quelle, alleDb ? [] : [...form.dbOn], alleArt ? [] : [...form.artOn], null, lin.seite);
}
const natCmp = (a, b) => a.localeCompare(b, "en", { numeric: true });

async function renderLineage() {
  const t = T(), l = t.li;
  if (!lin.quelle) linAusFormular();
  const name = lin.quelle.split("/").pop();
  $("#app").innerHTML = `<div class="card lin"><h2>${lin.seite === "ziel" ? l.tz : l.t}</h2>
    <div class="modes">${["quelle", "ziel"].map((s) => `<button type="button" class="btn2 ${s === lin.seite ? "on" : ""}" data-seite="${s}">${l.seite[s]}</button>`).join("")}</div>
    <div class="help">${lin.seite === "ziel" ? l.helpz : l.help}</div>
    <div class="lin-sel"><b>${esc(name || t.need_source)}</b> · ${l.dbs}: ${esc(lin.dbs.join(", ") || l.all)} · ${t.sel_art}: ${esc(lin.arten.map((a) => t.art[a] || a).join(", ") || l.all)}
      ${lin.seite === "ziel" ? ` · ${lin.lauf ? fmt(l.lauf, { n: lin.lauf }) : l.ohneLauf}` : ""} <button type="button" class="link" id="lin-change">${l.change}</button></div>
    <div id="lin-body">${lin.quelle ? `<p class="muted"><span class="pulse"></span> ${l.lade}</p>` : ""}</div></div>`;
  $("#lin-change").onclick = () => go("start");
  if (!lin.quelle) return;
  // Beim Wechsel der Seite bleiben Objekt und Datenbank gewählt
  $$(".lin [data-seite]").forEach((b) => b.onclick = () => {
    if (b.dataset.seite === lin.seite) return;
    const g = lin.g, k = g && lin.focus != null ? g.k[g.id.get(lin.focus)] : null, d = g && lin.db ? g.k.find((x) => x.db === lin.db && x.partner) : null;
    lin.wechsel = { focus: k && k.partner ? k.partner : null, qdb: d ? d.qdb : null };
    Object.assign(lin, { seite: b.dataset.seite, focus: null, db: null, offen: new Set() });
    renderLineage();
  });
  const src = linApi();
  if (!lin.g || lin.g.src !== src) {
    try {
      const d = await api(`/api/quellen/lineage?${src}`);
      const g = { src, k: d.knoten, e: d.kanten, rein: d.knoten.map(() => []), raus: d.knoten.map(() => []), id: new Map() };
      d.knoten.forEach((k, i) => g.id.set(k.id, i));
      d.kanten.forEach((e) => { g.raus[e[0]].push(e); g.rein[e[1]].push(e); });
      if (view !== "lineage" || linApi() !== src) return;
      lin.g = g;
    } catch (e) { if ($("#lin-body") && linApi() === src) $("#lin-body").innerHTML = `<p class="bad">${esc(e.message)}</p>`; return; }
  }
  if (lin.wechsel) {
    const w = lin.wechsel, d = w.qdb && lin.g.k.find((x) => x.qdb === w.qdb && x.partner);
    lin.focus = w.focus; lin.db = d ? d.db : null; lin.wechsel = null;
  }
  linDraw();
}

const linIn = (k) => !k.fehlt && (!lin.dbs.length || lin.dbs.includes(k.qdb)) && (!lin.arten.length || k.art === "Paket" || lin.arten.includes(k.art));
const linShow = (i) => lin.aussen || linIn(lin.g.k[i]);
const linEdge = (e) => (lin.ruft || e[2] !== "ruft") && linShow(e[0]) && linShow(e[1]) && (linIn(lin.g.k[e[0]]) || linIn(lin.g.k[e[1]]));
const linVoll = (k) => (k.art === "Skript" || k.art === "Paket" ? k.name : `${k.db}.${k.name}`);

// Beladung: welches Objekt lädt welche Tabellen, und woher. Views und andere Objekte zwischen
// Tabelle und Lader zählen als Weg, nicht als Quelle.
const LADER = new Set(["Procedure", "Skript", "Paket", "Trigger"]);
function linEtl(g) {
  if (g.etl) return g.etl;
  const lader = new Map(), durch = new Map(), weg = new Set();
  const quellen = (i) => {
    const q = new Map(), seen = new Set([i]), todo = g.rein[i].filter((e) => e[2] === "liest" || e[2] === "function").map((e) => [e[0], []]);
    while (todo.length) {
      const [j, via] = todo.pop();
      if (seen.has(j)) continue;
      seen.add(j);
      const k = g.k[j];
      if (k.art === "Sequence") continue;
      if (k.art === "Tabelle" || k.fehlt) { if (!(k.fehlt && k.art === "Function")) q.set(j, via); continue; }
      for (const e of g.rein[j]) if (e[2] === "liest" || e[2] === "function") todo.push([e[0], [j, ...via]]);
    }
    return q;
  };
  g.k.forEach((k, i) => {
    if (!LADER.has(k.art) || k.fehlt) return;
    const ziele = [...new Set(g.raus[i].filter((e) => e[2] === "schreibt").map((e) => e[1]))];
    if (!ziele.length) return;
    const q = quellen(i);
    lader.set(i, { ziele, q });
    ziele.forEach((z) => { if (!durch.has(z)) durch.set(z, []); durch.get(z).push(i); });
    q.forEach((via) => via.forEach((v) => weg.add(v)));
  });
  // Korrektur: ein Skript schreibt in eine Tabelle, die schon anders geladen wird oder im Zip fehlt
  const korr = (i, z) => g.k[i].art === "Skript" && (g.k[z].fehlt || durch.get(z).some((j) => g.k[j].art !== "Skript"));
  const nKorr = [...lader].filter(([i, o]) => o.ziele.every((z) => korr(i, z))).length;
  // Steuer-Datenbanken (Konstanten, Ladedatum): selbst nicht beladen, aber in fast allen Ladungen gelesen
  const von = new Map(), nach = new Set();
  lader.forEach(({ ziele, q }, i) => q.forEach((_, j) => ziele.forEach((z) => {
    const a = g.k[j].db, b = g.k[z].db;
    if (a === b || korr(i, z)) return;
    nach.add(b); von.set(a, (von.get(a) || new Set()).add(b));
  })));
  const steuer = [...von].filter(([a, z]) => !nach.has(a) && z.size > 3).filter(([, z]) => z.size >= nach.size / 3).map(([a]) => a).sort(natCmp);
  return (g.etl = { lader, durch, weg, korr, nKorr, steuer: new Set(steuer), quellen });
}
const linDb = (k) => !lin.dbs.length || lin.dbs.includes(k.qdb);
// Tabelle aus dem Zip, in die nichts schreibt
const linOhne = (i) => { const k = lin.g.k[i]; return k.art === "Tabelle" && !k.fehlt && !linEtl(lin.g).durch.has(i); };

// Pfeile der Beladung zwischen Datenbanken: je Paar die Lader, sonst Views, die niemand weiterlädt
function linEtlPfeile() {
  const g = lin.g, x = linEtl(g), w = new Map();
  const zeig = (k) => linDb(k) || k.fehlt || lin.aussen;
  const dazu = (a, b, typ, i, q, z) => {
    if (a === b || (x.steuer.has(a) && !lin.steuer)) return;
    const key = a + "|" + b, p = w.get(key) || w.set(key, { a, b, ruft: 0, etl: new Map(), view: new Map() }).get(key);
    const m = p[typ], o = m.get(i) || m.set(i, { q: new Set(), z: new Set() }).get(i);
    o.q.add(q); o.z.add(z);
  };
  x.lader.forEach(({ ziele, q }, i) => ziele.forEach((z) => {
    if (!linDb(g.k[z]) || (!lin.korr && x.korr(i, z))) return;
    q.forEach((_, j) => { if (zeig(g.k[j])) dazu(g.k[j].db, g.k[z].db, "etl", i, j, z); });
  }));
  g.k.forEach((k, i) => {
    if (k.art !== "View" || k.fehlt || x.weg.has(i) || !linDb(k)) return;
    x.quellen(i).forEach((_, j) => { if (zeig(g.k[j])) dazu(g.k[j].db, k.db, "view", i, j, i); });
  });
  const kurz = { Procedure: "P", Skript: "S", Paket: "SSIS", Trigger: "Tr" };
  return [...w.values()].map((p) => {
    p.daten = p.etl.size || p.view.size;
    const n = {};
    p.etl.forEach((_, i) => { const a = g.k[i].art; n[a] = (n[a] || 0) + 1; });
    p.txt = p.etl.size ? "ETL " + Object.keys(kurz).filter((a) => n[a]).map((a) => `${n[a]} ${kurz[a]}`).join(" · ") : `${p.view.size} V`;
    return p;
  });
}

// Adresse der Lineage mit der heutigen Auswahl
function linHash(focus, offen) {
  const p = new URLSearchParams({ lineage: "", quelle: lin.quelle });
  if (lin.dbs.length) p.set("db", lin.dbs.join("|"));
  if (lin.arten.length) p.set("art", lin.arten.join("|"));
  if (offen) p.set("offen", offen);
  if (lin.aussen) p.set("aussen", "1");
  if (lin.seite === "ziel") p.set("seite", "ziel");
  if (lin.lauf) p.set("lin_lauf", lin.lauf);
  if (focus) p.set("objekt", focus);
  return "#" + p.toString();
}

function linDraw() {
  const t = T(), l = t.li, g = lin.g;
  history.replaceState(null, "", linHash(lin.focus, lin.db));
  const aus = g.e.filter((e) => linIn(g.k[e[0]]) !== linIn(g.k[e[1]])).length;
  const f = lin.focus == null ? undefined : g.id.get(lin.focus), etl = f === undefined && lin.ansicht === "etl", st = [...linEtl(g).steuer];
  $("#lin-body").innerHTML = `${f === undefined ? `<div class="modes">${["etl", "alle"].map((a) => `<button type="button" class="btn2 ${a === lin.ansicht ? "on" : ""}" data-ans="${a}">${l["v_" + a]}</button>`).join("")}</div>` : ""}
    <div class="lin-bar"><span class="lin-find"><input type="text" id="lin-q" placeholder="${l.search}" autocomplete="off"><div id="lin-hits" hidden></div></span>
      <label><input type="checkbox" id="lin-aus" ${lin.aussen ? "checked" : ""}> ${l.outside}</label>
      ${etl ? "" : `<label><input type="checkbox" id="lin-ruft" ${lin.ruft ? "checked" : ""}> ${l.calls}</label>`}
      ${etl && linEtl(g).nKorr ? `<label title="${esc(l.korrT)}"><input type="checkbox" id="lin-korr" ${lin.korr ? "checked" : ""}> ${fmt(l.korr, { n: linEtl(g).nKorr })}</label>` : ""}
      ${etl && st.length ? `<label><input type="checkbox" id="lin-st" ${lin.steuer ? "checked" : ""}> ${esc(fmt(l.steuer, { l: st.join(", ") }))}</label>` : ""}
      ${f !== undefined ? `<label>${l.depth} <select id="lin-t">${[1, 2, 3, 99].map((n) => `<option value="${n}" ${n === lin.tiefe ? "selected" : ""}>${n === 99 ? l.alle : n}</option>`).join("")}</select></label>` : ""}
      <span class="lin-leg">${etl ? [["etl", l.ebeladen], ["view", l.eview]].map(([k, x]) => `<svg width="30" height="8"><path class="le ${k}" d="M1 4H29"/></svg> ${x}`).join(" ") : ["liest", "schreibt", "ruft", "function"].map((k) => `<svg width="26" height="8"><path class="le ${k}" d="M1 4H25"/></svg> ${l.e[k]}`).join(" ")}</span></div>
    ${aus && !lin.aussen ? `<div class="help">${fmt(l.outn, { n: aus })}</div>` : ""}<div id="lin-main"></div>`;
  $("#lin-aus").onchange = (e) => { lin.aussen = e.target.checked; linDraw(); };
  $$(".lin [data-ans]").forEach((b) => b.onclick = () => { lin.ansicht = b.dataset.ans; lin.pfeil = null; linDraw(); });
  if ($("#lin-korr")) $("#lin-korr").onchange = (e) => { lin.korr = e.target.checked; linDraw(); };
  if ($("#lin-st")) $("#lin-st").onchange = (e) => { lin.steuer = e.target.checked; linDraw(); };
  if ($("#lin-ruft")) $("#lin-ruft").onchange = (e) => { lin.ruft = e.target.checked; linDraw(); };
  if ($("#lin-t")) $("#lin-t").onchange = (e) => { lin.tiefe = Number(e.target.value); lin.offen.clear(); linDraw(); };
  const q = $("#lin-q"), hits = $("#lin-hits");
  q.oninput = () => {
    const s = q.value.trim().toLowerCase();
    hits.hidden = s.length < 2;
    if (hits.hidden) return;
    const r = g.k.map((k, i) => i).filter((i) => linShow(i) && linVoll(g.k[i]).toLowerCase().includes(s)).slice(0, 30);
    hits.innerHTML = r.map((i) => `<button type="button" data-i="${i}">${esc(linVoll(g.k[i]))} <small class="muted">${esc(t.art[g.k[i].art] || g.k[i].art)}</small></button>`).join("") || `<p class="muted">${l.none}</p>`;
    hits.querySelectorAll("[data-i]").forEach((b) => b.onclick = () => linFokus(Number(b.dataset.i)));
  };
  if (f !== undefined) linObjekt(f); else linDbs();
}
function linFokus(i) { lin.focus = lin.g.k[i].id; lin.offen = new Set(); linDraw(); }

// Pfeil zwischen zwei Kästen
const linBogen = (x1, y1, x2, y2) => { const d = Math.max(28, Math.abs(x2 - x1) / 2); return `M${x1} ${y1}C${x1 + d} ${y1} ${x2 - d} ${y2} ${x2} ${y2}`; };
const LIN_DEFS = `<defs>${["liest", "schreibt", "ruft", "function", "etl", "view"].map((k) => `<marker id="pf-${k}" class="lm ${k}" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" markerUnits="userSpaceOnUse" orient="auto"><path d="M0 0L8 4L0 8z"/></marker>`).join("")}</defs>`;

// Beim Zeigen auf einen Kasten nur seine Pfeile hervorheben
function linHover(svg) {
  svg.querySelectorAll("[data-n]").forEach((n) => {
    n.onmouseenter = () => { svg.classList.add("hov"); svg.querySelectorAll("[data-a]").forEach((p) => p.classList.toggle("hi", p.dataset.a === n.dataset.n || p.dataset.b === n.dataset.n)); };
    n.onmouseleave = () => svg.classList.remove("hov");
  });
}

// Stufe 1: Datenbanken, links die Quellen
function linDbs() {
  const t = T(), l = t.li, g = lin.g, main = $("#lin-main");
  const dbs = new Map(), w = new Map();
  const db = (n) => dbs.get(n) || dbs.set(n, { n, arten: {}, aussen: true }).get(n);
  g.k.forEach((k) => { if (linIn(k)) { const d = db(k.db); d.aussen = false; d.arten[k.art] = (d.arten[k.art] || 0) + 1; } });
  if (!dbs.size) { main.innerHTML = `<p class="muted">${l.leer}</p>`; return; }
  const etl = lin.ansicht === "etl";
  if (etl) linEtlPfeile().forEach((p) => { db(p.a); db(p.b); w.set(p.a + "|" + p.b, p); });
  else for (const e of g.e) {
    const a = g.k[e[0]].db, b = g.k[e[1]].db;
    if (a === b || !linEdge(e)) continue;
    db(a); db(b);
    const key = a + "|" + b, x = w.get(key) || w.set(key, { a, b, daten: 0, ruft: 0 }).get(key);
    if (e[2] === "ruft") x.ruft++; else x.daten++;
  }
  const kanten = [...w.values()];
  if (etl && !lin.steuer) linEtl(g).steuer.forEach((n) => { if (!kanten.some((k) => k.a === n || k.b === n)) dbs.delete(n); });
  // Reihenfolge: zuerst, wer am wenigsten aus den noch offenen Datenbanken bekommt
  const rest = new Set(dbs.keys()), ord = [];
  while (rest.size) {
    const s = [...rest].map((n) => {
      let rein = 0, raus = 0;
      for (const k of kanten) { if (k.b === n && rest.has(k.a)) rein += k.daten; if (k.a === n && rest.has(k.b)) raus += k.daten; }
      return { n, r: rein ? rein / (rein + raus) : 0 };
    }).sort((x, y) => x.r - y.r || natCmp(x.n, y.n))[0].n;
    rest.delete(s); ord.push(s);
  }
  const rang = new Map(ord.map((n, i) => [n, i])), ebene = new Map();
  for (const n of ord) ebene.set(n, Math.max(0, ...kanten.filter((k) => k.b === n && k.daten && rang.get(k.a) < rang.get(n)).map((k) => ebene.get(k.a) + 1)));
  // Pfeile über mehrere Spalten bekommen dazwischen einen eigenen Platz, damit sie nicht
  // hinter Kästen durchlaufen
  const spalten = [], punkte = new Map();
  const punkt = (id, x, h) => { const p = { id, x, h, vor: [], nach: [] }; punkte.set(id, p); (spalten[x] = spalten[x] || []).push(p); return p; };
  const ports = (n) => Math.max(kanten.filter((k) => k.b === n && ebene.get(k.a) < ebene.get(n)).length, kanten.filter((k) => k.a === n && ebene.get(k.b) > ebene.get(n)).length);
  ord.forEach((n) => punkt(n, ebene.get(n), Math.max(etl ? 64 : 50, (etl ? 19 : 13) * ports(n) + 8)));
  for (const k of kanten) {
    const x1 = ebene.get(k.a), x2 = ebene.get(k.b);
    if (x1 >= x2) continue;
    k.weg = [punkte.get(k.a)];
    for (let x = x1 + 1; x < x2; x++) k.weg.push(punkt(`${k.a}|${k.b}|${x}`, x, etl ? 10 : 4));
    k.weg.push(punkte.get(k.b));
    k.weg.forEach((q, n) => { if (n) { k.weg[n - 1].nach.push(q); q.vor.push(k.weg[n - 1]); } });
  }
  const B = Math.max(186, Math.min(300, 20 + 8.1 * Math.max(...ord.map((n) => n.length)))), GX = etl ? 112 : 58, GY = etl ? 34 : 16, hoch = (s) => s.reduce((q, p) => q + p.h + GY, -GY);
  const hoehe = Math.max(...spalten.map(hoch)) + 70;
  const stapeln = (s) => { let y = (hoehe - 20 - hoch(s)) / 2; for (const q of s) { q.y = y; q.m = y + q.h / 2; y += q.h + GY; } };
  spalten.forEach(stapeln);
  for (let lauf = 0; lauf < 8; lauf++) {
    const ab = lauf % 2 === 0;
    for (const s of ab ? spalten : [...spalten].reverse()) {
      const m = (q) => { const v = ab ? q.vor : q.nach; return v.length ? v.reduce((z, p) => z + p.m, 0) / v.length : q.m; };
      const w = new Map(s.map((q) => [q, m(q)]));
      s.sort((a, b) => w.get(a) - w.get(b) || natCmp(a.id, b.id));
      stapeln(s);
    }
  }
  const px = (q) => 4 + q.x * (B + GX), pos = new Map(ord.map((n) => { const q = punkte.get(n); return [n, { x: px(q), y: q.y, h: q.h }]; }));
  const breite = spalten.length * (B + GX) - GX + 8;
  // Anschlüsse eines Kastens über die Höhe verteilen, in der Reihenfolge der Gegenstellen
  for (const n of ord) {
    const q = punkte.get(n), rein = kanten.filter((k) => k.weg && k.b === n), raus = kanten.filter((k) => k.weg && k.a === n);
    rein.sort((a, b) => a.weg[a.weg.length - 2].m - b.weg[b.weg.length - 2].m).forEach((k, i) => { k.y2 = q.y + (q.h * (i + 1)) / (rein.length + 1); });
    raus.sort((a, b) => a.weg[1].m - b.weg[1].m).forEach((k, i) => { k.y1 = q.y + (q.h * (i + 1)) / (raus.length + 1); });
  }
  const kurz = { Tabelle: "T", View: "V", Procedure: "P", Function: "F", Sequence: "Seq", Skript: "S", Paket: "SSIS" };
  const pfad = kanten.map((k) => {
    const a = pos.get(k.a), b = pos.get(k.b), art = etl ? (k.etl.size ? "etl" : "view") : k.daten ? "liest" : "ruft", n = k.daten || k.ruft;
    const sw = etl ? (k.etl.size ? Math.min(6, 2 + Math.log2(n) / 2) : 1.6) : Math.min(4.5, 1 + Math.log2(n) / 2);
    let d, tx, ty;
    if (k.weg) {
      d = ""; let x = a.x + B, y = k.y1;
      k.weg.slice(1).forEach((q, i) => {
        const ende = i === k.weg.length - 2, zx = px(q) - (ende ? 1 : 0), zy = ende ? k.y2 : q.m;
        d += linBogen(x, y, zx, zy) + (ende ? "" : `L${zx + B} ${zy}`);
        x = zx + B; y = zy;
      });
      tx = b.x - 10; ty = k.y2 - 3;
    } else if (a.x === b.x) {
      const y1 = a.y + a.h / 2, y2 = b.y + b.h / 2;
      d = `M${a.x + B} ${y1}C${a.x + B + 40} ${y1} ${b.x + B + 40} ${y2} ${b.x + B + 1} ${y2}`; tx = b.x + B + 20; ty = y2 - 6;
    } else {
      const x1 = a.x + B / 2, x2 = b.x + B / 2;
      d = `M${x1} ${a.y + a.h}C${x1} ${a.y + a.h + 46} ${x2} ${b.y + b.h + 46} ${x2} ${b.y + b.h + 1}`; tx = x2 + 18; ty = b.y + b.h + 16;
    }
    const tip = `${k.a} → ${k.b}: ${k.daten}${k.ruft ? ` (+ ${k.ruft} ${l.e.ruft})` : ""}`;
    if (etl) {
      const pb = 12 + 6.1 * k.txt.length, mitte = !k.weg, px0 = mitte ? tx - pb / 2 : tx - pb - 2, py = mitte ? ty - 4 : k.y2 - 8;
      return `<g class="lp ${lin.pfeil === k.a + "|" + k.b ? "on" : ""}" data-a="${esc(k.a)}" data-b="${esc(k.b)}" data-p="${esc(k.a + "|" + k.b)}"><path class="lt" d="${d}"/><path class="le ${art}" style="stroke-width:${sw.toFixed(1)}" marker-end="url(#pf-${art})" d="${d}"/>
        <g class="pl ${art}"><title>${esc(fmt(k.etl.size ? l.pfeil : l.pfeilv, k))}: ${esc(k.txt)}</title><rect x="${px0}" y="${py}" width="${pb}" height="16" rx="8"/><text x="${px0 + pb / 2}" y="${py + 11.5}" text-anchor="middle">${esc(k.txt)}</text></g></g>`;
    }
    return `<g data-a="${esc(k.a)}" data-b="${esc(k.b)}"><path class="le ${art}" style="stroke-width:${sw.toFixed(1)}" marker-end="url(#pf-${art})" d="${d}"><title>${esc(tip)}</title></path><text class="lz" x="${tx}" y="${ty}" text-anchor="end">${n}</text></g>`;
  }).join("");
  const da = new Set(g.k.filter((k) => !k.fehlt).map((k) => k.db)), ladet = new Set(kanten.filter((k) => k.etl && k.etl.size).map((k) => k.b)), tab = new Map();
  if (etl) g.k.forEach((k, i) => { if (k.art === "Tabelle" && !k.fehlt) { const x = tab.get(k.db) || tab.set(k.db, { n: 0, a: 0 }).get(k.db); x.n++; if (!linOhne(i)) x.a++; } });
  const box = ord.map((n) => {
    const d = dbs.get(n), p = pos.get(n), wo = da.has(n) ? l.aussen : l.fehlt, z = ARTEN.filter((a) => d.arten[a]).map((a) => `${d.arten[a]} ${kurz[a] || a}`).join(" · ");
    // Eine Datenbank ohne ETL-Pfeil ist eine Quelle; dort ist «ohne Beladung» normal
    const tb = etl && !d.aussen && tab.get(n), y = p.h / 2 - (tb ? 11 : 4), z3 = tb ? `<text x="9" y="${y + 33}" class="l2 ${ladet.has(n) && tb.a < tb.n ? "lw" : ""}">${esc(tb.a === tb.n && tb.n > 1 ? fmt(l.belalle, tb) : fmt(l.bel, tb))}</text>` : "";
    return `<g class="lb ${d.aussen ? "aus" : "da"} ${lin.db === n ? "on" : ""}" data-n="${esc(n)}"${mk({ name: n, art: "Datenbank", link: linHash(null, n) })} transform="translate(${p.x} ${p.y})"><title>${esc(n)}${d.aussen ? " · " + wo : ""}</title>
      <rect width="${B}" height="${p.h}" rx="8"/><text x="9" y="${y}" class="l1">${esc(n)}</text><text x="9" y="${y + 17}" class="l2">${esc(d.aussen ? wo : z)}</text>${z3}</g>`;
  }).join("");
  main.innerHTML = `<div class="help">${etl ? l.etlhelp : l.dbclick} T = ${esc(t.art.Tabelle || "Tabelle")}, V = View, P = Procedure, S = ${esc(t.art.Skript || "Skript")}.</div>
    <div class="lin-scroll"><svg class="lg" viewBox="0 0 ${breite} ${hoehe}" style="width:100%;min-width:${Math.round(breite * 0.72)}px;max-width:${breite}px">${LIN_DEFS}${pfad}${box}</svg></div><div id="lin-liste"></div>`;
  const svg = main.querySelector("svg.lg");
  linHover(svg);
  svg.querySelectorAll("[data-p]").forEach((b) => b.onclick = () => { lin.pfeil = lin.pfeil === b.dataset.p ? null : b.dataset.p; lin.db = null; linDraw(); if (lin.pfeil) $("#lin-liste").scrollIntoView({ block: "nearest" }); });
  if (etl && lin.pfeil) linPfeil(kanten.find((k) => k.a + "|" + k.b === lin.pfeil));
  svg.querySelectorAll("[data-n]").forEach((b) => b.onclick = () => { lin.db = lin.db === b.dataset.n ? null : b.dataset.n; lin.pfeil = null; linDraw(); if (lin.db) $("#lin-liste").scrollIntoView({ block: "nearest" }); });
  if (lin.db) linListe();
}

// Objekte hinter einem Pfeil der Beladung
function linPfeil(p) {
  if (!p) return;
  const t = T(), l = t.li, g = lin.g, x = linEtl(g), e = p.etl.size > 0, m = e ? p.etl : p.view;
  const namen = (s, voll) => { const v = [...s].map((i) => (voll ? linVoll(g.k[i]) : g.k[i].name)).sort(natCmp); return `<span title="${esc(v.join("\n"))}">${esc(v.slice(0, 3).join(", "))}${v.length > 3 ? ` <small class="muted">+${v.length - 3}</small>` : ""}</span>`; };
  const r = [...m].sort((a, b) => ARTEN.indexOf(g.k[a[0]].art) - ARTEN.indexOf(g.k[b[0]].art) || natCmp(g.k[a[0]].name, g.k[b[0]].name));
  $("#lin-liste").innerHTML = `<div class="crumb"><b>${esc(fmt(e ? l.pfeil : l.pfeilv, p))}</b> (${r.length})</div><div class="scroll"><table><thead><tr><th>${t.col.kind}</th><th>${t.col.name}</th><th>${l.lin}</th><th>${l.lq}</th>${e ? `<th>${l.lv}</th><th>${l.lz}</th>` : ""}</tr></thead>
    <tbody>${r.map(([i, o]) => { const k = g.k[i], via = new Set(); if (e) o.q.forEach((q) => x.lader.get(i).q.get(q).forEach((v) => via.add(v)));
      return `<tr class="click" data-i="${i}"${mk(mkKnoten(k))}><td>${esc(t.art[k.art] || k.art)}</td><td>${esc(k.name)}</td><td>${esc(k.db)}</td><td>${namen(o.q)}</td>${e ? `<td>${namen(via)}</td><td>${namen(o.z)}</td>` : ""}</tr>`; }).join("")}</tbody></table></div>`;
  $$("#lin-liste [data-i]").forEach((b) => b.onclick = () => linFokus(Number(b.dataset.i)));
}

// Wer eine Tabelle lädt, als Text
function linDurch(i, max) {
  const l = T().li, g = lin.g, d = linEtl(g).durch.get(i);
  if (linOhne(i)) return `<span class="pill warn" title="${esc(l.ohneT)}">${l.ohne}</span>`;
  if (!d) return "";
  return `<span title="${esc(d.map((j) => linVoll(g.k[j])).join("\n"))}">${esc(d.slice(0, max).map((j) => g.k[j].name).join(", "))}${d.length > max ? ` <small class="muted">+${d.length - max}</small>` : ""}</span>`;
}

function linListe() {
  const t = T(), l = t.li, g = lin.g;
  const r = g.k.map((k, i) => ({ k, i, a: g.rein[i].filter(linEdge).length, b: g.raus[i].filter(linEdge).length })).filter(({ k, i }) => k.db === lin.db && linShow(i))
    .sort((x, y) => ARTEN.indexOf(x.k.art) - ARTEN.indexOf(y.k.art) || natCmp(x.k.name, y.k.name));
  $("#lin-liste").innerHTML = `<div class="crumb"><b>${esc(lin.db)}</b> (${r.length})</div><div class="scroll"><table><thead><tr><th>${t.col.kind}</th><th>${t.col.name}</th><th>${l.durch}</th><th class="num">${l.n_in}</th><th class="num">${l.n_out}</th></tr></thead>
    <tbody>${r.map(({ k, i, a, b }) => `<tr class="click" data-i="${i}"${mk(mkKnoten(k))}><td>${esc(t.art[k.art] || k.art)}</td><td>${esc(k.name)}${k.fehlt ? ` <span class="pill warn">${l.fehlt}</span>` : ""}${linEtl(g).lader.has(i) ? ` <span class="pill etl">${l.etl}</span>` : ""}</td><td>${linDurch(i, 2)}</td><td class="num">${a || "·"}</td><td class="num">${b || "·"}</td></tr>`).join("")}</tbody></table></div>`;
  $$("#lin-liste [data-i]").forEach((x) => x.onclick = () => linFokus(Number(x.dataset.i)));
}

// Stufe 2: ein Objekt, links Vorgänger, rechts Nachfolger
function linObjekt(f) {
  const t = T(), l = t.li, g = lin.g, main = $("#lin-main"), MAX = 20;
  const seite = (rein) => {
    const seen = new Set([f]), out = [];
    let rand = [f];
    for (let s = 1; s <= lin.tiefe && rand.length; s++) {
      const next = [];
      for (const i of rand) for (const e of rein ? g.rein[i] : g.raus[i]) {
        const j = rein ? e[0] : e[1];
        if (!linEdge(e) || seen.has(j)) continue;
        seen.add(j); next.push(j);
      }
      if (next.length) out.push(next);
      rand = next;
    }
    return out;
  };
  const vor = seite(true), nach = seite(false);
  const B = 282, H = 40, GX = 60, GY = 10, KOPF = 26, pos = new Map(), mehr = [];
  const spalten = [...vor.map((s, i) => ({ s, key: "v" + i, x: vor.length - 1 - i, seite: "v" })), { s: [f], key: "f", x: vor.length, seite: "f" }, ...nach.map((s, i) => ({ s, key: "n" + i, x: vor.length + 1 + i, seite: "n" }))];
  const id = (sd, i) => (i === f ? "f" : sd) + ":" + i;
  let hMax = 1;
  for (const c of spalten) {
    // nahe an der Nachbarspalte ordnen, die schon steht
    const m = (i) => { const es = c.seite === "v" ? g.raus[i] : g.rein[i]; const v = es.map((e) => pos.get(id(c.seite, c.seite === "v" ? e[1] : e[0]))).filter(Boolean); return v.length ? v.reduce((q, p) => q + p.r, 0) / v.length : 0; };
    if (c.seite !== "f") c.s.sort((a, b) => m(a) - m(b) || natCmp(linVoll(g.k[a]), linVoll(g.k[b])));
    c.zeig = lin.offen.has(c.key) ? c.s : c.s.slice(0, c.s.length > MAX ? MAX : undefined);
    c.zeig.forEach((i, r) => pos.set(id(c.seite, i), { i, x: 4 + c.x * (B + GX), r: r - c.zeig.length / 2 }));
    hMax = Math.max(hMax, c.zeig.length + (c.zeig.length < c.s.length ? 1 : 0));
  }
  const hoehe = KOPF + hMax * (H + GY) + 10;
  for (const c of spalten) {
    const n = c.zeig.length + (c.zeig.length < c.s.length ? 1 : 0), y0 = KOPF + (hoehe - KOPF - n * (H + GY)) / 2;
    c.zeig.forEach((i, r) => { pos.get(id(c.seite, i)).y = y0 + r * (H + GY); });
    if (n > c.zeig.length) mehr.push({ key: c.key, n: c.s.length - c.zeig.length, x: 4 + c.x * (B + GX), y: y0 + c.zeig.length * (H + GY) });
  }
  const breite = spalten.length * (B + GX) - GX + 8, pfad = [];
  for (const sd of ["v", "n"]) for (const e of g.e) {
    const a = pos.get(id(sd, e[0])), b = pos.get(id(sd, e[1]));
    if (!a || !b || a.x >= b.x || !linEdge(e)) continue;
    pfad.push(`<path class="le ${e[2]}" data-a="${id(sd, e[0])}" data-b="${id(sd, e[1])}" marker-end="url(#pf-${e[2]})" d="${linBogen(a.x + B, a.y + H / 2, b.x - 1, b.y + H / 2)}"><title>${esc(linVoll(g.k[e[0]]))} → ${esc(linVoll(g.k[e[1]]))} (${l.e[e[2]]})</title></path>`);
  }
  const cut = (s, n) => (s.length > n ? s.slice(0, n - 1) + "…" : s);
  const box = [...pos.entries()].map(([key, p]) => {
    const k = g.k[p.i], aus = !linIn(k);
    return `<g class="lb a-${esc(k.art.replace(/\W/g, "_"))} ${aus ? "aus" : "da"} ${p.i === f ? "on" : ""}" data-n="${key}" data-i="${p.i}"${mk(mkKnoten(k))} transform="translate(${p.x} ${p.y})"><title>${esc(linVoll(k))} · ${esc(t.art[k.art] || k.art)}${k.fehlt ? " · " + l.fehlt : aus ? " · " + l.aussen : ""}</title>
      <rect width="${B}" height="${H}" rx="6"/><rect class="lk" width="4" height="${H}"/><text x="11" y="17" class="l1">${esc(cut(k.name, linEtl(g).lader.has(p.i) ? 31 : linOhne(p.i) ? 25 : 37))}</text><text x="11" y="32" class="l2">${esc(cut(`${k.fehlt ? l.fehlt : t.art[k.art] || k.art} · ${k.db}`, 48))}</text>${linEtl(g).lader.has(p.i) ? `<g class="pl etl"><rect x="${B - 38}" y="4" width="32" height="15" rx="7.5"/><text x="${B - 22}" y="15" text-anchor="middle">${l.etl}</text></g>` : linOhne(p.i) ? `<g class="pl ohne"><title>${esc(l.ohneT)}</title><rect x="${B - 88}" y="4" width="82" height="15" rx="7.5"/><text x="${B - 47}" y="15" text-anchor="middle">${l.ohne}</text></g>` : ""}</g>`;
  }).join("");
  const kopf = spalten.map((c) => `<text class="lh" x="${8 + c.x * (B + GX)}" y="14">${c.seite === "f" ? l.focus : `${c.seite === "v" ? l.pre : l.post} ${Number(c.key.slice(1)) + 1} (${c.s.length})`}</text>`).join("");
  const k = g.k[f];
  main.innerHTML = `<button type="button" class="link" id="lin-back">${l.back}</button>
    <h3${mk(mkKnoten(k))}>${esc(t.art[k.art] || k.art)} ${esc(linVoll(k))}${linEtl(g).lader.has(f) ? ` <span class="pill etl">${l.etl}</span>` : ""}</h3>${k.art === "Tabelle" && !k.fehlt ? `<p class="help">${l.durch}: ${linDurch(f, 5)}</p>` : ""}${k.dynamisch ? `<p class="box-warn">${l.dyn}</p>` : ""}${k.art === "Paket" && lin.seite === "ziel" ? `<p class="box-warn">${l.paketz}</p>` : ""}${k.todo ? `<p class="box-warn">${l.todo}</p>` : ""}${vor.length || nach.length ? "" : `<p class="muted">${l.empty}</p>`}
    <div class="lin-scroll" id="lin-sc"><svg class="lg" width="${breite}" height="${hoehe}">${LIN_DEFS}${kopf}${pfad.join("")}${box}
      ${mehr.map((m) => `<g class="lm-more" data-mehr="${m.key}" transform="translate(${m.x} ${m.y})"><rect width="${B}" height="${H - 8}" rx="6"/><text x="11" y="20">${fmt(l.more, { n: m.n })}</text></g>`).join("")}</svg></div>
    <div id="lin-bs"></div>
    <h3>${lin.seite === "ziel" && k.art !== "Paket" ? l.codez : l.code}</h3><div class="help"><span class="leg"><i class="c-gelb"></i>${l.c_in} <i class="c-gruen"></i>${l.c_out}</span></div><div class="dcode" id="lin-code"${mk(Object.assign(mkKnoten(k), { seite: lin.seite === "ziel" ? "Teradata" : "MS SQL" }))}><p class="muted">…</p></div>`;
  const svg = main.querySelector("svg.lg"), sc = $("#lin-sc");
  linHover(svg);
  sc.scrollLeft = 4 + vor.length * (B + GX) + B / 2 - sc.clientWidth / 2;
  sc.scrollTop = pos.get("f:" + f).y - sc.clientHeight / 2;
  $("#lin-back").onclick = () => { lin.focus = null; linDraw(); };
  svg.querySelectorAll("[data-i]").forEach((b) => b.onclick = () => linFokus(Number(b.dataset.i)));
  svg.querySelectorAll("[data-mehr]").forEach((b) => b.onclick = () => { lin.offen.add(b.dataset.mehr); linDraw(); });
  linCode(f);
  if (!k.fehlt) bsZeigen($("#lin-bs"), lin.quelle, lin.seite === "ziel" && k.art !== "Paket" ? k.partner : k.id);
}

async function linCode(f) {
  const l = T().li, g = lin.g, k = g.k[f];
  let text = "";
  if (!k.fehlt) try { text = (await api(`/api/quellen/code?${linApi()}&id=${encodeURIComponent(k.id)}`)).text; } catch (e) { /* kein Code */ }
  if (!$("#lin-code") || lin.focus !== k.id) return;
  if (!text) { $("#lin-code").innerHTML = `<p class="muted" style="padding:6px">${l.nocode}</p>`; return; }
  const lines = text.split("\n"), marks = new Map();
  const namen = (es, w) => new Set(es.map((e) => g.k[e[w]].name.toUpperCase()));
  const rein = namen([...g.rein[f].filter((e) => e[2] !== "schreibt")], 0), ruft = namen(g.raus[f].filter((e) => e[2] === "ruft"), 1), raus = namen(g.raus[f].filter((e) => e[2] === "schreibt"), 1);
  lines.forEach((z, i) => {
    const w = z.replace(/'[^']*'/g, "").replace(/--.*$/, "").toUpperCase().match(/[\w$#]+/g) || [];
    if (k.art === "Tabelle") return;
    if (w.some((x) => raus.has(x))) marks.set(i, "c-gruen");
    else if (w.some((x) => rein.has(x) || ruft.has(x))) marks.set(i, "c-gelb");
  });
  $("#lin-code").innerHTML = codeTabelle(lines, marks);
}

// ---------------------------------------------------------------- Start: Datenbanken und Objekttypen
async function loadInhalt() {
  const el = $("#inhalt");
  if (!el) return;
  if (!form.quelle) { el.textContent = T().need_source; return; }
  if (form.inhalt && form.inhalt.src === form.quelle) return drawInhalt();
  el.innerHTML = `<p class="muted"><span class="pulse"></span> ${T().s2_lade}</p>`;
  try {
    const q = form.quelle, d = await api(`/api/quellen/inhalt?quelle=${encodeURIComponent(q)}`);
    if (q !== form.quelle) return;
    form.inhalt = { src: form.quelle, dbs: d.datenbanken };
    const arten = new Set(); d.datenbanken.forEach((x) => Object.keys(x.arten).forEach((a) => arten.add(a)));
    form.inhalt.arten = ARTEN.filter((a) => arten.has(a)).concat([...arten].filter((a) => !ARTEN.includes(a)));
    form.dbOn = new Set(d.datenbanken.map((x) => x.name));
    form.artOn = new Set(form.inhalt.arten);
    drawInhalt();
  } catch (e) { el.innerHTML = `<p class="bad">${esc(e.message)}</p>`; }
}

function drawInhalt() {
  const t = T(), el = $("#inhalt"), d = form.inhalt;
  if (!el || !d) return;
  const sum = (a) => d.dbs.filter((x) => form.dbOn.has(x.name)).reduce((s, x) => s + (x.arten[a] || 0), 0);
  el.innerHTML = `<div class="scroll-x"><table class="inh"><thead><tr><th><label><input type="checkbox" id="db-all" ${form.dbOn.size === d.dbs.length ? "checked" : ""}> ${t.s2_db}</label></th>
      ${d.arten.map((a) => `<th class="num"><label><input type="checkbox" data-art="${esc(a)}" ${form.artOn.has(a) ? "checked" : ""}> ${esc(t.art[a] || a)}</label></th>`).join("")}</tr></thead>
    <tbody>${d.dbs.map((x) => `<tr class="${form.dbOn.has(x.name) ? "" : "off"}"><td><label><input type="checkbox" data-db="${esc(x.name)}" ${form.dbOn.has(x.name) ? "checked" : ""}> ${esc(x.name)}</label></td>
      ${d.arten.map((a) => `<td class="num ${form.artOn.has(a) ? "" : "off"}">${x.arten[a] || "·"}</td>`).join("")}</tr>`).join("")}
      <tr class="sum"><td>${t.s2_sum}</td>${d.arten.map((a) => `<td class="num ${form.artOn.has(a) ? "" : "off"}">${form.artOn.has(a) ? sum(a) : "·"}</td>`).join("")}</tr></tbody></table></div>`;
  $("#db-all").onchange = (e) => { form.dbOn = new Set(e.target.checked ? d.dbs.map((x) => x.name) : []); drawInhalt(); };
  $$("#inhalt [data-db]").forEach((c) => c.onchange = () => { c.checked ? form.dbOn.add(c.dataset.db) : form.dbOn.delete(c.dataset.db); drawInhalt(); });
  $$("#inhalt [data-art]").forEach((c) => c.onchange = () => { c.checked ? form.artOn.add(c.dataset.art) : form.artOn.delete(c.dataset.art); drawInhalt(); });
}

// ---------------------------------------------------------------- Merkliste
// Rechtsklick auf Objekte, Namen und Code. Elemente mit `data-mk` nennen ihr Objekt; Code
// darin kann zeilenweise oder als Markierung auf die Liste.
const mk = (o) => ` data-mk="${esc(JSON.stringify(o))}"`;
const mkZeile = (r) => ({ name: r.art === "Skript" ? r.name : `${r.sdb}.${r.sname}`, art: r.art, ort: r.loc ? r.loc.file : "",
  link: "#" + new URLSearchParams({ lauf: current.id, tab: "uebersicht", objekt: zielKey(r) }) });
const mkKnoten = (k) => ({ name: linVoll(k), art: k.fehlt ? "Name" : k.art, ort: k.art === "Skript" ? k.id : "", link: linHash(k.id, null) });

// Objektname unter dem Mauszeiger, z. B. `DB.dbo.NAME` oder `Skript_2018-01-31.sql`
function wortBei(x, y, code) {
  let node, off;
  if (document.caretPositionFromPoint) { const c = document.caretPositionFromPoint(x, y); if (c) { node = c.offsetNode; off = c.offset; } }
  else if (document.caretRangeFromPoint) { const c = document.caretRangeFromPoint(x, y); if (c) { node = c.startContainer; off = c.startOffset; } }
  if (!node || node.nodeType !== 3) return "";
  // Der Punkt muss wirklich im Text liegen, nicht daneben
  const rg = document.createRange(); rg.selectNodeContents(node);
  if (![...rg.getClientRects()].some((b) => x >= b.left - 2 && x <= b.right + 2 && y >= b.top - 2 && y <= b.bottom + 2)) return "";
  const re = code ? /\[[^\]\n]+\](\.*(\[[^\]\n]+\]|[\w$#]+))*|[\w$#äöüÄÖÜ]+(\.+(\[[^\]\n]+\]|[\w$#äöüÄÖÜ]+))*/g : /[\w$#äöüÄÖÜ[\].-]+/g;
  for (const m of node.data.matchAll(re)) {
    if (off < m.index || off > m.index + m[0].length) continue;
    const w = m[0].replace(/[[\]]/g, "").replace(/^[.-]+|[.-]+$/g, "");
    return w.length > 3 && /[_.]/.test(w) && /[A-Za-z]{2}/.test(w) ? w : "";
  }
  return "";
}

// Markierte oder angeklickte Code-Zeilen
function codeBei(ev, zelle) {
  const sel = getSelection(), tr = (n) => { const e = n && (n.nodeType === 1 ? n : n.parentElement); return e && e.closest(".code-t tr"); };
  const nr = (r) => { const n = r.querySelector(".ln"); return n ? n.textContent.trim() : ""; };
  if (!sel.isCollapsed && sel.rangeCount) {
    const rg = sel.getRangeAt(0), a = tr(rg.startContainer), b = tr(rg.endContainer);
    if (a && b && a.parentNode === b.parentNode && a.closest(".code-t").contains(zelle)) {
      if (a === b) return { code: sel.toString().trim(), von: nr(a), bis: nr(a), markiert: true };
      const alle = [...a.parentNode.children], teil = alle.slice(alle.indexOf(a), alle.indexOf(b) + 1);
      const nrs = teil.map(nr).filter(Boolean);
      return { code: teil.map((r) => r.querySelector(".lc").textContent.replace(/\u00a0/g, "")).join("\n"), von: nrs[0] || "", bis: nrs[nrs.length - 1] || "", markiert: true };
    }
  }
  const r = zelle.closest("tr");
  return r && nr(r) ? { code: r.querySelector(".lc").textContent.trim(), von: nr(r), bis: nr(r), markiert: false } : null;
}

let mkMenu = null;
function mkZu() { if (mkMenu) { mkMenu.remove(); mkMenu = null; } }
document.addEventListener("click", (e) => { if (mkMenu && !e.composedPath().includes(mkMenu)) mkZu(); });
// Namen der Listen und die zuletzt benutzte; dahin geht der nächste Eintrag
let mkListen = [];
const mkAktiv = () => { const l = localStorage.getItem("merkliste"); return mkListen.includes(l) ? l : mkListen[0] || ""; };
async function mkApi(b) {
  const p = pid, r = await api("/api/merkliste", b && { method: "POST", body: JSON.stringify(b) });
  if (p === pid) mkListen = r.listen;
  return r;
}
document.addEventListener("keydown", (e) => { if (e.key === "Escape") mkZu(); });
// Nachscrollen direkt nach dem Klick schliesst das Menü nicht
let mkZeit = 0;
document.addEventListener("scroll", (e) => { if (Date.now() - mkZeit > 250 && !(mkMenu && mkMenu.contains(e.target))) mkZu(); }, true);
document.addEventListener("contextmenu", (ev) => {
  mkZu();
  // Mit Umschalttaste und in Eingabefeldern bleibt das Menü des Browsers
  if (ev.shiftKey || !ev.target.closest || !ev.target.closest("#app") || ev.target.closest("input, textarea, select")) return;
  const t = T().mk, el = ev.target.closest("[data-mk]"), obj = el ? JSON.parse(el.dataset.mk) : null, zelle = ev.target.closest(".code-t .lc, .code-t .ln");
  const items = [], kurz = (n) => (n.length > 60 ? n.slice(0, 58) + "…" : n), txt = getSelection().toString().trim();
  const c = zelle && obj ? codeBei(ev, zelle) : null;
  if (c && c.code) {
    const ort = c.von ? `${c.von === c.bis ? t.z : t.zn} ${c.von}${c.von === c.bis ? "" : "–" + c.bis}` : "";
    items.push([c.markiert ? t.m_sel : fmt(t.m_line, { n: c.von }), { name: obj.name, art: "Code", ort, seite: obj.seite || "", code: c.code, link: obj.link }]);
  } else if (txt && !zelle) items.push([t.m_txt, { name: kurz(txt.split("\n")[0]), art: "Name", code: txt.length > 60 || txt.includes("\n") ? txt : "", link: location.hash }]);
  const wort = wortBei(ev.clientX, ev.clientY, !!zelle);
  if (wort && !(obj && obj.name.toLowerCase().endsWith(wort.toLowerCase()) && !zelle) && !(txt && !zelle)) items.push([fmt(t.m_name, { n: kurz(wort) }), { name: wort, art: "Name", link: (obj && obj.link) || location.hash }]);
  if (obj) items.push([fmt(t.m_obj, { n: kurz(obj.name) }), { name: obj.name, art: obj.art, ort: obj.ort || "", link: obj.link }]);
  if (!items.length) return;
  ev.preventDefault();
  mkMenu = document.createElement("div");
  mkMenu.className = "mkmenu"; mkMenu.setAttribute("role", "menu");
  mkZeit = Date.now();
  document.body.append(mkMenu);
  const menu = mkMenu;
  // Oben, was aufgenommen wird; darunter die Liste, in die es kommt
  const zeichnen = (neu, fehler) => {
    const aktiv = mkAktiv();
    menu.innerHTML = `<div class="mkh">${esc(fmt(t.l_auf, { l: aktiv }))}</div>`
      + items.map(([l], i) => `<button type="button" role="menuitem" data-i="${i}">${esc(l)}</button>`).join("")
      + `<hr><div class="mkh">${t.l_wahl}</div><div class="mkls">${mkListen.map((l, i) => `<button type="button" role="menuitemradio" aria-checked="${l === aktiv}" data-l="${i}"><span class="mkc">${l === aktiv ? "✓" : ""}</span>${esc(l)}</button>`).join("")}</div>`
      + (neu ? `<form><input type="text" maxlength="80" placeholder="${t.l_name}"><button class="btn2">${t.l_ok}</button></form>${fehler ? `<div class="bad">${esc(fehler)}</div>` : ""}`
        : `<button type="button" role="menuitem" data-neu="1">${t.l_neu}</button>`)
      + (txt ? `<hr><button type="button" role="menuitem" data-copy="1">${t.m_copy}</button>` : "");
    menu.style.left = Math.max(4, Math.min(ev.clientX, innerWidth - menu.offsetWidth - 8)) + "px";
    menu.style.top = Math.max(4, Math.min(ev.clientY, innerHeight - menu.offsetHeight - 8)) + "px";
    menu.querySelectorAll("[data-i]").forEach((b) => b.onclick = () => { mkZu(); merken(items[Number(b.dataset.i)][1]); });
    menu.querySelectorAll("[data-l]").forEach((b) => b.onclick = () => { localStorage.setItem("merkliste", mkListen[Number(b.dataset.l)]); zeichnen(); });
    const n = menu.querySelector("[data-neu]"), k = menu.querySelector("[data-copy]"), f = menu.querySelector("form");
    if (n) n.onclick = () => zeichnen(true);
    if (k) k.onclick = () => { navigator.clipboard ? navigator.clipboard.writeText(txt) : document.execCommand("copy"); mkZu(); };
    if (f) f.onsubmit = async (e) => {
      e.preventDefault();
      const name = f.querySelector("input").value.trim();
      if (!name) return;
      try { await mkApi({ liste_neu: name }); localStorage.setItem("merkliste", name); if (mkMenu === menu) zeichnen(); }
      catch (err) { if (mkMenu === menu) { zeichnen(true, err.message); menu.querySelector("input").value = name; } }
    };
    (f ? f.querySelector("input") : menu.querySelector("button")).focus({ preventScroll: true });
  };
  zeichnen();
  // Listen auffrischen, falls sie anderswo geändert wurden
  const alt = mkListen.join("\n");
  mkApi().then(() => { if (mkMenu === menu && !menu.querySelector("form") && mkListen.join("\n") !== alt) zeichnen(); }).catch(() => {});
});

// Eintrag anlegen; danach kurz ein Feld für die Notiz anbieten
async function merken(e) {
  const t = T().mk;
  $$(".mktoast").forEach((x) => x.remove());
  const box = document.createElement("div");
  box.className = "mktoast"; box.setAttribute("role", "status");
  document.body.append(box);
  let zeitgeber;
  const weg = (ms) => { clearTimeout(zeitgeber); zeitgeber = setTimeout(() => box.remove(), ms); };
  try {
    const r = await mkApi({ neu: Object.assign({ liste: mkAktiv() }, e) });
    const x = r.eintraege.find((y) => y.id === r.id);
    box.innerHTML = `<b>${esc(fmt(r.neu ? t.ok : t.dup, { l: x.liste, n: e.name + (e.art === "Code" && e.ort ? ", " + e.ort : "") }))}</b><form><input type="text" placeholder="${t.note_ph}" value="${esc(x.notiz)}"><button class="btn2">OK</button></form>`;
    const i = box.querySelector("input");
    i.onfocus = () => clearTimeout(zeitgeber); i.onblur = () => weg(4000);
    box.querySelector("form").onsubmit = async (ev) => {
      ev.preventDefault();
      try { await mkApi({ id: r.id, notiz: i.value }); box.remove(); }
      catch (err) { box.insertAdjacentHTML("beforeend", `<span class="bad">${esc(err.message)}</span>`); }
      if (view === "merkliste") renderMerkliste();
    };
    weg(8000);
  } catch (err) { box.innerHTML = `<span class="bad">${esc(err.message)}</span>`; weg(8000); }
}

let mkAlle = false;
async function renderMerkliste() {
  const tt = T(), t = tt.mk;
  history.replaceState(null, "", "#merkliste");
  $("#app").innerHTML = `<div class="card nl mkl"><h2>${t.t}</h2><div class="help">${t.help}</div><p class="muted">${tt.loading}</p></div>`;
  let d;
  try { d = await mkApi(); } catch (e) { $(".mkl p").outerHTML = `<p class="bad">${esc(e.message)}</p>`; return; }
  if (view !== "merkliste") return;
  const offen = new Set();
  const draw = (list) => {
    const aktiv = mkAktiv(), drin = list.filter((e) => e.liste === aktiv);
    const rows = list.map((e, i) => ({ e, i })).filter(({ e }) => e.liste === aktiv && (mkAlle || e.status !== "erledigt"));
    // Nachbarn in der gezeigten Liste, damit ↑ und ↓ auch bei ausgeblendeten stimmen
    const nach = (n, d) => (rows[n + d] ? rows[n + d].i : rows[n].i);
    const body = rows.map(({ e, i }, n) => `<tr class="st-${e.status === "erledigt" ? "verworfen" : "offen"}"><td class="num">${n + 1}</td>
        <td><b class="mkn">${esc(e.name)}</b>${e.ort ? `<div class="muted mkn">${esc(e.ort)}</div>` : ""}<div>${e.link ? `<button type="button" class="link" data-auf="${i}">${t.open} →</button> ` : ""}${e.code ? `<button type="button" class="link" data-code="${e.id}">${t.show}</button>` : ""}</div></td>
        <td>${esc(t.art[e.art] || tt.art[e.art] || e.art)}${e.seite ? `<div class="muted">${esc(e.seite)}</div>` : ""}</td>
        <td><input type="text" data-no="${e.id}" value="${esc(e.notiz)}" title="${esc(e.notiz)}" placeholder="${t.note_ph}">${mkListen.length > 1 ? `<label class="mkli"><small class="muted">${t.l_wahl}</small> <select data-li="${e.id}" title="${t.l_move}">${mkListen.map((l) => `<option ${l === aktiv ? "selected" : ""}>${esc(l)}</option>`).join("")}</select></label>` : ""}</td>
        <td><select data-st="${e.id}">${["offen", "erledigt"].map((x) => `<option value="${x}" ${x === e.status ? "selected" : ""}>${t.st[x]}</option>`).join("")}</select><div class="muted"><small>${esc(e.erfasst)}</small></div></td>
        <td class="nl-btn"><button type="button" title="${tt.nl_top}" data-mv="${e.id}" data-to="${rows[0].i}">⤒</button> <button type="button" title="${tt.nl_up}" data-mv="${e.id}" data-to="${nach(n, -1)}">↑</button>
          <button type="button" title="${tt.nl_down}" data-mv="${e.id}" data-to="${nach(n, 1)}">↓</button> <button type="button" title="${tt.nl_del}" data-del="${e.id}">✕</button></td></tr>
      ${e.code ? `<tr data-det="${e.id}" ${offen.has(e.id) ? "" : "hidden"}><td></td><td colspan="5"><pre class="code">${esc(e.code)}</pre></td></tr>` : ""}`).join("");
    $(".mkl").innerHTML = `<h2>${t.t}</h2><div class="help">${t.help}</div>
      <div class="mktabs">${mkListen.map((l, i) => `<button type="button" class="btn2 ${l === aktiv ? "on" : ""}" data-tab-l="${i}">${esc(l)} <small>${list.filter((e) => e.liste === l && e.status !== "erledigt").length}</small></button>`).join("")}
        <button type="button" class="btn2" id="mk-lneu">${t.l_neu_kurz}</button>
        <span class="mkt-r"><button type="button" class="link" id="mk-lum">${t.l_um}</button> · <button type="button" class="link" id="mk-lweg">${t.l_weg}</button></span></div>
      <form class="row mk-add" id="mk-add"><input type="text" id="mk-name" placeholder="${t.add_ph}"><input type="text" id="mk-note" placeholder="${t.note_ph}"><button class="btn2">${t.add}</button></form>
      <div class="row" style="gap:14px;margin:8px 0"><button type="button" class="btn2" id="mk-md">${tt.nl_md}</button><label><input type="checkbox" id="mk-all" ${mkAlle ? "checked" : ""}> ${t.done}</label><span id="mk-msg"></span></div>
      ${rows.length ? `<table class="grid"><thead><tr>${t.cols.map((c) => `<th>${c}</th>`).join("")}</tr></thead><tbody>${body}</tbody></table>` : `<p class="muted">${t.empty}</p>`}`;
    const fehler = (e) => { $("#mk-msg").innerHTML = `<span class="bad">${esc(e.message)}</span>`; };
    const post = async (b, dann) => { try { const r = await mkApi(b); if (dann) dann(); draw(r.eintraege); } catch (e) { fehler(e); } };
    const waehle = (l) => localStorage.setItem("merkliste", l);
    $$(".mkl [data-tab-l]").forEach((x) => x.onclick = () => { waehle(mkListen[Number(x.dataset.tabL)]); draw(list); });
    $("#mk-lneu").onclick = () => { const n = (prompt(t.l_name) || "").trim(); if (n) post({ liste_neu: n }, () => waehle(n)); };
    $("#mk-lum").onclick = () => { const n = (prompt(t.l_um_q, aktiv) || "").trim(); if (n && n !== aktiv) post({ liste_um: aktiv, name: n }, () => waehle(n)); };
    $("#mk-lweg").onclick = () => { if (confirm(fmt(t.l_weg_q, { l: aktiv, n: drin.length }))) post({ liste_weg: aktiv }); };
    const on = (attr, f) => $$(`.mkl [data-${attr}]`).forEach((x) => f(x));
    on("st", (x) => x.onchange = () => post({ id: Number(x.dataset.st), status: x.value }));
    on("no", (x) => x.onchange = () => post({ id: Number(x.dataset.no), notiz: x.value }));
    on("li", (x) => x.onchange = () => post({ id: Number(x.dataset.li), liste: x.value }));
    on("mv", (x) => x.onclick = () => post({ id: Number(x.dataset.mv), nach: Number(x.dataset.to) }));
    on("del", (x) => x.onclick = () => { if (confirm(t.del_q)) post({ id: Number(x.dataset.del), loeschen: true }); });
    on("code", (x) => x.onclick = () => { const id = Number(x.dataset.code); offen.has(id) ? offen.delete(id) : offen.add(id); $(`.mkl [data-det="${id}"]`).hidden = !offen.has(id); });
    on("auf", (x) => x.onclick = () => { history.pushState(null, "", list[Number(x.dataset.auf)].link); wantObjekt = new URLSearchParams(location.hash.slice(1)).get("objekt"); route(); });
    $("#mk-add").onsubmit = (ev) => { ev.preventDefault(); const name = $("#mk-name").value.trim(); if (name) post({ neu: { liste: aktiv, name, art: /\.sql$/i.test(name) ? "Skript" : "Name", notiz: $("#mk-note").value.trim() } }); };
    $("#mk-all").onchange = (ev) => { mkAlle = ev.target.checked; draw(list); };
    $("#mk-md").onclick = async () => {
      try {
        const a = document.createElement("a");
        a.href = URL.createObjectURL(new Blob([await api(`/api/merkliste.md?liste=${encodeURIComponent(aktiv)}`)], { type: "text/markdown" }));
        a.download = `merkliste_${aktiv.replace(/[^\wäöüÄÖÜ-]+/g, "_")}.md`; a.click(); URL.revokeObjectURL(a.href);
      } catch (e) { fehler(e); }
    };
  };
  draw(d.eintraege);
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
const ARTEN = ["Tabelle", "View", "Procedure", "Function", "Trigger", "Synonym", "Sequence", "Skript", "Paket"];

// Alle Objekte eines Laufs mit Stand der Übersetzung, des Einspielens und des Objekttests
async function loadRows(fresh) {
  const running = current.job && (current.job.status === "läuft" || current.job.status === "wartet");
  if (cache.rows && !(fresh && running)) return cache.rows;
  const b = await file("bericht.json");
  if (!b) return null;
  const run = (await file("einspielen.json")) || (await file("pruefung.json"));
  const test = await file("objekttest.json");
  const rows = [];
  const add = (r) => rows.push(Object.assign({ missing: [], llm: [], manual: [], notes: [], fragen: [], dep: null, test: null }, r));
  // Tabellen: «Warnung» heisst hier «wird angelegt, mit Hinweis», kein Fehler
  const srcDb = {};
  for (const d of b.databases || []) srcDb[d.name.toUpperCase()] = d.source;
  for (const t of b.tables || []) add({ art: "Tabelle", db: t.database, name: t.name, sdb: t.source_database, sname: t.source_name, sschema: t.source_schema, status: t.status,
    manual: (t.messages || []).filter((m) => m.level !== "Info").map((m) => m.text),
    llm: (t.messages || []).filter((m) => m.level === "Warnung").map((m) => m.text.replace(/ (UX|IX|X)_\w+ /, " … ")),
    gruende: (t.messages || []).map((m) => (m.level === "Info" ? "Info: " : m.level === "Warnung" ? "Hinweis: " : "") + m.text).concat(t.deferred || []),
    ziel: t.ddl, quelle: t.source_sql || null, loc: t.loc });
  for (const v of b.views || []) add({ art: "View", db: v.database, name: v.name, sdb: v.source_database, sname: v.source_name, sschema: v.source_schema, status: v.status, missing: v.missing, llm: v.llm_reasons,
    gruende: [...v.llm_reasons.map((r) => "LLM: " + r), ...v.missing.map((m) => "fehlt: " + m)], ziel: v.sql, quelle: v.source_sql, loc: v.loc });
  for (const p of b.procs || []) add({ art: "Procedure", db: p.database, name: p.name, sdb: p.source_database, sname: p.source_name, sschema: p.source_schema, notes: p.notes, status: p.status, missing: p.missing, llm: p.llm_reasons,
    gruende: [...p.llm_reasons.map((r) => "LLM: " + r), ...p.missing.map((m) => "fehlt: " + m), ...p.notes.map((n) => "Hinweis: " + n)], ziel: p.sql, quelle: p.source_sql, loc: p.loc });
  for (const o of b.objects || []) add({ art: o.kind, db: o.database, name: o.name, sdb: o.source_database, sname: o.source_name, sschema: o.source_schema, notes: o.notes, status: o.status, missing: o.missing, llm: o.llm_reasons, manual: o.manual,
    gruende: [...o.manual, ...o.missing.map((m) => "fehlt: " + m), ...o.llm_reasons.map((r) => "offen: " + r), ...o.notes.map((n) => "Hinweis: " + n)],
    ziel: o.sql.join(";\n\n"), quelle: o.source_sql, loc: o.loc });
  for (const s of b.scripts || []) {
    const g = [], miss = new Set(), llm = new Set(), notes = [];
    s.batches.forEach((x) => {
      x.missing.forEach((m) => { miss.add(m); g.push(`Zeile ${x.loc.line} fehlt: ${m}`); });
      x.llm_reasons.forEach((r) => { llm.add(r); g.push(`Zeile ${x.loc.line} offen: ${r}`); });
      (x.notes || []).forEach((n) => notes.push(n));
    });
    add({ art: "Skript", db: s.database, name: s.file.split("/").pop(), sdb: srcDb[s.database.toUpperCase()] || s.database, notes, status: s.status, gruende: g, missing: [...miss], llm: [...llm],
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
  fragen: { f: (r) => r.fragen && r.fragen.length > 0, g: (r) => r.fragen.map((q) => q.titel), by: "g_reason" },
};
// Fehlermeldungen ohne Objektnamen gruppieren: Code und Anfang der Meldung
const errGroup = (e) => (e || "–").replace(/'[^']*'/g, "'…'").replace(/\b\w+\.\w+\b/g, "…").slice(0, 110);




function depText(r) {
  if (!r.dep) return "";
  const o = T().ov;
  return { ok_rule: `<span class="st-Ok">${o.ok_rule}</span>`, ok_llm: `<span class="st-Ok">${o.ok_llm}</span> <small class="muted">${r.dep.calls}×</small>${r.dep.review && r.dep.review.length ? ` <span class="pill rev">${T().rev_pill}</span>` : ""}`,
    bad: `<span class="bad">${o.bad}</span>`, skip: `<span class="muted">${o.skip}</span>` }[r.dep.state];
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
    <div id="pfade"></div>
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
  renderPfade();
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
    await askToken(); await loadInfo(); await loadProjekte().catch(() => {}); await loadJobs(); shell();
  };
}

// ---------------------------------------------------------------- Start

$$("nav button").forEach((b) => b.onclick = () => go(b.dataset.view));
// Adresse auswerten
function route() {
  // Link auf einen Lauf (#lauf=…&tab=…) öffnet die Ergebnisse, sonst «Neuer Lauf»
  const h = new URLSearchParams(location.hash.slice(1));
  if (h.get("lauf")) go("ergebnisse", Number(h.get("lauf")), h.get("tab"));
  else if (h.has("projekte")) go("projekte");
  else if (h.has("nachlieferung")) go("nachlieferung");
  else if (h.has("merkliste")) go("merkliste");
  else if (h.has("todos")) { if (h.get("todos") || h.get("todo")) td.bereich = h.get("todos"); go("todos", null, h.get("todo") || undefined); }
  else if (h.has("wissen")) go("wissen", null, h.get("seite") ? [h.get("wissen"), h.get("seite")] : undefined);
  else if (h.has("lineage")) {
    const l = (k) => (h.get(k) || "").split("|").filter(Boolean), p = projVon(h.get("quelle"));
    if (p) setProjekt(p.id);
    linSetzen(h.get("quelle") || form.quelle, l("db"), l("art"), h.get("objekt"), h.get("seite") === "ziel" ? "ziel" : "quelle", Number(h.get("lin_lauf")) || null);
    lin.db = h.get("offen"); lin.aussen = h.has("aussen"); go("lineage");
  }
  else shell();
}

// Zurück im Browser führt von einer geöffneten Stelle wieder auf die Merkliste
window.onpopstate = () => { if (location.hash === "#merkliste") go("merkliste"); };

(async () => {
  try {
    const tok = localStorage.getItem("token");
    const r = await fetch("/api/ich", { headers: tok ? { Authorization: "Bearer " + tok } : {} });
    const ich = await r.json();
    me = ich.name;
    if (ich.anmeldung_noetig) await askToken();
  } catch (e) { /* Dienst nicht erreichbar: loadInfo meldet es */ }
  await loadInfo();
  try { await loadProjekte(); } catch (e) { /* loadInfo meldet es */ }
  await loadJobs();
  mkApi().catch(() => {});
  route();
  setInterval(loadJobs, 3000);
  setInterval(ramTakt, 10000);
  setInterval(refreshProjekte, 10000);
  window.addEventListener("focus", refreshProjekte);
})();
