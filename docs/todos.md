# maigrate – Todos

Stand: 2026-12-16. Hintergrund und Entscheide stehen in [`konzept.md`](konzept.md).

Status: `offen`, `in Arbeit`, `erledigt`. Stufe = Ausbaustufe im Konzept.

## Quellen

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| Q1 | Zip mit exportierten Skripten lesen (Testbestand) | 1 | offen |
| Q2 | Verzeichnis frei wählen | 6 | offen |
| Q3 | Direkt aus einem Git-Repository lesen (URL, Branch) | 6 | offen |
| Q4 | Direkt aus einer MS-SQL-Datenbank lesen (Metadaten aus `sys.*`) | 6 | offen |

## Objektarten

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| O1 | Datenbanken anlegen (`CREATE DATABASE`, Name aus Verzeichnis) | 2 | offen |
| O2 | Tabellen | 1 | offen |
| O3 | Primary Key und Primary Index | 1 | offen |
| O4 | Indizes (USI, NUSI; Filtered Index weglassen) | 3 | offen |
| O5 | Constraints aus `ALTER TABLE` (PK, FK als Soft-RI, CHECK, DEFAULT) | 3 | offen |
| O6 | Views | 4 | offen |
| O7 | Stored Procedures | 5 | offen |
| O8 | Functions | 5 | offen |
| O9 | Trigger | 5 | offen |
| O10 | Synonyme und Sequences | 5 | offen |
| O11 | DML-Skripte (Updates, Ladeprozesse) | 5 | offen |
| O12 | Kommentare (`COMMENT ON` aus Kopfkommentar und `MS_Description`) | 3 | offen |

## Frontends

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| F1 | CLI mit Backend als Bibliothek (`maigrate-core`, `maigrate-cli`) | 1 | offen |
| F2 | HTTP-Service (`maigrate-server`) | 7 | offen |
| F3 | Mac-App über den HTTP-Service | 7 | offen |

## Übriges

| Nr | Todo | Stufe | Status |
|---|---|---|---|
| U1 | Rust-Toolchain im Container | – | erledigt (2026-12-16) |
| U2 | Eigener Teradata-Benutzer für maigrate statt `dbc` | 2 | offen |
| U3 | Datenmigration (Daten, nicht nur DDL) | 8 | offen |
| U4 | Prüfen, ob IDENTITY im Primary Index erlaubt ist | 1 | offen |
