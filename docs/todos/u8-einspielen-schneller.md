---
titel: "Einspielen schneller"
status: "erledigt"
kategorie: "Übriges"
stufe: "2"
erledigt: "2026-12-17"
---

Einspielen schneller: Bündeln geht nicht (ein DDL je Request). Tabellen, Indizes und Constraints gehen parallel über mehrere MCP-Verbindungen (`[mcp] parallel`, Standard 4); Foreign Keys, Views und Procedures nacheinander. `check` über 603 Tabellen: 363 s → 109 s
