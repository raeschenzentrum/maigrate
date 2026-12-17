# maigrate – Todos

Stand: 2026-12-17. Hintergrund und Entscheide stehen in [`konzept.md`](konzept.md).

Status: `offen`, `in Arbeit`, `erledigt`. Stufe = Ausbaustufe im Konzept.

## Quellen

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| Q1 | Zip oder Verzeichnis mit exportierten Skripten lesen | 1 | erledigt (2026-12-16) |
| Q2 | Verzeichnis frei wählen | 6 | offen |
| Q3 | Direkt aus einem Git-Repository lesen (URL, Branch) | 6 | offen |
| Q4 | Direkt aus einer MS-SQL-Datenbank lesen (Metadaten aus `sys.*`) | 6 | offen |

## Objektarten

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| O1 | Datenbanken anlegen (`CREATE DATABASE`, Name aus `USE` mit Präfix) | 2 | erledigt (2026-12-16) |
| O2 | Tabellen | 1 | erledigt (2026-12-16) |
| O3 | Primary Key und Primary Index | 1 | erledigt (2026-12-16) |
| O4 | Indizes: USI; NUSI per Schalter `create_nusi`; Filtered Index weglassen | 3 | erledigt (2026-12-16) |
| O5 | Constraints aus `ALTER TABLE` (PK, Unique, FK als Soft-RI, CHECK, DEFAULT); CHECK mit Funktionen in Stufe 4 | 3 | erledigt (2026-12-16) |
| O6 | Views: Regeln, LLM, Reparaturschleife, `--views-only` | 4 | erledigt (2026-12-16) |
| O7 | Stored Procedures: Regeln, LLM, Reparatur mit Diagnose über `EXPLAIN`, `--procs-only`, `--procs-sample` | 5 | in Arbeit |
| O8 | Functions | 5 | offen |
| O9 | Trigger | 5 | offen |
| O10 | Synonyme und Sequences | 5 | offen |
| O11 | DML-Skripte (Updates, Ladeprozesse) | 5 | offen |
| O12 | Kommentare: `COMMENT ON` aus `MS_Description`. Kopfkommentar nicht genutzt, er enthält nur Standardtext | 3 | erledigt (2026-12-16) |

## Frontends

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| F1 | CLI mit Backend als Bibliothek (`maigrate-core`, `maigrate-cli`); Befehle `analyse`, `translate` | 1 | erledigt (2026-12-16) |
| F4 | Fortschritt: Ereignisse im Backend (`Progress`), Anzeige mit Restzeit in der CLI | 5 | erledigt (2026-12-17) |
| F2 | HTTP-Service (`maigrate-server`): `deploy` als Job mit Fortschritt, Jobs nacheinander; CLI mit `--server <url>` als zweitem Weg | 7 | offen |
| F3 | Mac-App über den HTTP-Service | 7 | offen |

## Übriges

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| U1 | Rust-Toolchain im Container | – | erledigt (2026-12-16) |
| U2 | Eigener Teradata-Benutzer für maigrate statt `dbc` | 2 | offen |
| U3 | Datenmigration (Daten, nicht nur DDL) | 8 | offen |
| U4 | Prüfen, ob IDENTITY im Primary Index erlaubt ist: ja, auf echter Tabelle geprüft. In Volatile Tables verbietet Teradata IDENTITY ganz (Fehler 5784). | 2 | erledigt (2026-12-16) |
| U5 | Abweichung zwischen Datenbankname aus `USE` und Verzeichnisname: `USE` hat Vorrang, der Bericht warnt. | 2 | erledigt (2026-12-16) |
| U6 | DML-Statements ohne `USE` einer Datenbank zuordnen (aus dem Zielnamen) | 5 | offen |
| U7 | Prüfen und Einspielen über MCP (`check`, `deploy`), Abgleich mit dem Katalog | 2 | erledigt (2026-12-16) |
| U8 | Einspielen schneller: Statements bündeln oder parallel senden (heute rund 0,4 s je Statement) | 2 | offen |
| U9 | Views auf fehlende Objekte: Functions und Tabellen, die im Export fehlen, nachliefern oder ersetzen | 5 | offen |
| U10 | Views, die über `+` Text verketten ohne Literal daneben, erkennt die Regel nicht. Teradata nimmt sie an und scheitert erst beim Lesen. Typen der Spalten auswerten | 4 | offen |
| U11 | Regelwerk in Dateien (`rules.toml`, Wortliste, Prompts), `rules export` | 4 | erledigt (2026-12-16) |
| U12 | `CONVERT`-Stile und `DATEADD` als Regeln aktivieren (Beispiele in `rules.toml` auskommentiert) | 4 | offen |
| U13 | Vergleiche `BINARY_CHECKSUM(a) <> BINARY_CHECKSUM(b)` als Regel: NULL-sicher und CASESPECIFIC (LLM übersetzt sie fachlich falsch) | 4 | offen |
| U14 | Fachliche Prüfung eingespielter LLM-Views (Teradata prüft nur Syntax) | 4 | offen |
| U15 | `GRANT SELECT … WITH GRANT OPTION` zwischen maigrate-Datenbanken für Views | 4 | erledigt (2026-12-17) |
| U16 | Aufrufe von Procedures, die im Export fehlen (Protokoll, Index-Verwaltung): je Aufruf entscheiden, ob er wegfällt oder die Procedure nachgeliefert wird. Heute vorläufig `drop` in einem lokalen Regel-Ordner | 5 | offen |
| U17 | `IF`/`ELSE`/`WHILE` und `RETURN` mitten im Rumpf als Regel statt LLM | 5 | offen |
| U18 | Unbenutzte Variablen entfernen, wenn ihre Aufrufe weggefallen sind | 5 | offen |
| U19 | LLM-Modell: `keep_alive` hält es geladen (Standard `-1`) | – | erledigt (2026-12-17) |
