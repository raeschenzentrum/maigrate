---
titel: "Vector Store für Chat und Suche"
status: "offen"
kategorie: "Übriges"
stufe: "7"
---

Code, Beschreibungen und Zusammenfassungen von Code-Stücken (U35, Strategie 4) in einem Vector Store ablegen. Ein Vector Store findet zu einer Frage die passenden Stellen, auch ohne genauen Namen.

Wofür:

- **Chat:** Fragen über viele Objekte beantworten, z. B. «Wo wird `AKTIONSCODE` berechnet?». Der Chat bekommt die passenden Stellen als Kontext statt des ganzen Bestands.
- **Ähnliche Objekte finden:** z. B. gleich gebaute Procedures, die sich nur in der Tabelle unterscheiden. Hilft auch bei Regeln, die für alle davon gelten.
- **Beschreiben:** passende Beschreibungen verwandter Objekte als Kontext mitgeben.

Nicht dafür: die Beschreibung eines einzelnen langen Objekts. Sie braucht alle Stücke, nicht nur die passendsten (U35).

Offen:

- Welches Embedding-Modell läuft lokal, z. B. über Ollama?
- Wo wird der Store abgelegt? Je Projekt, wie die Beschreibungen.
- Wann wird neu berechnet? Über die Prüfsummen von Code und Beschreibung.
