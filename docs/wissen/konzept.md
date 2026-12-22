# mAIgrate – Konzept

Der Name mAIgrate verbindet AI und Migration. Im Fliesstext heisst das Werkzeug mAIgrate. Befehle, Crates und Dateien bleiben klein geschrieben (`maigrate`, `maigrate-core`, `maigrate.toml`).

Stand: 2026-12-16 · freigegeben

## Ziel

mAIgrate migriert Datenbankobjekte von MS SQL Server nach Teradata. Der erste Schritt: SQL-Skripte, die aus Git-Repositorys exportiert wurden, nach Teradata übersetzen und dort einspielen.

mAIgrate ist in Rust geschrieben. Für den Zugriff auf Teradata nutzt es den bestehenden Teradata-MCP-Server. Für Übersetzungen, die Regeln nicht abdecken, nutzt es ein lokales LLM.

Die Entscheide stehen am Ende. Geplante Arbeiten stehen in [`docs/todos/`](../todos/README.md).

## Grundsatz: Regeln zuerst, LLM nur wo nötig

- **Regelbasiert** übersetzt mAIgrate alles, was sich eindeutig abbilden lässt: Tabellen, Spalten, Datentypen, Primary Key, Defaults, Constraints, Indizes. Das Ergebnis ist reproduzierbar und testbar.
- **Das LLM** übersetzt, was sich schlecht in Regeln fassen lässt: Views mit T-SQL-Funktionen, Stored Procedures, Functions, Trigger. Es bekommt dafür die Regeln und den Fehlerkatalog (Abschnitt «Teradata-Besonderheiten») im Prompt.
- **Rust steuert den Ablauf, nicht das LLM.** Das LLM bekommt Text und gibt Text zurück. Es ruft keine Tools auf. Grund: Lokale Modelle machen Tool-Calling unzuverlässig. In einem früheren Agenten-Versuch mit dem gleichen MCP-Server hat das Modell die Tool-Aufrufe nur beschrieben, statt sie auszuführen.
- Jedes Statement trägt seine Herkunft: `regel`, `llm` oder `manuell`. So sieht man im Bericht, was ein Mensch prüfen muss.

## Architektur

mAIgrate besteht aus einem Backend und mehreren Frontends. Die Frontends kommen nacheinander:

| Stufe | Frontend | Zugriff aufs Backend |
|---|---|---|
| 1 | CLI | direkt (Backend als Rust-Bibliothek) |
| 2 | HTTP-Service | HTTP-API über dem gleichen Backend |
| 3 | Browser und Desktop-App, gleichrangig | über den HTTP-Service |

Cargo-Workspace:

| Crate | Inhalt |
|---|---|
| `maigrate-core` | Backend: Einlesen, Parsen, Übersetzen, Prüfen, Einspielen, Bericht |
| `maigrate-cli` | Befehle `analyse`, `translate`, `check`, `deploy` |
| `maigrate-server` | später: HTTP-Service |

Die CLI ruft das Backend als Bibliothek direkt auf. HTTP kommt erst mit dem HTTP-Service.

### Fortschritt

Lange Läufe (Views und Procedures mit LLM) dauern Minuten bis Stunden. Das Backend meldet darum laufend Ereignisse über die Schnittstelle `Progress`:

| Ereignis | Inhalt |
|---|---|
| `phase` | neuer Abschnitt mit Anzahl Objekte, z. B. `Views: 30` |
| `working` | Arbeit an einem Objekt läuft, z. B. `LLM übersetzt` oder `Fehler 5526: Statements einzeln prüfen` |
| `done` | Objekt fertig: Nummer, Total, ok, nicht gesendet, Grund oder Fehler, Sekunden |

- Das Backend entscheidet nicht, was angezeigt wird. Das macht das Frontend.
- Die CLI zeigt Abschnitte bis 50 Objekte Zeile für Zeile. Grössere Abschnitte (z. B. 603 Tabellen) zeigt sie in Schritten von 10 %, Fehler immer. Dazu die geschätzte Restzeit.
- Die Ereignisse lassen sich als JSON ausgeben. Der HTTP-Service (Stufe 7) gibt sie als Strom an Browser und Desktop-App weiter.

## Ablauf

| Schritt | Was passiert | Ergebnis |
|---|---|---|
| 1. Einlesen | Quelle lesen (zuerst ein Zip oder Verzeichnis). Encoding je Datei erkennen. Skripte an `GO` in Batches trennen. | Liste von Batches mit Datei und Zeile |
| 2. Parsen | Batches in ein Objektmodell überführen: Datenbank, Tabelle, Spalte, Constraint, Index, View, Procedure. Steuerbefehle verwerfen. | Objektmodell mit Abhängigkeiten |
| 3. Übersetzen | Tabellen und Indizes über Regeln. Views und Procedures über das LLM. | Teradata-SQL je Objekt |
| 4. Prüfen | Statisch: reservierte Wörter, Namenslänge, kein `CHARACTER SET LATIN`, kein `:wort` in Strings. Dann auf Teradata: Objekt in einer Prüf-Datenbank anlegen. | Fehlerliste je Objekt |
| 5. Reparieren | Bei einem Teradata-Fehler gehen Statement und Fehlermeldung zurück ans LLM. Höchstens n Versuche, dann `manuell`. | korrigiertes Statement oder offener Punkt |
| 6. Einspielen | In Abhängigkeitsreihenfolge über den MCP-Server: zuerst Datenbanken, dann Tabellen, Indizes, Views, Procedures. | eingespielte Objekte |
| 7. Bericht | Je Objekt: Quelle, Ziel-SQL, Herkunft, Status, Fehler. Als Markdown und JSON. | Bericht im Ausgabeordner |

Die Schritte 1 bis 4 schreiben nur in die Prüf-Datenbank. So kann man zuerst nur übersetzen und das Ergebnis ansehen. Das Ziel-SQL wird zusätzlich als Dateien abgelegt. Diese Dateien lassen sich in Git versionieren und mit BTEQ auch ohne mAIgrate einspielen.

## Quellen

### Stufe 1: Zip oder Verzeichnis

Der erste Testbestand ist ein Zip mit exportierten Skripten. Er liegt nur lokal und kommt nie ins Repo. Was der Bestand zeigt und was mAIgrate darum können muss:

| Befund | Folge für mAIgrate |
|---|---|
| Unter `1-Einzelobjekte/` gibt es je MS-SQL-Datenbank ein Verzeichnis. Darunter folgen Fachbereich, Entität und Datenart. | Der Verzeichnisname wird der Name der Teradata-Datenbank. |
| Jedes Skript beginnt mit `USE [db]`. Das Schema ist immer `dbo`. | Die MS-SQL-Datenbank wird eine Teradata-Datenbank. `dbo` fällt weg. |
| Neben `1-Einzelobjekte/` gibt es `3-Ladeprozesse/` mit Update-Skripten (DML). | DML erst später, siehe Todos. mAIgrate zählt DML-Statements schon jetzt je Datenbank: Datenbank und Name kommen aus dem Ziel (`INSERT INTO db.dbo.t`, `UPDATE`, `DELETE`, `MERGE`, `TRUNCATE TABLE`), sonst aus `USE`. |
| Die meisten Dateien sind Latin-1/Windows-1252, einzelne UTF-8. Zeilenende CRLF. | Encoding je Datei erkennen, nicht global setzen. |
| Ein Generator hat die Skripte erstellt: Kopfkommentar, `SET`-Prolog, `IF EXISTS … DROP`, dann `CREATE`. | Prolog und `DROP` verwerfen. Den Kopfkommentar als Beschreibung verwenden (`COMMENT ON`). |
| Jede Text-Spalte trägt `COLLATE Latin1_General_CI_AS`. | Wird `NOT CASESPECIFIC` (siehe unten). |
| `ON [DATAFG]`, `ON [INDEXFG]` (Filegroups). | Verwerfen. |
| Der Primary Key steht oft nur im Kommentar. Viele Tabellen haben stattdessen einen `UNIQUE INDEX`. | Regel für den Primary Index angepasst (siehe unten). |
| Es gibt Filtered Indexes. | Teradata kennt sie nicht: weglassen, Warnung. |
| Sehr häufig `tinyint`, `datetime`, `bit`. | Typ-Mapping deckt sie ab. |
| Rund 300 Procedures. Sie leeren Tabellen, schalten Indizes aus und ein, rufen Admin-Procedures in einer anderen Datenbank auf und nutzen `sp_executesql`. | Procedures sind der grösste Brocken. Index-Schalten hat in Teradata keine Entsprechung. Dynamisches SQL ist schwer automatisch zu übersetzen. |

### Teil der Quelle wählen

Mit `--nur <muster>` und `--ohne <muster>` (mehrfach möglich, bei jedem Befehl) oder in der Konfiguration unter `[source] include` und `exclude` liest mAIgrate nur einen Teil der Quelle, aus Zip und Verzeichnis gleich. Ein Muster ohne `*` und `?` ist ein Ordner oder eine Datei samt allem darunter, z. B. `--nur 1-Einzelobjekte/DB1`. Mit `*` (ohne `/`), `**` (alles) und `?`; ein Muster passt auch auf einen Ordner darüber, z. B. `--ohne "**/3-Ladeprozesse"`. Gross/klein zählt nicht. `--ohne` gewinnt gegen `--nur`. Lässt der Filter nichts durch, bricht mAIgrate ab. Der Bericht nennt den Filter bei der Quelle.

### Später

- Direkt aus einem Git-Repository lesen (URL, Branch).
- Direkt aus einer MS-SQL-Datenbank lesen (Metadaten aus `sys.*`). Der Zugriff läuft wie bei Teradata über einen MCP-Server, hier einen MS-SQL-MCP-Server, nur lesend. Derselbe Zugang dient später dem Vergleich der Ergebnisse (Stufe 9).

Darum liest mAIgrate über eine Schnittstelle `Source`. Zip, Verzeichnis, Git und MS SQL sind je eine Umsetzung.

## Teradata-Besonderheiten

### Datenbanken

Teradata kennt keine Schemas innerhalb einer Datenbank. Ein MS-SQL-Objekt heisst `Datenbank.Schema.Objekt`, ein Teradata-Objekt nur `Datenbank.Objekt`.

Regel: Jede MS-SQL-Datenbank wird eine Teradata-Datenbank. Der Name kommt aus `USE` im Skript; er hat Vorrang vor dem Verzeichnisnamen. Weicht das Verzeichnis ab, warnt der Bericht. Davor steht ein Präfix aus der Konfiguration (`[target] database_prefix`, z. B. `MG_`). Grund: Datenbanknamen sind in Teradata systemweit eindeutig, und auf der Zielumgebung kann es gleichnamige Datenbanken schon geben. Das Schema `dbo` fällt weg. Gibt es weitere Schemas, wird der Name `{datenbank}_{schema}`. Verweise über Datenbanken hinweg (`[db].[dbo].[obj]`) werden zu `db.obj`.

mAIgrate legt die Datenbanken selbst an, alle unter einer eigenen Eltern-Datenbank `MAIGRATE`: `CREATE DATABASE name FROM MAIGRATE AS PERM = n`. Fehlt `MAIGRATE`, legt mAIgrate sie unter `[target] parent_from` an. Standard: `MAIGRATE` 2 GB, je Ziel-Datenbank 100 MB, Prüf-Datenbank `MAIGRATE_CHECK` 100 MB. Das reicht für DDL, nicht für Daten.

Datenbanken, die nicht unter `MAIGRATE` liegen, fasst mAIgrate nie an, auch nicht mit `--replace`.

### Tabellen

- **Immer `CHARACTER SET UNICODE`** auf jeder Text-Spalte, auch bei `CHAR` und `VARCHAR`. Nie `LATIN`. Ohne Angabe gilt oft `LATIN` als Default. Dann scheitern Umlaute mit Fehler 6706 («untranslatable character»).
- **Immer `MULTISET`.** Eine `SET`-Tabelle verwirft doppelte Zeilen ohne Fehlermeldung. MS SQL kennt das nicht.
- **Primary Index (PI).** Der PI bestimmt, wie Teradata die Zeilen auf die AMPs (Rechenknoten) verteilt. MS SQL hat nichts Vergleichbares. Regel in dieser Reihenfolge:
  1. Primary Key vorhanden → `UNIQUE PRIMARY INDEX` auf seinen Spalten.
  2. Sonst der erste `UNIQUE INDEX` → `UNIQUE PRIMARY INDEX`.
  3. Sonst `NO PRIMARY INDEX` und eine Warnung im Bericht.

  Je Tabelle lässt sich der PI in einer Override-Datei vorgeben. Schritt 2 kam nach dem Blick in den Testbestand dazu. Ohne ihn bekämen viele Tabellen `NO PRIMARY INDEX`.
- **Gross-/Kleinschreibung.** Die Quelle vergleicht Text ohne Unterschied von Gross und Klein (Collation `CI`). Damit Abfragen gleich funktionieren, bekommen Text-Spalten `NOT CASESPECIFIC`. Ausnahme: Die Quell-Collation ist `CS`.
- **IDENTITY** wird zu `GENERATED BY DEFAULT AS IDENTITY`. `BY DEFAULT`, damit bestehende IDs bei einer späteren Datenmigration erhalten bleiben. Teradata vergibt die Werte je AMP in Blöcken. Die Nummern sind darum nicht lückenlos und nicht in Einfüge-Reihenfolge. Code, der sich auf die Reihenfolge verlässt, muss man prüfen. IDENTITY als `UNIQUE PRIMARY INDEX` funktioniert (geprüft auf Teradata 20.00). In Volatile Tables und Global Temporary Tables verbietet Teradata IDENTITY ganz (Fehler 5784).
- **Foreign Keys** werden zu `REFERENCES WITH NO CHECK OPTION` (Soft-RI). Teradata prüft sie nicht, der Optimizer nutzt sie aber. Sie kommen nach allen Tabellen, auch über Datenbanken hinweg. Ohne Spaltenangabe gilt der Primary Key der Eltern-Tabelle. Fehlt die Eltern-Tabelle im Bestand, fällt der Foreign Key weg und steht im Bericht.
- **Defaults:** Literale bleiben. `GETDATE()`/`SYSDATETIME()` wird `CURRENT_TIMESTAMP(n)`. `NEWID()` gibt es nicht; der Default fällt weg, mit Warnung.
- **Berechnete Spalten** (`AS (…)`) gibt es in Teradata-Tabellen nicht. Vorschlag: Spalte weglassen und eine View mit der Formel anlegen.
- **Indizes:** Ein Unique Index, der nicht PI wird, wird `UNIQUE INDEX` (USI). Ein Nonclustered Index wird Secondary Index (NUSI), Syntax `CREATE INDEX name (spalten) ON tabelle`. Filtered Index und `INCLUDE`-Spalten gibt es nicht; Filtered Indexes fallen weg. NUSI lässt mAIgrate standardmässig weg, `[target] create_nusi = true` schaltet sie ein. Grund: Sie kosten bei Ladevorgängen viel und helfen in Teradata selten. Ein Index mit denselben Spalten wie der PI oder ein anderer Index fällt ebenfalls weg.
- **Kommentare:** `MS_Description` oder `Description` (aus `sp_addextendedproperty`) an Tabellen und Spalten wird `COMMENT ON TABLE` bzw. `COMMENT ON COLUMN`, gekürzt auf 255 Zeichen (sonst Fehler 5550). Den Kopfkommentar der Skripte nutzt mAIgrate nicht: Im Testbestand steht dort bei allen Tabellen nur der Standardtext des Generators.
- **Check Constraints** übersetzt mAIgrate regelbasiert, solange der Ausdruck nur Spalten, Literale und Vergleiche enthält. Mit Funktionen geht er in Stufe 4 ans LLM.
- Jedes Teil (Index, Constraint, Kommentar) ist ein eigenes Statement nach dem `CREATE TABLE`. So schlägt ein Teil einzeln fehl, ohne die Tabelle mitzunehmen.

**Beispiel:**

```sql
-- MS SQL
CREATE TABLE [dbo].[Kunde] (
    [KundeId]   INT IDENTITY(1,1) NOT NULL,
    [Name]      NVARCHAR(100) COLLATE Latin1_General_CI_AS NOT NULL,
    [Erfasst]   DATETIME2(7) NOT NULL DEFAULT SYSDATETIME(),
    [Aktiv]     BIT NOT NULL DEFAULT 1,
    [Date]      DATE NULL,
    CONSTRAINT [PK_Kunde] PRIMARY KEY CLUSTERED ([KundeId])
) ON [DATAFG];
```

```sql
-- Teradata (regelbasiert)
CREATE MULTISET TABLE Verkauf.Kunde (
    KundeId   INTEGER GENERATED BY DEFAULT AS IDENTITY
                (START WITH 1 INCREMENT BY 1 NO CYCLE) NOT NULL,
    Name      VARCHAR(100) CHARACTER SET UNICODE NOT CASESPECIFIC NOT NULL,
    Erfasst   TIMESTAMP(6) DEFAULT CURRENT_TIMESTAMP(6) NOT NULL,
    Aktiv     BYTEINT DEFAULT 1 NOT NULL CHECK (Aktiv IN (0, 1)),
    Date_     DATE,
    CONSTRAINT PK_Kunde PRIMARY KEY (KundeId)
)
UNIQUE PRIMARY INDEX (KundeId);
```

Der Bericht vermerkt hier: `DATETIME2(7)` auf 6 Nachkommastellen gekürzt, `Date` in `Date_` umbenannt, Filegroup verworfen. `Verkauf` steht für den Namen der Quell-Datenbank.

### Datentypen

| MS SQL | Teradata | Hinweis |
|---|---|---|
| `bit` | `BYTEINT` + `CHECK (x IN (0,1))` | |
| `tinyint` | `SMALLINT` | `BYTEINT` reicht nur bis 127 |
| `smallint`, `int`, `bigint` | `SMALLINT`, `INTEGER`, `BIGINT` | |
| `decimal(p,s)`, `numeric(p,s)` | `DECIMAL(p,s)` | p bis 38 |
| `money`, `smallmoney` | `DECIMAL(19,4)`, `DECIMAL(10,4)` | |
| `float`, `real` | `FLOAT` | Teradata hat nur 8-Byte-Float |
| `char(n)`, `nchar(n)` | `CHAR(n) CHARACTER SET UNICODE` | |
| `varchar(n)`, `nvarchar(n)` | `VARCHAR(n) CHARACTER SET UNICODE` | |
| `varchar(max)`, `nvarchar(max)`, `text`, `ntext` | `VARCHAR(32000) CHARACTER SET UNICODE` | `CLOB` nur per Override |
| `date` | `DATE` | |
| `time(n)` | `TIME(n)` | n höchstens 6 |
| `datetime` | `TIMESTAMP(3)` | |
| `datetime2(n)` | `TIMESTAMP(min(n,6))` | n = 7 verliert eine Stelle |
| `smalldatetime` | `TIMESTAMP(0)` | |
| `datetimeoffset(n)` | `TIMESTAMP(min(n,6)) WITH TIME ZONE` | |
| `uniqueidentifier` | `CHAR(36) CHARACTER SET UNICODE` | |
| `binary(n)`, `varbinary(n)` | `BYTE(n)`, `VARBYTE(n)` | |
| `varbinary(max)`, `image` | `BLOB` | |
| `xml` | `XML` oder `CLOB CHARACTER SET UNICODE` | |
| `rowversion`, `timestamp` | `BYTE(8)` | Funktion geht verloren, Warnung |
| `sql_variant`, `hierarchyid`, `geography`, `geometry` | – | `manuell`, Warnung |

Das Mapping steht in einer Konfigurationsdatei und lässt sich ohne Codeänderung anpassen.

### Views und SQL-Ausdrücke

Häufige T-SQL-Konstrukte und ihre Übersetzung. Ein Teil geht über Regeln, der Rest übers LLM.

| T-SQL | Teradata |
|---|---|
| `[Name]` | `Name` (Anführungszeichen nur, wo nötig) |
| `a + b` bei Text | `a \|\| b`, wenn beide Seiten sicher Text sind. Ist nur eine Seite Text, geht die View ans LLM: MS SQL wandelt Text je nach anderer Seite in eine Zahl um (`'5' + 3` = 8). Text erkennt mAIgrate an Literalen, an Spalten mit Text-Typ (Tabellen aus dem Bestand, Views aus ihrer Select-Liste, auch Views auf Views), an Textfunktionen (`LTRIM`, `LEFT`, `REPLACE` …), an `CAST`/`CONVERT` nach Text und an `CASE` mit Text. Spalten aus Objekten, die im Bestand fehlen, haben keinen bekannten Typ |
| `CHAR(n)` | `TRANSLATE(CHR(n) USING LATIN_TO_UNICODE)`. `CHAR(x)` heisst in Teradata Zeichenlänge. `CHR` liefert LATIN; gemischt mit UNICODE-Text scheitert das Lesen mit Fehler 5355, `CAST` nach UNICODE ebenso. Die Sperre gegen LATIN im Regelwerk lässt nur diese Umwandlung zu |
| `ISNULL(a,b)` | `COALESCE(a,b)` |
| `a / b` mit DECIMAL | `a * 1.000000 / b`. MS SQL rechnet bei einer Division mit DECIMAL mit mindestens 6 Nachkommastellen, Teradata nur mit denen der Operanden: `7.7 / 100` gibt in MS SQL 0.077000, in Teradata 0.1. Beispiel `ROUND(10.77 / (1 + 7.7 / 100), 2)`: MS SQL 10.00, Teradata ohne Regel 9.97. Der Faktor ändert den Wert nicht, nur die Nachkommastellen. DECIMAL erkennt mAIgrate an Literalen mit Punkt, an Spalten und Variablen mit Typ `DECIMAL`, `NUMERIC`, `MONEY` (auch `DECIMAL(p,0)`: `7 / 2` gibt in MS SQL 3.500000, in Teradata 4), an `CAST`/`CONVERT` nach DECIMAL und an `ROUND`, `ABS`, `SUM`, `ISNULL` usw. mit DECIMAL-Argument. Zwei Ganzzahlen bleiben: beide Systeme teilen ganzzahlig. Unbekannter Typ (Spalten fehlender Objekte, View-Spalten): keine Regel |
| `GETDATE()` | `CURRENT_TIMESTAMP` |
| `LEFT(x, n)`, `RIGHT(x, n)` | bleiben (gibt es in Teradata, gleiches Verhalten für Text). Bei Zahlen meldet Teradata Fehler 9881, MS SQL wandelt still um |
| `CHARINDEX(a, b)` | `POSITION(a IN b)`: 0, wenn nicht gefunden; Gross/klein nach Spaltenattribut. Abweichung: leerer Suchtext gibt 1 statt 0. Mit Startposition: LLM |
| `STR(x)` | `LPAD(TRIM(CAST(CAST(ROUND(x, 0) AS DECIMAL(38,0) FORMAT '-(37)9') AS VARCHAR(40))), 10)`: gerundet, rechtsbündig auf 10 Zeichen. `FORMAT` verhindert den Punkt am Ende (`202001.`). Abweichung: über 10 Stellen gibt MS SQL `**********`, Teradata schneidet ab. Mit Länge oder Dezimalen: LLM |
| `ISNUMERIC(x)` | `CASE WHEN TRIM(x) <> '' AND TRYCAST(x AS FLOAT) IS NOT NULL THEN 1 ELSE 0 END`. Leer gibt 0 wie in MS SQL (`TRYCAST('' AS FLOAT)` allein gäbe 0.0). Abweichung: Geldzeichen und Tausendertrenner (`$12`, `1,000`) zählen in MS SQL als Zahl, in Teradata nicht |
| `ISDATE(x)` | 1 für ein gültiges Datum als `YYYYMMDD` oder `YYYY-MM-DD` ab 1753 (Bereich von `DATETIME`). `TRYCAST` kennt kein `FORMAT`, darum baut die Regel `YYYYMMDD` zu `YYYY-MM-DD` um. Abweichung: andere Schreibweisen (`31.01.2019`, mit Uhrzeit) geben 0; in MS SQL hängt das von Sprache und `DATEFORMAT` ab |
| `DATEFROMPARTS(j, m, t)` | `CAST(((j) - 1900) * 10000 + (m) * 100 + (t) AS DATE)` (interne Darstellung von DATE in Teradata). Ungültiges Datum: Fehler 2665, wie in MS SQL ein Fehler |
| `LEN(x)` | `CHARACTER_LENGTH(TRIM(TRAILING FROM x))` (`LEN` ignoriert Leerzeichen am Ende) |
| `DATEADD(teil, n, d)` | Jahr, Quartal, Monat: `ADD_MONTHS(d, 12 * (n))` usw. Woche, Tag, Stunde, Minute, Sekunde: `(d + CAST(n AS INTERVAL DAY(4)))` usw. Geht für `DATE` und `TIMESTAMP`, höchstens 9999 Einheiten |
| `DATEDIFF(day, a, b)` | `(CAST(b AS DATE) - CAST(a AS DATE))`; andere Teile gehen ans LLM |
| `CONVERT(typ, x, stil)` | Typ und Stil müssen beide passen. Nach `DATE`: `CAST(x AS DATE FORMAT '…')`. Nach Text: `TO_CHAR(x, '…')`, die Länge aus dem Typ fällt weg. Stile 23, 102, 104, 112 (z. B. 104 → `'DD.MM.YYYY'`). Ohne Stil oder mit anderem Stil: LLM |
| `BINARY_CHECKSUM(a) <> BINARY_CHECKSUM(b)` | Vergleich der Werte statt Prüfsumme: `(CAST(a AS VARCHAR(32000) CASESPECIFIC) <> CAST(b AS …) OR (a IS NULL AND b IS NOT NULL) OR (a IS NOT NULL AND b IS NULL))`. Gross/klein zählt, NULL gegen Wert ist eine Änderung. Der Umweg über `VARCHAR` ist nötig, weil `CASESPECIFIC` in Teradata nur für Text geht (Fehler 3536). Leerzeichen am Ende zählen nicht. Mehrere Argumente: LLM |
| `TOP n` | `TOP n` (gibt es) |
| `ORDER BY` in der View | nicht erlaubt (Fehler 3706): weglassen |
| `SELECT 'x'` ohne `FROM` | in `UNION` nicht erlaubt (Fehler 3888) |
| `NULL` ohne Typ in `UNION` | `CAST(NULL AS typ)` (Fehler 3654) |

Views legt mAIgrate mit `REPLACE VIEW` an. So lässt sich ein Lauf wiederholen.

Weitere Regeln für Views:

| T-SQL | Teradata |
|---|---|
| `[alias] = ausdruck` in der Select-Liste | `ausdruck AS alias` |
| `WITH (NOLOCK)` und andere Tabellen-Hints | weglassen |
| `IIF(a, b, c)` | `CASE WHEN a THEN b ELSE c END` |
| `YEAR(x)`, `MONTH(x)`, `DAY(x)` | `EXTRACT(YEAR FROM x)` usw. |
| `DATEDIFF(day, a, b)` | `CAST(b AS DATE) - CAST(a AS DATE)` |
| `CAST(x AS typ)` | Typ über das Typ-Mapping, Text mit `CHARACTER SET UNICODE` |
| `SUBSTRING`, `REPLACE` | `SUBSTR`, `OREPLACE` |
| `TOP 100 PERCENT … ORDER BY` | beides weglassen |
| `[db].[dbo].[objekt]` | Ziel-Datenbank mit Präfix und Zielname |

### Ablauf für Views

1. Regeln anwenden. Bleiben Konstrukte ohne Regel übrig (z. B. `CONVERT` mit unbekanntem Stil, `+` bei Text, `TOP n`), markiert mAIgrate die View für das LLM und nennt den Grund.
2. Verweist die View auf ein Objekt, das im Bestand fehlt, wird sie nicht gesendet. Der Bericht nennt das Objekt.
3. mAIgrate sendet die Views in Abhängigkeitsreihenfolge: zuerst die Views, auf die andere verweisen.
4. Lehnt Teradata eine View ab, gehen Statement, Fehlermeldung und Quelle ans LLM (höchstens `max_repairs` Mal, Standard 2). Fehlt ein Objekt (Fehler 3802, 3807), repariert mAIgrate nicht.
5. Die eingespielte Fassung landet mit Herkunft (`regel` oder `llm`) und Anzahl Versuche in `sql/<db>/views/`.

`maigrate deploy --views-only` spielt nur die Views ein, wenn Datenbanken und Tabellen schon bestehen.

### Stored Procedures

Procedures laufen wie Views: zuerst Regeln, den Rest übersetzt das LLM. Hier ist das Risiko am grössten, und hier braucht es am meisten Nacharbeit.

**Regeln.** mAIgrate zerlegt den Rumpf in Statements. T-SQL braucht kein `;`, darum zählt auch ein Schlüsselwort wie `INSERT` oder `EXEC` als Beginn. Ausnahmen: `INSERT … SELECT`, `UPDATE … SET`, `UNION SELECT`, `WITH (TABLOCK)` gehören zum laufenden Statement. Die Regeln übersetzen:

- `DECLARE @x typ = wert` wird `DECLARE v_x typ;` am Anfang des Blocks und `SET v_x = wert;` an der alten Stelle.
- Parameter `@x` werden `IN p_x`, `OUTPUT`-Parameter `INOUT p_x`. Defaults entfallen, Teradata kennt keine. Der Bericht nennt sie.
- Variablen bekommen das Präfix `p_` bzw. `v_`. Grund: In einer Teradata-Procedure gewinnt bei gleichem Namen die Spalte vor der Variable. Beispiel: `[LADE_DT] = @LADE_DT` würde ohne Präfix die Spalte mit sich selbst füllen. `:x` ginge zwar auch, aber der MCP-Server liest `:x` als Bind-Parameter.
- `SET @x = …` und `SELECT @x = …` ohne `FROM` werden `SET`.
- `@@ROWCOUNT` wird `ACTIVITY_COUNT`. `OBJECT_NAME(@@PROCID)` wird der Name der Procedure als Text.
- `@@ERROR` wird `SQLCODE`. Ohne Handler bricht Teradata bei einem Fehler ohnehin ab, danach ist `SQLCODE` 0. Auf Teradata geprüft: `ACTIVITY_COUNT` bleibt nach `SET v = SQLCODE` erhalten. Das braucht es, weil T-SQL beide Werte in einem `SELECT @e = @@ERROR, @r = @@ROWCOUNT` liest.
- `IF … [ELSE IF …] [ELSE …]` wird `IF … THEN … ELSEIF … ELSE … END IF;`. `WHILE` wird `WHILE … DO … END WHILE;`, `BREAK` und `CONTINUE` werden `LEAVE` und `ITERATE` auf ein Label der Schleife. `BEGIN … END` als Block fällt weg, der Inhalt bleibt.
- `RETURN` mitten im Rumpf wird `LEAVE main;`, der Hauptblock bekommt das Label `main`. Ein Rückgabewert wie `RETURN(-1)` entfällt, Teradata-Procedures haben keinen. Der Bericht nennt ihn.
- Kann ein Teil eines `IF` oder `WHILE` nicht über Regeln laufen (z. B. dynamisches SQL), geht das ganze Konstrukt ans LLM.
- `TRUNCATE TABLE t` wird `DELETE FROM t ALL`.
- `INSERT`, `UPDATE`, `DELETE` laufen durch die Regeln der Views (Namen, Hints, Funktionen).
- `EXEC andere_procedure a, b` wird `CALL db.andere_procedure(a, b)`, wenn sie im Bestand ist.
- `RETURN` am Schluss, `SET NOCOUNT`, `PRINT` fallen weg.
- `ALTER TABLE t WITH NOCHECK ADD CONSTRAINT c FOREIGN KEY (a) REFERENCES p (b), …` wird je Constraint ein `ALTER TABLE t ADD CONSTRAINT c FOREIGN KEY (a) REFERENCES WITH NO CHECK OPTION p (b);`. Das ist Soft-RI wie bei den Foreign Keys der Tabellen. Grund: Ein hartes RI würde Teradata bei jedem Load prüfen. Das LLM hatte solche Foreign Keys hart übersetzt. `ON DELETE` und andere `ALTER TABLE` gehen weiter ans LLM.

Alles andere markiert mAIgrate als `-- TODO` und gibt die Procedure ans LLM: `UPDATE … FROM`, temporäre Tabellen, `TRY … CATCH`, dynamisches SQL, `ALTER TABLE` ausser Foreign Keys und Ergebnismengen.

**Aufrufe anderer Procedures.** Fehlt eine aufgerufene Procedure im Bestand, wird die Procedure nicht gesendet. Mit `[procedure.calls.<name>] action = "drop"` fällt ein Aufruf weg, mit Hinweis im Bericht. Beispiel: Index aus- und einschalten gibt es in Teradata nicht. Solche Regeln für einen bestimmten Bestand gehören in einen lokalen Regel-Ordner, nicht ins Repo. Das LLM sieht die Quelle und baut weggefallene Aufrufe sonst wieder ein. Darum stehen die Entscheide der Regeln im Prompt, und mAIgrate entfernt nach jeder LLM-Antwort alle `CALL` auf Procedures mit `action = "drop"`.

**Fehlende Objekte (U9, U16).** Fehlt ein Objekt im Export (Function, Tabelle, View, Procedure), bleiben alle Objekte liegen, die es brauchen, auch über andere Views. Jede Übersetzung schreibt darum `fehlende_objekte.md` und `.json`: je fehlendem Objekt die Art, ob seine Datenbank im Export ist, wie viele Objekte es direkt und gesamt braucht und wie viele frei würden, wenn nur dieses Objekt kommt. Die Liste ist nach dieser Wirkung geordnet. So sieht man, welche Nachlieferung am meisten bringt. Je Objekt gibt es drei Wege:

| Weg | Wie | Wann |
|---|---|---|
| Nachliefern | Skripte aus dem Altsystem exportieren und als Zusatz angeben: `--zusatz <zip-oder-ordner>` (mehrfach) oder `[source] zusatz = ["…"]`. Die Dateien kommen unter `zusatz/<name>/…` zur Quelle, `--nur`/`--ohne` gelten für sie nicht. mAIgrate übersetzt sie wie den Rest | Das Objekt gibt es im Altsystem, es fehlt nur im Export |
| Ersetzen | Lokale Regel `[missing."DB.dbo.NAME"]` (oder nur `"NAME"` für alle Datenbanken) mit `target = "DB.dbo.ANDERES"` für ein anderes Objekt aus dem Bestand oder, für eine Function, `sql = "Ausdruck"` statt des Aufrufs; Argumente als `{1}`, `{2}`, `note` für die Begründung | Es gibt einen Ersatz, oder die Function ist trivial (z. B. ein fester Default-Wert) |
| Weglassen | `[procedure.calls.NAME] action = "drop"` mit `note` (nur Aufrufe von Procedures) | Die Aufgabe entfällt in Teradata (z. B. Indizes schalten) |

Beispiel für einen Ersatz:

```toml
[missing."F_DEFAULT_CD"]
sql = "CAST(-1 AS SMALLINT)"
note = "liefert im Altsystem immer -1"
```

**Rückfragen und Nachliefer-Liste.** Die Rückfragen im Chat zu fehlenden oder vorläufig weggelassenen Procedures, Functions und Tabellen sind ausführlich: was das Objekt ist und in welcher Datenbank es lag, wo und wie oft es aufgerufen wird (Aufrufer mit Anzahl, aus `aufrufe.json` des Laufs), ein Aufruf im Wortlaut der Quelle mit Argumenten, was heute passiert und was jede Antwort bewirkt. «Erklären lassen» fragt das LLM nach dem vermuteten Zweck. Wer «Nachliefern» wählt, setzt das Objekt auf die Nachliefer-Liste (Menü «Nachlieferung»). Jeder Eintrag hat die ausführliche Beschreibung, einen Status (offen, angefragt, geliefert, verworfen) und eine Notiz. Die Reihenfolge ist die Priorität. Die Liste lässt sich als Markdown herunterladen und weitergeben. Sie liegt als `nachlieferung.json` bei den lokalen Regeln und gehört wie diese nicht ins Repo. Entscheide «wird nachgeliefert», die schon in den Regeln stehen, trägt mAIgrate beim Öffnen der Liste nach.

**Code zur Rückfrage.** Die Rückfragen stehen beim Objekt, das sie betreffen (Abschnitt «Ansicht je Lauf»). Auf der Objektseite steht der ganze Code: MS SQL (alt) links, Teradata (neu) rechts. Farben: rot = Fehler oder entfällt, grün = neu, gelb = betroffen und offen, grau = Umgebung. Jede Rückfrage mit Code hat eine Vorschau: «Heute», «Weglassen», «Nachliefern» (mit dem `CALL`, den mAIgrate dann schreibt), bei Functions und Tabellen «Ersetzen» mit dem Ausdruck aus dem Eingabefeld. «Gleiche Frage in n weiteren Objekten» zeigt die Liste dieser Objekte. Die MS-SQL-Stelle ist genau. Die Teradata-Stelle ist genau, wenn der Name dort noch steht. Fehlt er (weggelassener Aufruf), sucht mAIgrate die Zeile, die am besten zu den Anweisungen davor passt, und markiert die Stelle danach. Andere Aufrufe desselben Namens zählen dabei nicht, weil sie in Teradata auch fehlen. Das ist ungefähr. Aufruf-Rückfragen aus den Regeln erscheinen nur, wenn der Lauf solche Aufrufe enthält. Den Quelltext von Skripten liest mAIgrate aus der Quelle des Laufs.

Welchen Weg ein Objekt nimmt, entscheidet ein Mensch. Die Regeln dazu gehören in den lokalen Regel-Ordner, nicht ins Repo.

**Aufräumen.** Fallen Aufrufe weg, bleiben Reste stehen. Ein Beispiel: Das Fehlerprotokoll ist weggefallen. Übrig bleiben `IF v_ERROR_ID <> 0 THEN LEAVE main; ELSEIF v_ROW_ANZ = 0 THEN LEAVE main; END IF;` direkt vor `END main;` und vier Variablen, die nur noch gesetzt werden. mAIgrate räumt das fertige SQL nach den Regeln und nach jeder LLM-Antwort auf, bis nichts mehr wegfällt:

- Ein `IF`, dessen Zweige nur `LEAVE` auf den umgebenden Block machen, direkt vor dessen `END`, fällt weg. Es hat keine Wirkung.
- Eine Variable, die nur deklariert und mit `SET` gesetzt, aber nie gelesen wird, fällt samt ihren `SET` weg. Das betrifft nur `SET` als eigenes Statement. Wird sie anderswo gesetzt (Handler, `SELECT … INTO`, innerhalb von `IF`), bleibt sie.
- Mit `-- TODO` räumt mAIgrate erst nach dem LLM auf, weil das LLM die Variablen vielleicht noch braucht.
- Im Bestand sinkt die Zahl der `DECLARE` dadurch von 1021 auf 174.
- Ist danach kein `LEAVE main` mehr übrig, fallen das Label `main` und die Hinweise zu `RETURN` weg.

**LLM-Regeln** (im Prompt `prompts/proc_system.txt`):

- Temporäre Tabellen `#tmp` werden `VOLATILE TABLE … ON COMMIT PRESERVE ROWS`.
- `TRY … CATCH` wird `DECLARE EXIT HANDLER`.
- `sp_executesql` und `EXEC(@sql)` werden `CALL DBC.SysExecSQL`. Das Ergebnis prüft immer ein Mensch.

**Einspielen.**

- Eine Procedure geht als **ein** Request an Teradata, mit `END;` am Schluss.
- Der Benutzer, der einspielt, braucht `CREATE PROCEDURE` auf der Ziel-Datenbank. Der Ersteller einer Datenbank hat dieses Recht nicht automatisch. mAIgrate setzt vor den Procedures `GRANT CREATE PROCEDURE, DROP PROCEDURE, EXECUTE PROCEDURE ON <db> TO <benutzer>`.
- Liest eine Procedure aus einer anderen mAIgrate-Datenbank, direkt oder über Views, setzt mAIgrate vorher `GRANT SELECT … WITH GRANT OPTION` für die Datenbank der Procedure und für jede beteiligte View. Sonst kommt Fehler 5315. Views aus älteren Läufen haben das Recht nicht immer.
- Reihenfolge: aufgerufene Procedures zuerst.
- Teradata meldet über den Treiber bei einer fehlerhaften Procedure nur Fehler 5526, ohne die Meldungen des Compilers. Auch eine fehlende Tabelle oder Procedure ergibt nur 5526. mAIgrate prüft darum nach einem 5526 jedes `INSERT`, `UPDATE`, `DELETE`, `SELECT` einzeln mit `EXPLAIN`, Variablen als `CAST(NULL AS typ)`, und jedes `CALL` im Katalog. Der erste echte Fehler geht ans LLM.
- `maigrate deploy --procs-only` spielt nur Procedures ein. `--procs-sample n` nimmt eine Stichprobe, halb mit LLM-Bedarf, halb über Regeln, nur aus Procedures, deren Tabellen und Views schon bestehen.

**`UPDATE … FROM`** wird `UPDATE a FROM db.t AS a, db.u AS b SET spalte = … WHERE (…) AND (on-bedingung)`. Teradata erlaubt im FROM eines UPDATE keine JOINs (Fehler 3706): ein `INNER JOIN` wird ein Komma, seine `ON`-Bedingung kommt ins `WHERE`. Im `SET` fällt der Alias vor der Spalte weg (sonst 3810). Steht das Ziel ohne Alias im FROM, fällt es dort weg und bleibt als Name nach `UPDATE`; der Tabellenname als Alias geht nicht (3994). `LEFT`/`RIGHT`/`FULL JOIN`, `APPLY` und `UPDATE TOP` gehen ans LLM. Fachlicher Unterschied: trifft mehr als eine Quellzeile dieselbe Zielzeile, nimmt MS SQL still eine, Teradata bricht ab (7547); mAIgrate schreibt dazu einen Hinweis.

### Functions, Trigger, Synonyme, Sequences

Geprüft auf Teradata 20.00 mit eigenen Beispielen (Golden-Fall `objekte`); der Bestand enthält keine dieser Objekte.

| MS SQL | Teradata | Grund |
|---|---|---|
| Skalare Function mit `RETURN ausdruck` | `REPLACE FUNCTION db.f (p_x TYP) RETURNS TYP LANGUAGE SQL CONTAINS SQL [NOT] DETERMINISTIC SQL SECURITY DEFINER COLLATION INVOKER INLINE TYPE 1 RETURN ausdruck` | SQL-UDF. Der Ausdruck läuft über die View-Regeln. `NOT DETERMINISTIC`, wenn er `CURRENT_…` enthält. Default-Werte von Parametern fallen weg (Hinweis) |
| Skalare Function mit Variablen, mehreren Statements oder `SELECT` | manuell | Eine SQL-UDF gibt genau einen Ausdruck zurück und liest keine Tabellen |
| Table-Function ohne Parameter (`RETURNS TABLE AS RETURN (SELECT …)`) | View gleichen Namens; `FROM dbo.f()` wird `FROM db.f` | Läuft dann wie jede View (Reihenfolge, GRANTs, LLM, Objekttest) |
| Table-Function mit Parametern, `RETURNS @t TABLE` | manuell | Teradata kennt keine Table-Functions in SQL |
| Trigger `AFTER`/`FOR` | je Ereignis ein Trigger `REPLACE TRIGGER db.t[_I/_U/_D] AFTER … ON db.tab REFERENCING NEW TABLE AS inserted OLD TABLE AS deleted FOR EACH STATEMENT (…;)` | Teradata kennt ein Ereignis je Trigger. `inserted`/`deleted` bleiben als Namen. Im Rumpf nur `INSERT`, `UPDATE`, `DELETE` |
| `INSTEAD OF`, DDL-Trigger, `UPDATE()`, Variablen im Rumpf, `deleted` bei INSERT | manuell | gibt es in Teradata nicht |
| Synonym auf Tabelle oder View | View `SELECT * FROM ziel` | Teradata kennt keine Synonyme |
| Synonym auf Procedure oder Function | kein Objekt; Aufrufe gehen direkt aufs Ziel | |
| Synonym auf anderen Server | manuell | |
| Sequence | manuell, mit Vorschlag (IDENTITY-Spalte oder Zähltabelle); `NEXT VALUE FOR` ist ein offener Punkt | Teradata kennt keine Sequences |

Einspielen: Functions nach den Tabellen und vor den Views, aufgerufene zuerst. Vorher `GRANT CREATE FUNCTION, DROP FUNCTION, EXECUTE FUNCTION ON <db> TO <benutzer> WITH GRANT OPTION`. Wer eine Function aufruft, bekommt `GRANT EXECUTE FUNCTION ON <function-db> TO <aufrufer-db> WITH GRANT OPTION`, auch in derselben Datenbank: eine Procedure scheitert sonst beim Aufruf mit Fehler 3523 (eine View nicht). Trigger kommen zuletzt; sie brauchen kein eigenes Recht. Die Dateien liegen unter `sql/<db>/functions`, `triggers`, `synonyms`, `sequences`; ohne SQL steht dort die Quelle als Kommentar mit dem Grund.

**CTEs:** Namen aus `WITH name AS (…)` sind keine Objekte im Bestand. mAIgrate meldete sie früher als fehlend; im Bestand galten dadurch 47 Views fälschlich als «Objekt fehlt».

### Skripte (Updates, Ladeprozesse)

Eine Datei mit Anweisungen statt Objekten (DML, `EXEC`) ist ein Skript. mAIgrate übersetzt es Batch für Batch nach `sql/<db>/skripte/<datei>.sql`, führt es aber nicht aus; das gehört zu den Loads (T3). Batches, die zu einer Tabelle gehören (`ALTER TABLE`, Index auf eine Tabelle des Bestands, Beschreibungen), und SET-Optionen bleiben draussen.

| MS SQL | Teradata |
|---|---|
| Batch ohne Variablen und Ablaufsteuerung | einzelne Statements; Prüf-`SELECT` über die View-Regeln, alles andere über die Regeln der Procedures |
| Batch mit Variablen, `IF`, `WHILE` | temporäre Procedure: `REPLACE PROCEDURE db.MG_SKRIPT_<datei>_<n> () …; CALL …; DROP PROCEDURE …;` (Teradata kennt Variablen nur in Procedures) |
| `SELECT … INTO neue_tabelle` | `CREATE MULTISET TABLE … AS (SELECT …) WITH DATA NO PRIMARY INDEX`; die neue Tabelle kennt mAIgrate vorab, damit folgende Statements sie finden |
| `IF EXISTS … DROP TABLE x` vor `SELECT … INTO` | `DROP TABLE x;` (Fehler 3807 beim ersten Lauf ist erwartet). Bei Objekt-Dateien fällt der Prolog weiter weg |
| `CREATE UNIQUE NONCLUSTERED INDEX n ON t (a ASC) ON [fg]` | `CREATE UNIQUE INDEX n (a) ON t;`; gefilterte Indizes und `INCLUDE` bleiben offen |
| `SELECT @a = COUNT(*), @b = MAX(x) FROM …` | `SELECT COUNT(*), MAX(x) INTO v_a, v_b FROM …;`, nur bei Aggregaten ohne `GROUP BY` (genau eine Zeile; bei mehreren Zeilen nimmt MS SQL still die letzte, Teradata bricht ab) |
| `UPDATE … FROM … LEFT JOIN x … WHERE x.c IS NOT NULL` | wie `INNER JOIN` (die Bedingung verwirft die Zeilen ohne Partner ohnehin); nur ohne `OR` im `WHERE` |

Geprüft mit dem Golden-Fall `skripte`: das erzeugte Skript läuft auf Teradata durch und liefert dasselbe Ergebnis wie die Vorlage.

### Namen

- Teradata erlaubt Namen bis 128 Zeichen.
- Reservierte Wörter (z. B. `DATE`, `TITLE`, `YEAR`) prüft mAIgrate statisch. Treffer bekommen `_` am Ende: `Date` wird `Date_`. Die Liste stammt aus der Teradata selbst (`SYSLIB.SQLRestrictedWords`, Kategorien R und F, Version 20.00).
- Jede Umbenennung steht im Bericht und in der Mapping-Datei. Views und Procedures, die das Objekt nutzen, werden angepasst.

## Anbindung Teradata-MCP-Server

Der bestehende Server ist der Open-Source-Server `Teradata/teradata-mcp-server` (Version 0.1.7). Er läuft als Container im Homelab, Transport Streamable HTTP. Dahinter steht eine Teradata 20.00. Endpunkt und Zugang stehen in der lokalen Konfiguration, nicht im Repo.

- **SQL ausführen:** Ein Tool mit dem Namen «Schreiben» gibt es nicht. Das Tool `base_readQuery` gibt das SQL aber ungeprüft an die Datenbank weiter. DDL läuft damit. mAIgrate spricht den Server mit einem eigenen kleinen Client an (`initialize`, `tools/call`, Antworten als JSON oder Server-Sent Events). Ein Statement braucht rund 0,2 Sekunden, ein `CREATE TABLE` samt Teradata-Arbeit etwas mehr.
- **Parallel senden:** Bündeln geht nicht, weil Teradata in einem Request nur ein DDL-Statement erlaubt. mAIgrate öffnet darum mehrere Verbindungen zum MCP-Server (`[mcp] parallel`, Standard 4) und sendet Tabellen (`DROP`, `CREATE`) sowie Indizes und Constraints ohne Foreign Keys gleichzeitig, je Tabelle ein Auftrag. Foreign Keys gehen nacheinander, weil sie Kind- und Eltern-Tabelle sperren. Views und Procedures gehen nacheinander, weil sie voneinander abhängen und das LLM einbeziehen. Der Bericht behält die Reihenfolge der Tabellen. Messung mit `maigrate check` über 603 Tabellen (685 Statements): 363 s mit einer Verbindung, 109 s mit vier; beide Berichte gleich.
- **Bind-Parameter:** Der Server nutzt SQLAlchemy. SQLAlchemy liest `:wort` im SQL als Bind-Parameter, auch innerhalb von String-Literalen. In Procedures und Kommentaren kann das stören. mAIgrate prüft das vor dem Senden.
- **Sessions:** Der Server hält die Datenbank-Verbindung selbst. Volatile Tables und Session-Einstellungen gelten darum nur, solange der Server dieselbe Session nutzt. mAIgrate verlässt sich nicht darauf.
- **Lesen:** `base_tableDDL`, `base_columnDescription`, `base_tableList` dienen nach dem Einspielen zum Abgleich: Stimmt die angelegte Tabelle mit dem Ziel-SQL überein?
- **Aufrufe ohne LLM:** mAIgrate ruft die MCP-Tools direkt auf. Das LLM sieht den MCP-Server nicht.
- **Rechte:** mAIgrate arbeitet mit einem eigenen Benutzer `MAIGRATE_APP`, nicht mit `dbc`. Der Benutzer meldet sich über einen eigenen MCP-Container an; den Server für andere Werkzeuge fasst mAIgrate nicht an. Vorlage zum Anlegen: `docs/benutzer.sql`. Kern: `MAIGRATE_APP` ist Eigentümer von `MAIGRATE` (`GIVE`) und hat `ALL … WITH GRANT OPTION` darauf. Eigentümer muss er sein, weil `CREATE PROCEDURE` auf einer neuen Datenbank nur ein Eigentümer vergeben darf, nicht ihr Ersteller (Fehler 3524). Den Katalog (`DBC.*V`) liest jeder Benutzer.

### Befehle

| Befehl | Wirkung |
|---|---|
| `maigrate check <quelle> --out <ordner>` | Legt alle Tabellen samt Indizes, Constraints, Kommentaren und Foreign Keys in `MAIGRATE_CHECK` an und leert die Datenbank danach wieder. Ergebnis in `pruefung.md`. |
| `maigrate deploy <quelle> --out <ordner> [--dry-run] [--replace]` | Legt Ziel-Datenbanken und Tabellen an, dann Indizes, Constraints und Kommentare, zuletzt Foreign Keys. Gleicht danach die Spalten mit `DBC.ColumnsV` ab. Ergebnis in `einspielen.md`. |

Vor dem Senden prüft mAIgrate jedes Statement statisch (`LATIN`, `:wort`) und entfernt Kommentare. Bestehende Datenbanken unter `MAIGRATE` führen zum Abbruch, bevor etwas geändert wird. Mit `--replace` entfernt mAIgrate zuerst die Foreign Keys und die Trigger in diesen Datenbanken (eine Tabelle mit Trigger lässt sich nicht löschen, Fehler 5428), löscht dann die Tabellen und legt sie neu an. Verweist ein Foreign Key aus einer fremden Datenbank auf eine mAIgrate-Datenbank, bricht mAIgrate ab. Tabellen mit Status `manuell` werden nie gesendet.

## Anbindung lokales LLM

Ollama im Homelab, Modell `qwen4:35b-a3b-q8_0`. Grundlage ist ein Vergleich mit `qwen4:35b-a3b` (Q4_K_M) und `qwen3.5:122b` an einer Stichprobe von Views: q8_0 hatte am meisten Erfolge beim ersten Versuch und braucht weniger Reparaturen. mAIgrate kann zwei Schnittstellen: die native Ollama-API (`/api/chat`) und die OpenAI-kompatible (`/v1/chat/completions`, z. B. für vLLM). Standard ist die native Ollama-API. Grund: Nur dort lässt sich die Kontextgrösse setzen (`num_ctx`, Standard 32 768 Tokens). Über die OpenAI-kompatible Schnittstelle kürzt Ollama lange Prompts ohne Meldung, und die grösste View im Testbestand hat über 100 KB. Den Denkmodus des Modells schaltet mAIgrate aus (`think = false`), das ist schneller. Das Modell bleibt nach dem Aufruf geladen (`keep_alive = "-1"`), sonst entlädt Ollama es nach 5 Minuten und der nächste Aufruf wartet aufs Laden. Endpunkt und Modell stehen in der lokalen Konfiguration (`[llm]`).

Die Kopfleiste zeigt den Speicher des Modells. Ollama meldet auf GPUs mit gemeinsamem Speicher (z. B. AMD Strix Halo) viel zu wenig: 2 GB statt rund 41 GB auf der GPU. Den echten Wert liest der kleine Dienst `deploy/gpu_speicher.py` auf dem LLM-Server aus `/sys/class/drm` (Port 11435). mAIgrate fragt ihn ab, wenn `[llm] gpu_url` gesetzt ist. Ohne den Dienst zeigt die Kopfleiste nur die Grösse des Modells und ob es geladen ist.

Tabelleninhalte sieht das LLM nur mit `[llm] daten = true`. Standard ist `false`. Jeder Aufruf sagt, was er schickt: Code (Quell-SQL, Ziel-SQL, Fehlermeldungen, Objektnamen) oder Daten (Zeilen, Werte, Stichproben). Bei `false` lehnt mAIgrate jeden Aufruf mit Daten ab, bevor Cache oder Netz zum Zug kommen. Übersetzen und Reparieren schicken nur Code. Daten kämen erst mit Tests und Vergleich (T3, T4) oder dem Chat (C1).

Fachliche Prüfung der LLM-Fassungen (U14). Teradata prüft beim Anlegen nur Syntax und Namen. Ob das LLM die Logik behalten hat, sieht Teradata nicht. Darum prüft mAIgrate jede eingespielte View und Procedure aus dem LLM zweimal, nur mit Code:

| Prüfung | Was | Grenzen |
|---|---|---|
| Vergleich mit der Regel-Fassung | Spalten der View (Namen, Reihenfolge), verwendete Objekte, Text-Literale und Zahlen, Bausteine (Joins je Art, `WHERE`, `GROUP BY`, `HAVING`, `UNION` gegen `UNION ALL`, `EXCEPT`, `DISTINCT`, `EXISTS`). Zahlen in `CONVERT`, `DATEADD`, `DATEDIFF` usw. zählen nicht, das LLM muss sie umschreiben | Findet weggelassene oder geänderte Teile, nicht falsch umgeschriebene Ausdrücke |
| Zweite Meinung des LLM | Quelle und Teradata-Fassung, Frage: gleiches Ergebnis? Antwort `GLEICH` oder je Abweichung eine Zeile | Kann sich irren; mit `[llm] review = false` abschaltbar. Ein Aufruf mehr je LLM-Objekt |

Ein Befund heisst «von Hand prüfen», nicht «falsch». Das Objekt bleibt eingespielt. Befunde stehen im Bericht (`einspielen.md`), im Fortschritt und in der Oberfläche (Spalte «LLM: fachlich prüfen», Detail mit Liste). Beispiel: Eine LLM-Fassung mit `INNER JOIN` statt `LEFT JOIN` und ohne den Filter `Kunde <> 'Test'` meldet der Vergleich mit «Baustein LEFT JOIN fehlt» und «Literal 'Test' fehlt»; das LLM nennt dazu die falsche Monatsrechnung. Den Vergleich der Ergebnisse mit dem Altsystem bringen erst T2 bis T4.

Test am 2026-12-16 mit einer kurzen T-SQL-Abfrage: Antwort nach rund 5 Sekunden. `ISNULL`, `+` und `GETDATE()` waren richtig übersetzt. Das Format für `CONVERT(…, 104)` war falsch (`'RRRR.MM.DD'` statt `'DD.MM.YYYY'`). Das zeigt: Was sich als Regel fassen lässt, gehört in die Regeln. Und jedes LLM-Ergebnis muss durch die Prüfung auf Teradata.

Prompt-Aufbau je Objekt:

1. Rolle und Aufgabe («übersetze T-SQL nach Teradata SQL, gib nur SQL zurück»)
2. Die Regeln dieses Dokuments als kurze Liste (UNICODE, MULTISET, Funktions-Mapping, Fehlerkatalog)
3. Bereits übersetzte Tabellen, die das Objekt nutzt (Name und Spalten)
4. Das Quell-SQL
5. Bei Reparatur: das vorherige Ergebnis und die Teradata-Fehlermeldung

`temperature` auf 0, damit gleiche Eingaben gleiche Ergebnisse liefern. Antworten werden zwischengespeichert (`target/llm-cache`). Ein zweiter Lauf fragt das LLM nur für geänderte Objekte.

Vor dem Senden prüft mAIgrate die LLM-Ausgabe: Sie muss mit `REPLACE VIEW <db>.<name>` beginnen, mit genau dem Zielnamen. Eine falsche Antwort zählt als Fehlversuch und geht mit dieser Meldung zurück ans LLM.

### Zwei Betriebsarten: mit oder ohne Daten

Welche Inhalte ans LLM gehen dürfen, hängt davon ab, wo das LLM läuft. mAIgrate kennt darum zwei Betriebsarten:

| | **Lokales LLM** (im Netz des Kunden) | **Externes LLM** (z. B. Claude über API) |
|---|---|---|
| Übersetzung von Views und Procedures | SQL-Code, Namen, Fehlermeldungen | SQL-Code, Namen, Fehlermeldungen |
| Tests mit Daten, Loads | LLM sieht Testdaten und Ergebnisse | ohne LLM; mAIgrate rechnet selbst |
| Ergebnisvergleich | LLM sieht abweichende Zeilen und hilft bei der Ursache | mAIgrate vergleicht Kennzahlen; abweichende Zeilen nur im lokalen Bericht |
| Chat | mit Daten (Abfrageergebnisse, Stichproben) | nur Status, Objektnamen, SQL-Code, Fehlermeldungen |

- Heute, bis Stufe 5, schickt mAIgrate in beiden Betriebsarten keine Tabelleninhalte. Literale im SQL-Code (z. B. `WHERE status = 'offen'`) gehen aber mit.
- Die Betriebsart steht in der Konfiguration (`[llm] daten = true | false`, Standard `false`). Bei `false` sperrt mAIgrate jeden Aufruf, der Daten mitschicken würde. Geplant ab Stufe 9 (Todo U22).
- Für jede Betriebsart gibt es eine eigene Beschreibung für die IT des Kunden.

## Regelwerk

Die Übersetzungsregeln stehen in Dateien, nicht im Code. So lassen sie sich ändern, ohne mAIgrate neu zu bauen. Im Code bleibt nur der Ablauf.

| Datei | Inhalt |
|---|---|
| `rules.toml` | Typ-Mapping, Defaults von Spalten, Collation-Regel, Reihenfolge der PI-Regel, Namensregel (Anhang `_`, Länge), Tabellen-Hints und Funktionen der Views, Präfixe und Aufrufregeln der Procedures |
| `reserved_words.txt` | reservierte Wörter, ein Wort pro Zeile |
| `prompts/system.txt`, `prompts/view_translate.txt`, `prompts/view_repair.txt` | Prompts fürs LLM für Views, Platzhalter `{{source_sql}}`, `{{rule_sql}}`, `{{reasons}}`, `{{context}}`, `{{error}}`, `{{failed_sql}}` |
| `prompts/beschreibung_system.txt`, `prompts/beschreibung_erstellen.txt`, `prompts/beschreibung_pruefen.txt` | Beschreibung je Objekt: Rolle, schreiben, prüfen |
| `prompts/proc_system.txt`, `prompts/proc_translate.txt`, `prompts/proc_repair.txt` | dasselbe für Procedures |

- mAIgrate liest die Dateien beim Start aus dem Regel-Ordner (Standard `./rules`, einstellbar mit `[rules] dir` in `maigrate.toml`). Die Konsole zeigt, welche Dateien gelten.
- Die eingebaute Fassung ist Rückfall. `rules.toml` überlagert sie Schlüssel für Schlüssel, Listen ganz. Die Textdateien ersetzen die eingebaute Fassung ganz.
- `maigrate rules export --dir rules` schreibt die eingebaute Fassung heraus, als Ausgangspunkt für eigene Regeln.
- Fest im Code: Text-Typen bekommen immer `CHARACTER SET UNICODE`. Steht `LATIN` oder `CHARACTER SET` in `rules.toml`, bricht mAIgrate beim Start ab.
- Keine Skriptsprache, keine Plugins. Funktionsregeln kennen vier Formen: `rename`, `template` mit `{1}`, `{2}` …, `cases` (je nach Wert eines Arguments) und `llm`.

Ausschnitt:

```toml
[types.varchar]
sql = "VARCHAR({1})"
defaults = [1]
text = true                      # → CHARACTER SET UNICODE, [NOT] CASESPECIFIC
max = { sql = "VARCHAR(32000)", note = "{dt} → VARCHAR(32000); längere Werte gehen nicht" }

[primary_index]
order = ["primary_key", "unique_constraint", "unique_index"]

[view.functions.IIF]
template = "CASE WHEN {1} THEN {2} ELSE {3} END"
args = 3

[view.functions.CONVERT]
cases = [
  # Typ (Argument 1) und Stil (Argument 3) müssen beide passen
  { arg = 1, values = ["varchar", "char"], and = [{ arg = 3, values = ["104"] }], template = "TO_CHAR({2}, 'DD.MM.YYYY')" },
]

[procedure]
param_prefix = "p_"
var_prefix = "v_"

[procedure.calls.SP_INDEX_SCHALTEN]
action = "drop"
note = "Indizes aus- und einschalten gibt es in Teradata nicht"
```

## Web-Oberfläche (Stufe 7)

`maigrate serve` startet den HTTP-Service mit Oberfläche im Browser, Standard `http://127.0.0.1:9030/` (`[server] bind`, `port`, `jobs_dir`). Standard ist nur lokal, weil die Oberfläche Kunden-SQL zeigt. Für den Zugriff vom Mac im lokalen Netz `[server] bind = "0.0.0.0"` in `maigrate.local.toml` setzen.

**Betrieb als Container:** `deploy/dienst.sh` baut das Release-Binary und das Image `maigrate-laufzeit` (nur Debian slim, `deploy/Dockerfile`) und startet den Container `maigrate` mit `restart=unless-stopped` und Netzwerk `host`: er erreicht den MCP-Server wie die CLI und hört auf `[server] port`. Das Binary steckt nicht im Image; das Repo-Verzeichnis ist unter demselben Pfad eingebunden (Konfiguration, Regeln, Läufe, `target/release/maigrate`), die Ordner aus `[server] quellen_ordner` nur lesend. Update: `deploy/dienst.sh` erneut ausführen. Weiter: `deploy/dienst.sh log`, `deploy/dienst.sh stop`.

**Anmeldung:** mit Benutzer und Passwort. `maigrate passwort admin` legt den Benutzer an und gibt ein zufälliges Passwort einmal aus; ändern in der Oberfläche unter «Einstellungen». Die Benutzer stehen in `<jobs_dir>/benutzer.json` (nur für den Besitzer lesbar), das Passwort nur als Argon2-Hash. Nach der Anmeldung (`POST /api/login`) gilt eine Sitzung 12 Stunden; sie lebt im Speicher, nach einem Neustart meldet man sich neu an. Ein falsches Passwort kostet 0,8 Sekunden. Nach einem Passwortwechsel enden die anderen Sitzungen. Vorerst gibt es nur die Rolle `admin`; eine Benutzerverwaltung folgt. Für Skripte gibt es weiter `[server] token` (`Authorization: Bearer <token>`). Ohne Benutzer und ohne Token ist die API offen; hört der Dienst dann im Netz, warnt er beim Start. Die Verbindung läuft über HTTP; beim Kunden braucht es HTTPS oder einen SSH-Tunnel.

- **Neuer Lauf in vier Schritten:** (1) Quelle: Zip aus einer Liste wählen oder vom eigenen Rechner hochladen; die Liste zeigt hochgeladene Zips (`<jobs_dir>/quellen`, höchstens `[server] max_upload_mb`, Standard 500) und Zips aus `[server] quellen_ordner`; ein anderer Pfad auf dem Server geht auch. (2) Datenbanken und Objekttypen: eine Tabelle mit einer Zeile je Datenbank und einer Spalte je Objekttyp (Tabelle, View, Procedure, Function, Trigger, Synonym, Sequence, Skript), mit Anzahl. Häkchen je Zeile und je Spalte. Dafür übersetzt mAIgrate die Quelle einmal nach den Regeln (ohne LLM und Teradata, bei 1400 Dateien etwa 5 Sekunden) und behält das Ergebnis, bis sich die Datei ändert. Der Lauf übersetzt trotzdem die ganze Quelle, damit Views und Procedures die Tabellen anderer Datenbanken kennen. Ergebnis, Bericht und Einspielen enthalten dann nur die gewählten Objekte (`datenbanken`, `arten` im Auftrag; leer = alle). Freie Muster wie `--nur`/`--ohne` unter «Erweitert». (3) Aktion: Übersetzen, Prüfen, Einspielen, Objekttest, je mit einem Satz Erklärung. (4) Optionen mit Erklärung: was einspielen (alles, nur Views, nur Procedures), Stichproben, nur planen, Tabellen ersetzen.
- **Sprache:** Deutsch oder Englisch unter «Einstellungen», gespeichert im Browser. Berichte, Gründe und Meldungen des Dienstes bleiben deutsch. Die Einstellungen zeigen ausserdem die Verbindung (MCP, LLM, Präfix …) und können das Token im Browser vergessen. Ein Lauf ist ein Auftrag in einer Warteschlange; Aufträge laufen nacheinander, weil es nur einen LLM-Rechner gibt. Wartende Aufträge lassen sich abbrechen.
- **Volle Läufe** über alle Views oder Procedures (Einspielen ohne Stichprobe, Objekttest ohne Stichprobe) lehnt der Dienst ab, ausser sie sind ausdrücklich bestätigt (Häkchen und Rückfrage in der Oberfläche).
- **Projekte (F27):** Jede Quelle gehört zu einem Projekt, gewählt oben in der Kopfzeile. Je Projekt getrennt sind Läufe, Regeln (Entscheide aus dem Chat), Merklisten, Nachlieferung und Beschreibungen. Die Liste steht in `<jobs_dir>/projekte.json`, die Dateien liegen unter `<rules.dir>/projekte/<id>/` (`maigrate_server::projekte`). Beides ist nicht im Repo. Ein Zip ohne Projekt bekommt von selbst eines. Menü «Projekte»: öffnen, umbenennen, Zip ersetzen (Läufe, Regeln und Listen bleiben), archivieren, neu anlegen mit Zip oder Ordner. Gelöscht wird nie etwas. Beim ersten Start verteilt der Dienst die bisherigen Dateien aus `<rules.dir>`: Einträge mit bekannter Quelle zu ihrem Projekt, alles andere (auch `rules.toml`) zum Projekt mit den meisten Läufen; die alten Dateien bleiben liegen. In einem Projekt gelten nur die eingebauten und seine eigenen Regeln. `<rules.dir>/rules.toml` gilt weiter für die CLI und für Läufe ohne Projekt. Die Warteschlange ist für alle Projekte dieselbe. Das Format kennt je Projekt schon mehrere Quellen mit Art; ausführen kann mAIgrate heute genau eine (F28–F30).
- **Ablage:** je Lauf ein Ordner unter `jobs_dir` mit `job.json` (Auftrag, Stand, Fortschritt) und `ergebnis/` (dieselben Dateien wie bei der CLI). Nach einem Neustart sind frühere Läufe wieder da; was lief oder wartete, gilt als abgebrochen.
- **Ansicht je Lauf:** ein Ablauf in drei Stufen. (1) **Übersicht:** eine Zeile je Datenbank, darunter je Objekttyp. Spalten: Gesamt, über Regeln, LLM nötig/Hinweis, Objekt fehlt/manuell; bei Einspiel-Läufen ok über Regeln, ok mit LLM, LLM-Fassung prüfen, nicht ok, nicht gesendet; beim Objekttest ok und Fehler; dazu offene Rückfragen. (2) Ein Klick auf eine Zahl zeigt darunter die **Liste** dieser Objekte mit Stand, Anzahl Rückfragen und erstem Grund. (3) Ein Klick auf ein Objekt öffnet die **Objektseite** über die ganze Breite: Code alt und neu, farbig markiert (fehlende Objekte und `-- TODO` gelb, Namen aus Teradata-Fehlern rot), rechts die Befunde, die Rückfragen zu diesem Objekt mit Vorschau und Antwort-Knöpfen und der Chat zu diesem Objekt. ‹ › wechselt zum nächsten Objekt der Liste. Fortschritt, Einspielen/Prüfung, Objekttest, Bericht und Dateien stehen klein unter «Mehr»; während ein Lauf läuft, zeigt er den Fortschritt.
- **Lineage (F16, F17):** zwei Seiten in einer Ansicht, umschaltbar: «Quelle (MS SQL)» und «Ziel (Teradata)». Beim Umschalten bleibt das Objekt gewählt. Menü «Lineage», dazu Links im Startformular (Auswahl), im Kopf eines Laufs und auf der Objektseite. mAIgrate liest die Verweise aus dem MS-SQL-Code (`maigrate_core::herkunft`), nicht aus der Übersetzung. So zählen auch Aufrufe, die nach den Regeln wegfallen, und Objekte, die im Export fehlen. Arten: liest, schreibt (`INSERT`, `UPDATE`, `DELETE`, `MERGE`, `TRUNCATE`, `SELECT … INTO`, auch über Alias), ruft auf (`EXEC`), nutzt Function. Die Pfeile zeigen in Richtung der Daten, bei Aufrufen vom Aufrufer zum Aufgerufenen. Stufe 1 zeigt die Datenbanken der Auswahl, links die Quellen, mit Anzahl Verweise je Pfeil; ein Klick zeigt die Objekte der Datenbank. Stufe 2 zeigt ein Objekt mit Vorgängern und Nachfolgern (1, 2, 3 oder alle Stufen) und darunter seinen Code mit den markierten Verweisen. Gezeigt wird nur, was gewählt ist (Datenbanken und Objekttypen). Ein Häkchen blendet Objekte ausserhalb der Auswahl und fehlende grau ein. Kein Datenfluss und darum nicht dabei: Fremdschlüssel, `CREATE`/`ALTER`/`DROP TABLE`, `CREATE INDEX`. Grenze: Namen in dynamischem SQL erkennt mAIgrate nicht; solche Objekte tragen einen Hinweis. Muster unter «Erweitert» gelten für die Lineage nicht.
- **Beladung in der Lineage (F21):** Stufe 1 zeigt zuerst «Beladung (ETL)», umschaltbar auf «Alle Verweise». Ein dicker Pfeil heisst: Procedures (P), Skripte (S) oder SSIS-Schritte lesen aus der einen Datenbank und schreiben in die andere. Views dazwischen zählen als Weg, nicht als Quelle. Gestrichelt ist, was nur eine View liest (z. B. ein Star aus Views). Das Schild nennt die Anzahl Lader, ein Klick darauf listet sie mit Quellen, Views und Zielen. Der Pfeil hängt an Quelle und Ziel der Daten, nicht an der Datenbank, in der die Procedure liegt. Jede Datenbank zeigt, wie viele ihrer Tabellen beladen werden; Tabellen, in die nichts schreibt, tragen «ohne Beladung», Lader das Schild «ETL». Datenbanken, die im Zip fehlen, erscheinen als Quelle grau. Ausgeblendet, mit Häkchen zum Zeigen: **Korrektur-Skripte** (ändern nur Tabellen, die schon eine Procedure oder SSIS lädt, oder schreiben in Tabellen, die im Zip fehlen) und **Steuer-Datenbanken** (selbst nicht beladen, aber Quelle für mindestens ein Drittel der beladenen Datenbanken, z. B. Konstanten und Ladedatum). Grenze: bei Skripten und Procedures mit mehreren Befehlen gilt jede gelesene Tabelle als Quelle für jedes Ziel.
- **SSIS in der Lineage (F20):** Liegen im Zip SSIS-Pakete (`.dtsx`) und ihre Verbindungen (`.conmgr`), liest mAIgrate daraus die Ladeschritte (`maigrate_core::ssis`). Ein Schritt ist ein Container des Pakets, zum Beispiel «Load City Dimension»; ein Task ohne Container ist selbst ein Schritt. Gelesen werden Quellen und Ziele der Datenflüsse und «Execute SQL»-Tasks. Die Datenbank kommt aus der Verbindung. Deaktivierte Tasks zählen nicht. Die Tasks stehen in der Reihenfolge, in der das Paket sie ausführt (`PrecedenceConstraint`). Der Schritt steht in der Lineage bei der Datenbank, in die er schreibt, auch im Ziel, dort mit Hinweis: mAIgrate übersetzt SSIS nicht. Grenzen: Skript-Tasks (C#), Aufrufe anderer Pakete, `.ispac`-Dateien; SQL aus Ausdrücken gilt als dynamisch.
- **Lineage des Ziels (F17):** gleiche Ansicht, gelesen aus dem übersetzten Teradata-Code. Aus einem Lauf oder einer Objektseite geöffnet, gilt der Code dieses Laufs, bei Einspiel-Läufen die eingespielte Fassung (z. B. vom LLM). Sonst gilt die Übersetzung nach den heutigen Regeln. Die Auswahl nach Datenbanken meint immer die Quell-Datenbanken. Aufrufe, die nach den Regeln wegfallen, gibt es hier nicht mehr. Dreiteilige Namen (`DB.dbo.NAME`) sind Verweise auf Objekte, die im Export fehlen. Objekte mit `-- TODO` tragen einen Hinweis, weil ihre Verweise noch unvollständig sein können.
- **Todos (F33):** Menü «Todos», getrennt nach mAIgrate und Projekten. Je Todo eine Markdown-Datei mit Kopf (Status, Kategorie, Priorität, wartet auf …); Felder, die mAIgrate nicht kennt, bleiben stehen. Die Dateien bleiben die Quelle, auch für Editor und Obsidian. Hat sich eine Datei inzwischen geändert, lehnt der Dienst das Speichern ab. Gelöscht wird nie, dafür gibt es «verworfen».
- **Wissen (F34):** Menü «Wissen» zeigt die Markdown-Seiten von mAIgrate und vom gewählten Projekt, weitere Ordner nur zum Lesen (`[server] wissen_lesen`), das Regelwerk und die Beschreibungen der Objekte. Die Suche rechnet mAIgrate selbst (Stichworte nach BM25 über Abschnitte, `maigrate_core::wissen`). Dieselbe Suche gibt dem LLM passende Abschnitte mit: im Chat (dort stehen die benutzten Seiten unter der Antwort) und beim Beschreiben eines Objekts. Beim Übersetzen und Reparieren nur aus Seiten mit `ki: übersetzen` im Kopf. Grund: Im Test mit drei Views ersetzte das LLM mit dem Konzept im Prompt Werte durch `NULL`, statt sie zu übersetzen. `ki: nein` hält eine Seite vom LLM fern.
- **Ordner für Todos und Wissen (F35):** Standard ist `docs/todos` und `docs/wissen` für mAIgrate (`[server] todos`, `wissen`) und `todos/`, `wissen/` im Ordner des Projekts. Unter «Einstellungen» lässt sich jeder Ordner ändern, auf Wunsch mit den vorhandenen Dateien. Verschieben heisst: zuerst alles kopieren und vergleichen, dann erst löschen; gibt es im Ziel schon eine gleichnamige Datei, passiert nichts. Ablage in `<jobs_dir>/pfade.json`. Im Container sind nur eingebundene Ordner sichtbar; weitere stehen in `[server] ordner`, danach `deploy/dienst.sh`.
- **Beschreibung je Objekt (F22–F25):** In der Objektansicht der Lineage und auf der Objektseite eines Laufs steht eine Beschreibung in einfacher Sprache: Zweck, Ablauf, je Ein- und Ausgang wofür er da ist und ob es fachliche Daten, Referenz oder Ladesteuerung sind, wie die Eingänge zusammenhängen, warum ein Objekt Eingang und Ausgang zugleich ist, wer es aufruft, was unsicher bleibt. Sie beschreibt immer das Objekt der Quelle, auch auf der Seite «Ziel».
  - **Arbeitsteilung:** Ein- und Ausgänge, Aufrufe und Aufrufer kommen aus der Lineage. Das LLM erklärt sie und arbeitet dabei mit Kürzeln (E1, A1, R1), die Namen setzt mAIgrate ein. Es sieht den Code mit Kommentaren und die Definitionen der Tabellen, bei langen nur die Spalten, die der Code nennt. Danach prüft Code: fehlt ein Verweis, gibt es einen Namen in Backticks im Code nicht, fehlen Umlaute? Dann gibt es einen zweiten Versuch. Zum Schluss liest das LLM den Text selbst gegen den Code und verbessert ihn einmal. Was bleibt, zeigt die Oberfläche an. Ist der Code zu lang für `num_ctx`, sieht das LLM nur den Anfang, auch das steht dabei.
  - **Nur auf Klick, im Hintergrund:** ein Objekt nach dem anderen, die Oberfläche bleibt bedienbar, das Ergebnis wird auch gespeichert, wenn man die Seite verlässt. Ein Neustart des Dienstes bricht einen laufenden Auftrag ab.
  - **Ablage:** `beschreibungen.json` bei den lokalen Regeln, nicht im Repo. Je Eintrag Text, Quelle, Modell, Zeit, Stand und zwei Prüfsummen: Code (ohne Kommentare, Leerraum und Gross/Klein) und Verweise. Gesucht wird nach Objekt und Code, nicht nach dem Namen des Zips. Ein neues Zip mit gleichem Code zeigt dieselbe Beschreibung; mit anderem Code ist sie «veraltet». Wird dort eine neue Fassung übernommen, behält das alte Zip seinen Text.
  - **Prüfen mit KI:** jederzeit, auch ohne Änderung. Findet das LLM nichts, gilt der Text weiter. Sonst zeigt mAIgrate die Abweichungen und einen Vorschlag, alt und neu nebeneinander. Über einen vorhandenen Text schreibt das LLM nie selbst; ersetzt wird nur mit «Übernehmen», bei Text von Hand nach Rückfrage. Abschnitte mit eigenem Titel (z. B. «Notiz») kommen unverändert in den Vorschlag.
  - **Form für weitere LLM-Aufgaben:** `maigrate_core::aufgabe` beschreibt eine Aufgabe als Prompt, Eingaben und Prüfung der Antwort. Den Ablauf steuert der Code, das LLM ruft nichts auf.
- **Merklisten (F18, F19):** beliebig viele Listen mit Namen; jeder Eintrag steht in einer. Skripte, Objekte, Namen und Code-Stellen, die beim Durchsehen auffallen. Ein Rechtsklick in der Oberfläche setzt sie auf die gewählte Liste (zuletzt benutzt, im selben Menü umschaltbar; «Neue Merkliste anlegen» geht auch dort): auf Zeilen von Listen, Kästen der Lineage, Objektnamen in Texten und Befunden, eine Code-Zeile oder markierten Code (MS SQL oder Teradata, mit Zeilennummern). Danach lässt sich gleich eine Notiz eingeben. Mit Umschalttaste und in Eingabefeldern bleibt das Menü des Browsers. Menü «Merkliste»: Listen als Reiter, anlegen, umbenennen, löschen, Eintrag in eine andere Liste verschieben; je Liste Reihenfolge = Priorität, Status (offen, erledigt), Notiz, «Öffnen» springt zur Stelle, Eintrag von Hand, Markdown zum Weitergeben. Ablage: `merkliste.json` bei den lokalen Regeln, nicht im Repo. Eine Datei mit nur einer Liste (altes Format) liest mAIgrate weiter; die Einträge kommen in die Liste «Allgemein».
- **Chat je Objekt (C1, C2):** Auf der Objektseite. Die **Rückfragen von mAIgrate** stellt mAIgrate selbst aus den Regeln und Ergebnissen des Laufs, je mit Antworten als Knöpfen. Das sind Aufrufe, die vorläufig wegfallen (`note` mit «vorläufig» oder «Entscheid offen»): «Weglassen bestätigen» oder «Nachliefern». Dazu fehlende Procedures (weglassen oder nachliefern), fehlende Functions und Tabellen nach Wirkung (ersetzen mit Ausdruck bzw. Objekt oder «wird nachgeliefert»), LLM-Fassungen mit Befund (U14) und Objekte mit Fehler («neu übersetzen» mit Hinweis fürs LLM). Ein Entscheid gilt für alle Objekte mit derselben Frage. Darunter **Fragen an mAIgrate** als freier Text: «status» beantwortet mAIgrate selbst, alles andere das LLM. Es bekommt den Code des Objekts (MS SQL und Teradata, je höchstens 6000 Zeichen), seine Befunde und den Stand des Laufs. Der Verlauf steht je Objekt (`objekt` im Eintrag). Das LLM schlägt Aktionen nur vor; sie erscheinen als Knopf und laufen erst auf Klick. Ans LLM geht nur Code (SQL, Status, Namen, Fehlermeldungen), keine Tabelleninhalte.
- **Entscheide in die Regeln (C2):** Regel-Entscheide schreibt mAIgrate in `<[rules] dir>/rules.toml`: `[procedure.calls.NAME]` mit `action = "drop"` oder `"call"` (wird nachgeliefert) und `[missing."NAME"]` mit `sql`, `target` oder nur `note`. Davor steht ein Kommentar mit Lauf, Datum und Benutzer. Ein bestehender Abschnitt wird ersetzt, der Rest der Datei bleibt samt Kommentaren. Ist die Datei danach ungültig, bleibt die alte Fassung. Ungültige Namen und `CHARACTER SET LATIN` lehnt mAIgrate ab. Der Dienst lädt die Regeln neu; der nächste Lauf kennt sie ohne Neustart. Verlauf und erledigte Rückfragen stehen in `<lauf>/chat.json`.
- **Neu übersetzen (C1):** startet einen gezielten Einspiel-Lauf nur für die gewählten Views und Procedures (`objekte`). Alles andere muss schon bestehen. Das LLM übersetzt auch Objekte, die über Regeln gehen (`llm_erzwingen`), mit dem Hinweis des Benutzers im Prompt und ohne gespeicherte Antwort. Danach folgt die fachliche Prüfung (U14). Ein gezielter Lauf gilt nicht als voller Lauf.
- **Links:** `#lauf=4&tab=uebersicht&db=DB&art=View&c=miss&objekt=MG_DB.V_NAME` öffnet einen Lauf, eine Zahl der Übersicht und ein Objekt direkt. Alte Links mit `tab=gesamt`, `objekte` oder `chat` öffnen die Übersicht.
- **API** (JSON): `POST /api/login`, `POST /api/logout`, `GET /api/ich`, `POST /api/passwort`, `GET /api/info`, `GET /api/quellen`, `POST /api/quellen?name=x.zip` (Zip als Body), `GET /api/quellen/ordner?quelle=…`, `GET /api/quellen/inhalt?quelle=…` (Datenbanken und Objektarten, nur für Quellen aus der Liste), `GET /api/quellen/lineage?quelle=…` (Knoten und Kanten der ganzen Quelle), `GET /api/quellen/code?quelle=…&id=…` (Code eines Objekts), beide mit `&seite=ziel` und wahlweise `&lauf=<id>` für das Ziel, `GET|POST /api/merkliste`, `GET /api/merkliste.md`, `GET /api/jobs/<id>/stellen?art=aufruf|fehlt&name=…` (Stellen einer Rückfrage), `GET /api/jobs/<id>/quelltext?datei=…` (Datei aus der Quelle des Laufs), `GET|POST /api/jobs`, `GET /api/jobs/<id>?from=n` (Stand und neue Ereignisse), `DELETE /api/jobs/<id>` (wartenden Auftrag abbrechen), `GET /api/jobs/<id>/dateien`, `GET /api/jobs/<id>/datei?pfad=…` (nur innerhalb des Ergebnisordners).
- **Technik:** Crate `maigrate-server` mit `tiny_http` (synchron, wie der Rest; jede Anfrage in einem eigenen Thread). HTML, CSS und JavaScript stecken im Binary, ohne eigenen Frontend-Build. Die Abläufe teilen sich CLI und Dienst über `maigrate_core::runner`.

## Module in `maigrate-core`

| Modul | Aufgabe |
|---|---|
| `source` | Schnittstelle `Source`; zuerst Zip und Verzeichnis. Encoding je Datei erkennen, an `GO` trennen. |
| `parse` | T-SQL parsen ins Objektmodell. Kandidat: Crate `sqlparser` mit MS-SQL-Dialekt. Was er nicht versteht, bleibt als Rohtext und geht ans LLM. |
| `model` | Objektmodell und Abhängigkeitsgraph |
| `rules` | Typ-Mapping, Tabellen- und Index-Übersetzung, Namensregeln |
| `llm` | Client für `/v1/chat/completions`, Prompts, Antwort aus dem Codeblock lesen, Cache |
| `check` | statische Prüfungen (reservierte Wörter, `LATIN`, Länge, `:wort`) |
| `mcp` | MCP-Client (Streamable HTTP, JSON-RPC). Kandidat: Crate `rmcp` (offizielles Rust-SDK). |
| `deploy`, `deploy_proc` | Reihenfolge, Prüf-Lauf, Einspielen, Reparaturschleife; Procedures mit Diagnose nach 5526 |
| `progress` | Fortschritts-Ereignisse für die Frontends |
| `report` | Bericht als Markdown und JSON, Ziel-SQL als Dateien |

Die Konfiguration steht in `maigrate.toml`: Typ-Mapping, Namensregeln, Overrides. Endpunkte und Zugangsdaten stehen in `maigrate.local.toml`. Diese Datei ignoriert Git.

## Tests

- **Golden Tests:** Paare aus MS-SQL-Eingabe und erwartetem Teradata-SQL im Repo. Nur selbst geschriebene Beispiele, keine Skripte aus dem Testbestand.
- **Regeln** werden ohne Teradata und ohne LLM getestet.
- **Integrationstest** gegen die Teradata hinter dem MCP-Server, nur lokal, nicht in CI.
- **Objekttest nach dem Einspielen** (`maigrate test <quelle> --out <ordner> --sample n | --alle`): liest jede eingespielte View mit `SELECT TOP 1 *`. Grund: Teradata prüft beim Anlegen einer View nur, ob sie sich übersetzen lässt. Manche Fehler kommen erst beim Lesen, z. B. LATIN und UNICODE gemischt (Fehler 5355). `SELECT *` löst alle Spalten auf und findet sie auch auf leeren Tabellen; `COUNT(*)` reicht nicht. Fehler, die von Werten abhängen, findet der Test nur mit Daten. Bericht `objekttest.md` und `.json`. Procedures ruft der Test nicht auf: viele ändern Strukturen (Constraints, Indizes), ein Aufruf ist kein reiner Test.

## Ausbaustufen

1. CLI: Zip/Verzeichnis lesen, Datenbanken und Tabellen regelbasiert übersetzen, als Dateien ausgeben, Bericht. Kein LLM, kein Teradata.
2. Prüfen und Einspielen über MCP, inklusive `CREATE DATABASE`.
3. Indizes und Constraints.
4. Views über LLM mit Reparaturschleife.
5. Procedures, danach Functions und Trigger.
6. Weitere Quellen: Verzeichnis wählen, Git, MS SQL direkt.
7. HTTP-Service, dann Browser-Oberfläche und Desktop-App. `deploy` läuft dort als Job: starten, Fortschritt abfragen, Ergebnis holen. Jobs laufen nacheinander, weil es nur einen LLM-Rechner gibt. Die CLI behält den lokalen Modus und bekommt `--server <url>` als zweiten Weg.
8. Datenmigration.
9. Tests und Vergleich: Objekte testen, Loads auf Teradata ausführen, Ergebnisse mit dem MS-SQL-Altsystem vergleichen.
10. Chat während der Migrationsläufe, über den HTTP-Service.

## Entscheide

| Nr | Frage | Entscheid |
|---|---|---|
| F1 | Quelle | Zuerst das Zip mit exportierten Skripten. Später Verzeichnis wählen, direkt aus Git, direkt aus MS SQL (Todos). |
| F2 | Objektarten | Tabellen und Views zuerst. Alle weiteren Objektarten als Todos. |
| F3 | DDL oder Daten | Zuerst nur DDL. Daten später. |
| F4 | «Service» | Zuerst eine CLI, die das Backend als Bibliothek aufruft. Dann ein HTTP-Service, dann eine Mac-App. Später präzisiert: Desktop-App, gleichrangig mit dem Zugriff über den Browser. |
| F5 | Zielumgebung | Die Teradata hinter dem bestehenden MCP-Server im Homelab. |
| F6 | Datenbanken anlegen | mAIgrate legt sie an, unter der Eltern-Datenbank `MAIGRATE` (2 GB). Name aus `USE` hat Vorrang vor dem Verzeichnis, davor Präfix `MG_`. Je Datenbank 100 MB. |
| F7 | Primary Index | PK wird UPI, sonst der erste Unique Index, sonst NOPI. Override-Datei je Tabelle. |
| F8 | Foreign Keys | Soft-RI (`WITH NO CHECK OPTION`) |
| F9 | `varchar(max)` | `VARCHAR(32000)`, `CLOB` per Override |
| F10 | Reservierte Wörter | Umbenennen mit `_` am Ende (`Date` → `Date_`) |
| F11 | SQL ausführen | über `base_readQuery` des bestehenden MCP-Servers; DDL getestet |
| F12 | LLM | Ollama im Homelab, Modell `qwen4:35b-a3b`; seit 2026-12-17 `qwen4:35b-a3b-q8_0` (Modellvergleich) |
| F13 | Bestehende Objekte | Abbrechen, ausser mit Schalter `--replace` |
| F14 | Rust im Container | installiert |

