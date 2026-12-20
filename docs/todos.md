# mAIgrate – Todos

Stand: 2026-12-18. Hintergrund und Entscheide stehen in [`konzept.md`](konzept.md).

Status: `offen`, `in Arbeit`, `erledigt`. Stufe = Ausbaustufe im Konzept.

## Quellen

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| Q1 | Zip oder Verzeichnis mit exportierten Skripten lesen | 1 | erledigt (2026-12-16) |
| Q2 | Teil der Quelle wählen (Auslegung: Verzeichnis lesen konnte mAIgrate schon, Q1): `--nur`/`--ohne` mit Ordnern oder Mustern (`*`, `**`, `?`), auch als `[source] include`/`exclude`; für Zip und Verzeichnis | 6 | erledigt (2026-12-17) |
| Q3 | Direkt aus einem Git-Repository lesen (URL, Branch) | 6 | offen |
| Q4 | Direkt aus einer MS-SQL-Datenbank lesen (Metadaten aus `sys.*`), über einen MS-SQL-MCP-Server | 6 | offen |

## Objektarten

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| O1 | Datenbanken anlegen (`CREATE DATABASE`, Name aus `USE` mit Präfix) | 2 | erledigt (2026-12-16) |
| O2 | Tabellen | 1 | erledigt (2026-12-16) |
| O3 | Primary Key und Primary Index | 1 | erledigt (2026-12-16) |
| O4 | Indizes: USI; NUSI per Schalter `create_nusi`; Filtered Index weglassen | 3 | erledigt (2026-12-16) |
| O5 | Constraints aus `ALTER TABLE` (PK, Unique, FK als Soft-RI, CHECK, DEFAULT); CHECK mit Funktionen in Stufe 4 | 3 | erledigt (2026-12-16) |
| O6 | Views: Regeln, LLM, Reparaturschleife, `--views-only` | 4 | erledigt (2026-12-16) |
| O7 | Stored Procedures: Regeln, LLM, Reparatur mit Diagnose über `EXPLAIN`, `--procs-only`, `--procs-sample`. Im Bestand 135 von 306 über Regeln, 0 mit LLM-Bedarf, 171 blockiert durch fehlende Objekte (U9, U16). Stichprobe 20 am 2026-12-18 erneut eingespielt. Voller Lauf über alle Procedures nur auf Kommando | 5 | erledigt (2026-12-18) |
| O8 | Functions: skalar mit `RETURN ausdruck` als SQL-UDF, Table-Function ohne Parameter als View, Rest manuell mit Grund; GRANTs für Aufrufer. Auf Teradata mit eigenen Beispielen geprüft (Golden-Fall `objekte`) | 5 | erledigt (2026-12-17) |
| O9 | Trigger: `AFTER`/`FOR` als Statement-Trigger je Ereignis mit `inserted`/`deleted`; `INSTEAD OF` und Sonderfälle manuell. Auf Teradata mit Daten geprüft | 5 | erledigt (2026-12-17) |
| O10 | Synonyme: auf Tabelle/View als View, auf Procedure/Function direkt aufs Ziel. Sequences: manuell mit Vorschlag (Teradata kennt keine) | 5 | erledigt (2026-12-17) |
| O11 | DML-Skripte als Teradata-SQL je Datei (`sql/<db>/skripte/`): Statements über die Regeln, Batches mit Variablen als temporäre Procedure, `SELECT … INTO` als `CREATE TABLE … AS … WITH DATA`, `CREATE INDEX`, DROP-Prolog, `SELECT @v = AGG()`. Im Bestand 36 Skripte, 976 Batches: 237 über Regeln, 20 ohne Regel, 719 mit fehlenden Objekten (U9). Ausführen gehört zu T3 | 5 | erledigt (2026-12-17) |
| O12 | Kommentare: `COMMENT ON` aus `MS_Description`. Kopfkommentar nicht genutzt, er enthält nur Standardtext | 3 | erledigt (2026-12-16) |

## Frontends

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| F1 | CLI mit Backend als Bibliothek (`maigrate-core`, `maigrate-cli`); Befehle `analyse`, `translate` | 1 | erledigt (2026-12-16) |
| F4 | Fortschritt: Ereignisse im Backend (`Progress`), Anzeige mit Restzeit in der CLI | 5 | erledigt (2026-12-17) |
| F5 | Zugangs-Token für die API (`[server] token`), Abfrage in der Oberfläche; für den Zugriff im lokalen Netz | 7 | erledigt (2026-12-17) |
| F6 | Oberfläche überarbeitet: Quelle aus Liste wählen oder Zip hochladen, Ordner per Häkchen statt Muster, Schritte mit Erklärungen, Einstellungen mit Sprache Deutsch/Englisch | 7 | erledigt (2026-12-17) |
| F7 | Anmeldung mit Benutzer und Passwort (Argon2, Sitzungen 12 h), `maigrate passwort <name>`, Passwort ändern und Abmelden in der Oberfläche; vorerst nur Rolle admin | 7 | erledigt (2026-12-17) |
| F9 | Dienst als Docker-Container (`deploy/dienst.sh`, `deploy/Dockerfile`): unabhängig von einer Sitzung, startet von selbst neu | 7 | erledigt (2026-12-17) |
| F10 | Oberfläche aufgeteilt: Tab «Neuer Lauf» (Formular, laufende Läufe) und Tab «Ergebnisse» (Läufe nach Art gruppiert: eingespielt, geprüft, Objekttest, nur übersetzt/geplant). Im Lauf eine Gesamtansicht je Objektart (über Regeln, LLM nötig, Objekt fehlt; eingespielt ok über Regeln/mit LLM, nicht ok, LLM-Aufrufe; Objekttest) mit Drill-down: Zahl → Gruppen nach Grund bzw. fehlendem Objekt → Objekte → Quelle und Ziel | 7 | erledigt (2026-12-18) |
| F11 | Ordnerbaum: Unterordner auch dann wählbar, wenn der Ordner darüber abgewählt ist (Häkchen je Ordner, Ordner darüber zeigt «teilweise»). Neues Muster `ordner/*` = nur Dateien direkt im Ordner | 7 | erledigt (2026-12-18) |
| F12 | Live-Status während eines Laufs: aktuelles Objekt und was gerade passiert (z. B. LLM-Aufruf), fertige Objekte mit ok/Fehler; Klick auf ein Objekt zeigt MS SQL und Teradata nebeneinander | 7 | erledigt (2026-12-18) |
| F13 | Oberfläche farbiger: Farben je Laufart und Stand, Kennzahlen mit Farbfläche, Balken | 7 | erledigt (2026-12-18) |
| F14 | Tabellen: MS SQL (ab `CREATE TABLE`) und Teradata nebeneinander. Tabellen mit Hinweis (z. B. `NO PRIMARY INDEX` nach Regel 3, Filtered Index weggelassen) als «ok, mit Hinweis» in Blau statt «Warnung»: wird angelegt, nicht ideal, kein Fehler; Erklärung und Abhilfe im Detail | 7 | erledigt (2026-12-18) |
| F15 | Oberfläche nach dem Ablauf: Start mit Auswahl nach Datenbank und Objekttyp (Tabelle mit Anzahl, Häkchen je Zeile und Spalte). Je Lauf Übersicht nach Datenbank und Objekttyp mit Spalte Rückfragen → Klick auf Zahl zeigt die Objekte → Objektseite mit Code alt und neu, farbig markiert, Befunden, Rückfragen samt Vorschau und Chat zum Objekt (LLM sieht den Code). Tabs Gesamtansicht, Objekte und Chat zusammengelegt, Rest unter «Mehr». Aufruf-Rückfragen nur, wenn der Lauf solche Aufrufe hat | 8 | erledigt (2026-12-18) |
| F16 | Lineage der Quelle aus dem MS-SQL-Code, immer für die Auswahl aus dem Zip: Datenbanken als Graph, je Objekt Vorgänger und Nachfolger mit Code. Liest, schreibt, ruft auf, nutzt Function; fehlende Objekte auf Wunsch grau | 8 | erledigt (2026-12-19) |
| F17 | Lineage des Ziels aus dem Teradata-Code, gleiche Ansicht wie F16, umschaltbar; Code aus einem Lauf oder nach den heutigen Regeln | 5 | erledigt (2026-12-19) |
| F18 | Merkliste: mit Rechtsklick Skripte, Objekte, Namen und Code-Stellen merken; Reihenfolge, Status, Notiz, Sprung zur Stelle, Markdown | 7 | erledigt (2026-12-19) |
| F19 | Mehrere Merklisten: im Rechtsklick-Menü Liste wählen oder neu anlegen; in der Ansicht Reiter, umbenennen, löschen, Einträge verschieben | 7 | erledigt (2026-12-19) |
| F20 | SSIS-Pakete (`.dtsx`) in der Lineage von Quelle und Ziel: Datenflüsse und «Execute SQL»-Tasks verbinden die Stufen eines DWH, wenn weder View noch Procedure noch Skript das tut | 8 | erledigt (2026-12-20) |
| F21 | Beladung (ETL) in der Lineage kennzeichnen: Pfeile zwischen Datenbanken mit Anzahl Procedures, Skripte und SSIS-Schritte, Liste der Lader, Tabellen ohne Beladung | 8 | erledigt (2026-12-20) |
| F22 | Beschreibung je Objekt durch das LLM: Zweck, Ablauf, wofür jeder Ein- und Ausgang da ist, wie die Eingänge zusammenhängen, fachliche Daten oder Ladesteuerung, Aufrufer. mAIgrate gibt die Verweise aus der Lineage vor und prüft danach mit Code, ob einer fehlt oder ein Name erfunden ist | 8 | erledigt (2026-12-20) |
| F23 | Beschreibungen speichern (`beschreibungen.json` bei den lokalen Regeln): Text, Prüfsumme von Code und Verweisen, Modell, Zeit, Stand (Entwurf, geprüft, veraltet). Ein neues Zip mit demselben Objekt findet die Beschreibung wieder | 8 | erledigt (2026-12-20) |
| F24 | Beschreibung anzeigen, erstellen und von Hand bearbeiten: in der Objektansicht der Lineage und auf der Objektseite eines Laufs. Das LLM arbeitet im Hintergrund, nur auf Klick, ein Objekt nach dem anderen | 8 | erledigt (2026-12-20) |
| F25 | Beschreibung mit KI prüfen, mit oder ohne Änderung am Code: «stimmt noch» oder Vorschlag mit Abweichungen, alt und neu nebeneinander, übernehmen oder verwerfen. Von Hand geänderter Text wird nie ohne Bestätigung ersetzt | 8 | erledigt (2026-12-20) |
| F26 | Beschreibungen für mehrere Objekte auf Kommando, z. B. alle Lader einer Datenbank. Immer mit Anzahl und Bestätigung | 8 | offen |
| F27 | Projekte: je Quelle eigene Läufe, Regeln, Merklisten, Nachlieferung und Beschreibungen; Auswahl in der Kopfzeile, Übersicht zum Verwalten; ein neues Zip bekommt von selbst ein Projekt | 8 | erledigt (2026-12-20) |
| F28 | Mehrere Zips je Projekt, zusammen gelesen. Offen: was gilt, wenn dasselbe Objekt in zwei Zips steht | 7 | offen |
| F29 | Datenbank-Verbindung (MS SQL) als Quelle eines Projekts. Offen: wie der Zugang abgelegt wird | 7 | offen |
| F30 | Git-Repository als Quelle eines Projekts. Offen: welcher Branch oder Stand gilt, wie der Zugang abgelegt wird | 7 | offen |
| F31 | Präfix der Ziel-Datenbanken je Projekt. Heute gilt eines für alle: Zwei Projekte mit gleichen Datenbanknamen schreiben beim Einspielen in dieselben Datenbanken | 8 | offen |
| F8 | Benutzerverwaltung: weitere Benutzer und Rollen (z. B. nur lesen), anlegen und löschen in der Oberfläche | 7 | offen |
| F2 | HTTP-Service (`maigrate serve`, Crate `maigrate-server`): Läufe als Aufträge in einer Warteschlange, Fortschritt, Ergebnisse über eine JSON-API; volle Läufe nur mit Bestätigung | 7 | erledigt (2026-12-17) |
| F4 | CLI mit `--server <url>` als zweitem Weg (Lauf am Dienst starten, Fortschritt in der Konsole) | 7 | offen |
| F3 | Browser-Oberfläche: erledigt (2026-12-17), Läufe starten, Fortschritt, Übersicht, Objekte mit Quelle und Ziel nebeneinander, Einspielen, Objekttest, Dateien. Desktop-App: offen | 7 | teilweise |

## Tests, Loads und Vergleich mit dem Altsystem

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| T1 | Objekttests nach dem Einspielen. Views: erledigt (2026-12-17), `maigrate test --sample n \| --alle` liest jede eingespielte View mit `SELECT TOP 1 *`; Stichprobe 30 von 434 ohne Fehler. Procedures: offen, Entscheid nötig, ob und wie sie aufgerufen werden (viele ändern Strukturen) | 9 | teilweise |
| T2 | Lesezugriff auf das MS-SQL-Altsystem über einen MS-SQL-MCP-Server (nur lesen; Grundlage für T3 und T4, siehe Q4). Executor für MS SQL analog zum Teradata-MCP | 9 | offen |
| T3 | Loads auf Teradata ausführen: Procedures und DML in der Reihenfolge der Ladekette, mit Testdaten aus dem Altsystem (setzt U3 voraus) | 9 | offen |
| T4 | Ergebnisse vergleichen Teradata gegen MS SQL: Anzahl Zeilen, Summen und Prüfsummen je Spalte, Abweichungen als Stichprobe; Bericht je Objekt | 9 | offen |
| T5 | Vergleichsregeln: Toleranzen für Zeitstempel, Rundung, Leerzeichen am Ende, Gross/Klein (`NOT CASESPECIFIC`) | 9 | offen |

## Interaktion

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| C1 | Chat während der Migrationsläufe: Fortschritt fragen, Rückfragen von mAIgrate beantworten (z. B. Aufruf weglassen oder nachliefern), Objekte gezielt neu übersetzen. Über den HTTP-Service (F2). Umgesetzt (2026-12-18): Tab «Chat» je Lauf mit Rückfragen von mAIgrate (vorläufig weggelassene Aufrufe, fehlende Procedures/Functions/Tabellen nach Wirkung, LLM-Befunde, Fehler) und freien Fragen (`status` direkt, sonst LLM mit Laufstand; Vorschläge als Knopf). «Neu übersetzen» startet einen gezielten Lauf nur für die gewählten Objekte, mit Hinweis fürs LLM und ohne Cache. Geprüft: Fragen am Testbestand, gezieltes Neu-Übersetzen einer eigenen Test-View auf Teradata | 10 | erledigt (2026-12-18) |
| C2 | Entscheide aus dem Chat in die lokalen Regeln übernehmen (z. B. `[procedure.calls]`), damit der nächste Lauf sie kennt. Umgesetzt (2026-12-18): `[procedure.calls.…]` und `[missing.…]` in `<rules dir>/rules.toml`, Kommentare bleiben, Kommentar mit Lauf/Datum/Benutzer, Prüfung vor dem Speichern, Neuladen ohne Neustart (nächster Lauf: 469 → 467 fehlende Objekte) | 10 | erledigt (2026-12-18) |
| C3 | Agent für den Chat: bei offenen Fragen schaut der Chat selbst nach, Schritt für Schritt: Lineage, Code, Bericht des Laufs, Beschreibungen (F22) und Teradata. Heute bekommt er nur den Code eines Objekts und den Stand des Laufs. **Entschieden (2026-12-20):** (1) Fragen: Herkunft und Logik, Auswirkung einer Änderung, Fehler und Lücken im Lauf, falsche Werte an den Daten (das Letzte setzt T2 und T3 voraus). (2) Teradata: auch Daten lesen, nur `SELECT`; erlaubte Datenbanken als feste Liste in der lokalen Konfiguration; höchstens 200 Zeilen und 120 Sekunden je Abfrage. Braucht `[llm] daten = true`. (3) Jeder Schritt erscheint als kurze Zeile, Knopf «Abbrechen», höchstens 10 Schritte, die Antwort nennt ihre Fundstellen. (4) Zuerst ein Test mit etwa zehn Fragen mit bekannter Antwort (WideWorldImporters): gebaut wird nur, wenn das lokale Modell zuverlässig nachschaut und richtig antwortet. Besteht es den Test, ist der Entscheid im Konzept «das LLM ruft keine Tools auf» für den Chat anzupassen. **Test (2026-12-20):** zehn Fragen zu WideWorldImporters, je vier Durchgänge mit dem lokalen LLM. Nachgeschaut hat es in allen 40 Fällen. Antworten: 33 richtig, 3 teilweise, 2 falsch, 2 leer. Stark bei Herkunft, Logik und Stand der Übersetzung. Schwach bei der Auswirkung einer Änderung (nennt zu viele Objekte) und nach dem zehnten Schritt (leere Antwort oder geraten). Vorschlag vor dem Bau: betroffene Objekte rechnet Rust aus, Leeren und Löschen gilt nicht als Lesen, nach dem letzten Schritt meldet der Agent offene Punkte statt zu raten; danach zweiter Test mit neuen Fragen. Gilt weiter: Änderungen nur als Vorschlag mit Knopf. Umsetzen erst auf Kommando und nach F22–F25 | 10 | offen |

## Übriges

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| U1 | Rust-Toolchain im Container | – | erledigt (2026-12-16) |
| U2 | Eigener Teradata-Benutzer `MAIGRATE_APP` statt `dbc`, über einen eigenen MCP-Container. Eigentümer von `MAIGRATE` (`GIVE`), sonst darf er `CREATE PROCEDURE` nicht vergeben. Vorlage `docs/benutzer.sql`; `check`, Views und Procedures als `MAIGRATE_APP` geprüft | 2 | erledigt (2026-12-17) |
| U3 | Datenmigration (Daten, nicht nur DDL) | 8 | offen |
| U4 | Prüfen, ob IDENTITY im Primary Index erlaubt ist: ja, auf echter Tabelle geprüft. In Volatile Tables verbietet Teradata IDENTITY ganz (Fehler 5784). | 2 | erledigt (2026-12-16) |
| U5 | Abweichung zwischen Datenbankname aus `USE` und Verzeichnisname: `USE` hat Vorrang, der Bericht warnt. | 2 | erledigt (2026-12-16) |
| U6 | DML-Statements einer Datenbank zuordnen: Datenbank und Name aus dem Ziel, sonst aus `USE`. Im Bestand haben alle 346 jetzt Datenbank und Name (vorher 2 ohne Datenbank; 14 zählen jetzt zur Datenbank ihres Ziels statt zu der aus `USE`) | 5 | erledigt (2026-12-17) |
| U7 | Prüfen und Einspielen über MCP (`check`, `deploy`), Abgleich mit dem Katalog | 2 | erledigt (2026-12-16) |
| U8 | Einspielen schneller: Bündeln geht nicht (ein DDL je Request). Tabellen, Indizes und Constraints gehen parallel über mehrere MCP-Verbindungen (`[mcp] parallel`, Standard 4); Foreign Keys, Views und Procedures nacheinander. `check` über 603 Tabellen: 363 s → 109 s | 2 | erledigt (2026-12-17) |
| U9 | Views auf fehlende Objekte: Functions und Tabellen, die im Export fehlen, nachliefern oder ersetzen. Werkzeug erledigt (2026-12-18): Liste `fehlende_objekte.md` nach Wirkung, Nachlieferung `--zusatz`/`[source] zusatz`, Ersatz `[missing.…] target`/`sql`. Seit 2026-12-18 auch Nachliefer-Liste in der Oberfläche (Einträge aus dem Chat mit «Nachliefern», ausführliche Beschreibung je Objekt, Reihenfolge = Priorität, Status, Notiz, Markdown zum Weitergeben), dazu der Code zu jeder Rückfrage: alt und neu nebeneinander, farbig, mit Vorschau je Antwort und Ansicht «alle Stellen». Im Bestand 469 fehlende Objekte (21 Functions, 6 Procedures, 442 Tabellen/Views; bei 177 fehlt die ganze Datenbank). Offen: Nachlieferung aus dem Altsystem bzw. Entscheid je Objekt (Sven) | 5 | in Arbeit (wartet auf Nachlieferung) |
| U10 | Text-Verkettung mit `+` auch ohne Literal daneben erkennen: Spaltentypen der Tabellen, Textspalten der Views aus der Select-Liste (wiederholt, bis stabil), Textfunktionen, `CAST`/`CONVERT` nach Text, `CASE`. Im Bestand keine weiteren Fälle; alle übrigen `+` sind Zahlen oder Datum | 4 | erledigt (2026-12-17) |
| U11 | Regelwerk in Dateien (`rules.toml`, Wortliste, Prompts), `rules export` | 4 | erledigt (2026-12-16) |
| U12 | `CONVERT`-Stile und `DATEADD` als Regeln: `DATEADD` für alle Teile ausser Millisekunden, `CONVERT` nach `DATE` und Text mit den Stilen 23, 102, 104, 112. Neu: Bedingung auf ein zweites Argument (`and`). Views mit LLM-Bedarf 18 → 13; vier davon eingespielt, drei laufen, die vierte scheitert an einer fehlenden vorgelagerten View | 4 | erledigt (2026-12-17) |
| U13 | Vergleiche `BINARY_CHECKSUM(a) <> BINARY_CHECKSUM(b)` (auch `=`) als Regel: NULL-sicher und CASESPECIFIC, für jeden Typ über `VARCHAR`. Views mit LLM-Bedarf 13 → 9; die 4 betroffenen Views laufen ein | 4 | erledigt (2026-12-17) |
| U14 | Fachliche Prüfung eingespielter LLM-Views und -Procedures (Teradata prüft nur Syntax): Vergleich mit der Regel-Fassung (Spalten, Objekte, Literale, Joins, Filter, UNION) und zweite Meinung des LLM (`[llm] review`, Standard an). Befunde im Bericht, Fortschritt und in der Oberfläche. Geprüft mit eigener Test-View: richtige Fassung ohne Befund, absichtlich falsche mit allen drei Fehlern erkannt. Vergleich der Daten mit dem Altsystem: T2–T4 | 4 | erledigt (2026-12-18) |
| U15 | `GRANT SELECT … WITH GRANT OPTION` zwischen mAIgrate-Datenbanken für Views | 4 | erledigt (2026-12-17) |
| U16 | Aufrufe von Procedures, die im Export fehlen (Protokoll, Index-Verwaltung): je Aufruf entscheiden, ob er wegfällt oder die Procedure nachgeliefert wird. Heute vorläufig `drop` in einem lokalen Regel-Ordner. Werkzeug wie U9 (Nachlieferung, Liste mit Wirkung). Offen: Entscheid Sven zu den Protokoll-Procedures (vorläufig `drop`) und zu den Constraint-Procedures (nur in einmaligen Update-Skripten) | 5 | in Arbeit (wartet auf Entscheid) |
| U17 | `IF`/`ELSE`/`WHILE`, `BEGIN … END`, `BREAK`/`CONTINUE` und `RETURN` mitten im Rumpf als Regel statt LLM; `@@ERROR` wird `SQLCODE`. Procedures über Regeln 124 → 133, LLM nötig 11 → 2 | 5 | erledigt (2026-12-17) |
| U18 | Unbenutzte Variablen und `IF … LEAVE` ohne Wirkung am Schluss entfernen (nach Regeln und nach jedem LLM), bis nichts mehr wegfällt. `DECLARE` im Bestand von 1021 auf 174 | 5 | erledigt (2026-12-17) |
| U19 | LLM-Modell: `keep_alive` hält es geladen (Standard `-1`) | – | erledigt (2026-12-17) |
| U20 | LLM mit API-Key (`[llm] api_key`, gesendet als `Authorization: Bearer`) für Endpunkte beim Kunden | – | erledigt (2026-12-17) |
| U21 | Stichprobe Procedures mit LLM (`--procs-sample 20`): 20 von 20 eingespielt (18 über Regeln, 2 über LLM). Dafür GRANTs für Procedures über Views, Foreign Keys als Regel (Soft-RI), weggelassene Aufrufe nach dem LLM entfernt | 5 | erledigt (2026-12-17) |
| U22 | Betriebsart `[llm] daten = true \| false` (Standard `false`): jeder LLM-Aufruf sagt, ob er Code oder Daten schickt; bei `false` sperrt mAIgrate Aufrufe mit Daten vor Cache und Netz. Übersetzen und Reparieren schicken nur Code | 9 | erledigt (2026-12-17) |
| U23 | Anbindung an externe LLM wie Claude: native Schnittstelle prüfen, Kontextgrösse, Kosten je Lauf messen | – | offen |
| U24 | `LEFT` und `RIGHT` als Regel (bleiben, gibt es in Teradata). Views mit LLM-Bedarf 9 → 7; die zwei frei gewordenen Views warten auf fehlende Objekte (U9) | 4 | erledigt (2026-12-17) |
| U25 | `CHARINDEX` mit zwei Argumenten als Regel (`POSITION(a IN b)`). Views mit LLM-Bedarf 7 → 6; die betroffene View läuft ein | 4 | erledigt (2026-12-17) |
| U26 | `STR(x)`, `ISNUMERIC` und `ISDATE` als Regel; Abweichungen zu MS SQL im Regelwerk und im Konzept. Views mit LLM-Bedarf 6 → 3; die frei gewordene View ohne fehlende Objekte läuft ein | 4 | erledigt (2026-12-17) |
| U27 | `DATEFROMPARTS` als Regel. Views mit LLM-Bedarf 3 → 2 (nur noch `+` bei Text); die frei gewordene View wartet auf fehlende Objekte (U9) | 4 | erledigt (2026-12-17) |
| U28 | `+` bei Text als Regel (`\|\|`), wenn beide Seiten sicher Text sind; `CHAR(n)` als `CHR` mit Umwandlung nach UNICODE. Views mit LLM-Bedarf 2 → 0 | 4 | erledigt (2026-12-17) |
| U29 | Dezimal-Division: Teradata behält bei `DECIMAL(5,2) / 100` nur die Nachkommastellen des Dividenden (0.077 wird 0.08), MS SQL mindestens 6. Beispiel `ROUND(10.77 / (1 + 7.7 / 100), 2)`: Teradata 9.97, MS SQL 10.00. Betrifft Views, Procedures, Functions. Regel: Dividend `* 1.000000`, wenn eine Seite DECIMAL ist (Literal mit Punkt, Spalte, Variable, Parameter, `CAST`); auf Teradata geprüft (10.00 wie MS SQL). Im Testbestand keine DECIMAL-Division (nur zwei mit `SMALLINT`, die bleiben) | 4 | erledigt (2026-12-18) |
| U30 | CTE-Namen (`WITH name AS (…)`) nicht als fehlende Objekte melden. Im Bestand 47 Views weniger mit «Objekt fehlt» (220 → 173) | 4 | erledigt (2026-12-17) |
| U31 | `UPDATE … FROM` als Regel (Teradata-Form `UPDATE a FROM t AS a, u AS b SET …`, INNER JOIN als Komma, Alias im SET weg). Procedures über Regeln 133 → 135, LLM nötig 2 → 0 | 5 | erledigt (2026-12-17) |
| U32 | `--replace`: Trigger in mAIgrate-Datenbanken vor dem Löschen der Tabellen entfernen (sonst Fehler 5428) | 2 | erledigt (2026-12-17) |
| U33 | Einspielen in der Reihenfolge der Datenbank-Lineage (wie im DWH, z. B. DWH01 → DWH11 → DWH12 → DWH51): Reihenfolge aus den Verweisen zwischen Datenbanken (Tabellen, Views, Procedures, Functions), bei Gleichstand nach Name; gilt in jedem Abschnitt (Tabellen, Functions, Views, Procedures). Reihenfolge im Fortschritt und in der Gesamtansicht | 7 | erledigt (2026-12-18) |
| U34 | Lücken aus einem zweiten, öffentlichen Testbestand (WideWorldImporters von Microsoft): Columnstore-Indizes lesen, `sp_addextendedproperty` mit dem Namen `Description`, Rechte und Logins nicht als Skript, `WITH EXECUTE AS OWNER` im Kopf, `EXEC @rc = name`. Nicht mehr als fehlend gemeldet: Cursor, temporäre Tabellen, Systemtabellen, Spalten als `schema.tabelle.spalte`, Methoden wie `.Lat`, Table-Functions mit Parametern. Fehlende Objekte dort 172 → 1, Procedures über Regeln 2 → 17 von 157 | 5 | erledigt (2026-12-20) |
