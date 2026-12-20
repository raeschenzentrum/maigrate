---
titel: "Wegweiser"
ki: nein
---
# Wissen von mAIgrate

Was für alle Projekte gilt. Das LLM bekommt im Chat und beim Beschreiben die Abschnitte, die zur Frage passen.

- [Konzept](konzept.md): Aufbau, Regeln, Besonderheiten von Teradata, Entscheide

So schreibst Du eine Seite:

- Eine Markdown-Datei je Thema, mit klaren Überschriften. mAIgrate sucht nach Abschnitten, darum sagt jede Überschrift am besten, worum es geht.
- Begriffe ausschreiben, wie sie im Code stehen, zum Beispiel `DATEDIFF`. Danach sucht mAIgrate.
- `ki: übersetzen` im Kopf der Datei gibt sie auch beim Übersetzen und Reparieren mit. Nur für kurze, eindeutige Regeln: Allgemeine Texte verschlechtern das Ergebnis. In einem Test ersetzte das LLM damit Werte durch `NULL`.
- `ki: nein` hält die Datei vom LLM fern.

Wissen zu einem Projekt gehört in den Ordner des Projekts. Dieser Ordner ist öffentlich: keine Namen von Kunden und keine Objekte aus Kundenbeständen.
