---
titel: "Dezimal-Division wie in MS SQL rechnen"
status: "erledigt"
kategorie: "Übriges"
stufe: "4"
erledigt: "2026-12-18"
---

Dezimal-Division: Teradata behält bei `DECIMAL(5,2) / 100` nur die Nachkommastellen des Dividenden (0.077 wird 0.08), MS SQL mindestens 6. Beispiel `ROUND(10.77 / (1 + 7.7 / 100), 2)`: Teradata 9.97, MS SQL 10.00. Betrifft Views, Procedures, Functions. Regel: Dividend `* 1.000000`, wenn eine Seite DECIMAL ist (Literal mit Punkt, Spalte, Variable, Parameter, `CAST`); auf Teradata geprüft (10.00 wie MS SQL). Im Testbestand keine DECIMAL-Division (nur zwei mit `SMALLINT`, die bleiben)
