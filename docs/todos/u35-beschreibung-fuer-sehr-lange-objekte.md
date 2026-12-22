---
titel: "Beschreibung für sehr lange Objekte"
status: "in Arbeit"
kategorie: "Frontends"
stufe: "6"
---

Bei sehr langen Procedures bricht die Beschreibung (F22) mit einem Fehler ab:

> LLM antwortet mit HTTP 400 Bad Request: the prompt is longer than the context length currently available to the model

## Ursache

mAIgrate schätzt die Länge des Prompts über die Anzahl Zeichen. `platz()` in `crates/maigrate-core/src/beschreibung.rs` rechnet mit 3 Zeichen je Token und lässt 8000 Tokens für Anweisung, Verweise, Wissen und Antwort frei. Bei `num_ctx = 32768` darf der Code damit 74'000 Zeichen lang sein.

Die Schätzung stimmt bei langem SQL nicht. Gemessen am lokalen Modell (qwen4, `prompt_eval_count`), je 20'000 Zeichen Code:

| Procedure | Zeichen je Token |
|---|---|
| lange Procedure mit vielen gleich gebauten Anweisungen (3 Stück) | 2,37 bis 2,54 |
| kurze Procedure (3'539 Zeichen) | 3,28 |

Die längste Procedure im Testbestand hat 66'792 Zeichen, also etwa 28'000 Tokens. mAIgrate kürzt sie nicht, weil sie unter 74'000 Zeichen liegt. Mit Anweisung und Verweisen wird der Prompt länger als 32'768 Tokens. Betroffen sind im Testbestand 1 Procedure über 40'000 Zeichen und 5 über 20'000 Zeichen (von 306). Bei den kürzeren hängt es davon ab, wie viele Verweise und Tabellen dazukommen.

Die Fehlermeldung steht heute roh in der Oberfläche. Sie sagt nicht, was zu tun ist.

## Strategien

| Nr. | Strategie | Wirkung | Aufwand |
|---|---|---|---|
| 1 | Vorsichtiger schätzen: 2,2 Zeichen je Token und alles mitzählen (Anweisung, Verweise, Tabellen, Wissen, Platz für die Antwort) | Behebt den Fehler fast immer. Sehr lange Objekte werden dafür gekürzt beschrieben | klein |
| 2 | Bei diesem Fehler automatisch mit halbem Platz noch einmal fragen, höchstens zweimal | Fängt ab, was die Schätzung nicht trifft, auch bei anderen Modellen | klein |
| 3 | Code vor dem Senden verdichten: Kommentare und Leerraum weg, gleich gebaute Anweisungen zusammenfassen (z. B. «40 weitere `ALTER TABLE … ADD CONSTRAINT` für die Tabellen X, Y, …») | Lange, gleichförmige Procedures passen ganz hinein, ohne Kürzung | mittel |
| 4 | In Teilen beschreiben: Code an Anweisungsgrenzen in Stücke teilen, je Stück eine kurze Zusammenfassung, am Schluss die Beschreibung aus den Zusammenfassungen und den Verweisen | Auch beliebig lange Objekte werden ganz gelesen. Die Verweise bleiben genau, weil sie aus der Lineage kommen | gross, mehrere LLM-Aufrufe je Objekt |
| 5 | Grösseren Kontext nur für lange Objekte: `num_ctx` je Anfrage erhöhen, bis zu einer Obergrenze in der Konfiguration (z. B. `num_ctx_max = 65536`) | Keine Kürzung, solange der Speicher der GPU reicht. Ollama lädt das Modell dafür neu, das dauert | klein, hängt vom Server ab |
| 6 | Verständliche Meldung statt HTTP 400: «Objekt zu lang für das Modell. Die Beschreibung beruht auf den ersten N Zeilen.» Kürzung in der Beschreibung sichtbar machen | Der Benutzer weiss, worauf der Text beruht | klein |

Zu prüfen: Ollama meldet «currently available». Möglich ist, dass der Server weniger Kontext gibt als `num_ctx`, z. B. wegen `OLLAMA_CONTEXT_LENGTH` oder mehrerer paralleler Anfragen. Das ändert nichts an den Strategien, nur an der Obergrenze.

## Vorschlag

1. Zuerst 1, 2 und 6. Damit gibt es keinen Abbruch mehr, und gekürzte Beschreibungen sind als solche erkennbar.
2. Danach 3. Die langen Procedures im Testbestand sind gleichförmig und passen danach wahrscheinlich ganz hinein.
3. 4 nur, wenn danach noch Objekte gekürzt werden müssen. 5 nur, wenn der LLM-Server genug Speicher hat.

Prüfen mit der längsten Procedure des Testbestands und mit F25 (Beschreibung prüfen), das denselben Platz braucht.

## Umgesetzt (2026-12-22)

- **1:** `platz()` rechnet mit 2,2 Zeichen je Token und lässt 6000 Tokens für die Antwort frei, auch für die Korrektur, bei der die erste Antwort im Prompt steht. Mitgezählt werden Anweisungen, Verweise, Wissen und der bisherige Text. Ein Test prüft, dass ein Objekt so lang wie die längste Procedure in 32'768 Tokens passt.
- **2:** Meldet das LLM einen zu langen Prompt, fragt `loese()` mit der Hälfte des Codes noch einmal, danach mit einem Viertel. Gilt für alle Aufgaben, auch für «Beschreibung prüfen».
- **6:** Reicht auch ein Viertel nicht, kommt eine Meldung mit der Abhilfe (`[llm] num_ctx` oder ein Modell mit mehr Kontext) statt «HTTP 400». Eine gekürzte Beschreibung trägt wie bisher den Hinweis, dass das LLM nur den Anfang gelesen hat.

Strategie 3 ist auch umgesetzt (Funktion `verdichte` in `crates/maigrate-core/src/beschreibung.rs`):

- Greift nur, wenn der Code nicht in den Prompt passt. Kürzerer Code geht unverändert ans LLM.
- Leerzeilen und Trennlinien aus `-` fallen weg. Andere Kommentare bleiben, wenn es so passt. Sonst fallen auch sie weg. Kommentare erklären oft, was der Code nicht zeigt, zum Beispiel was vor dem Aufruf zu tun ist.
- Die Zusammenfassung sagt dem LLM ausdrücklich, dass die Wiederholungen echter Code sind. Ohne diesen Satz hielt das LLM sie für auskommentiert.
- Wiederholt sich ein Block von 1 bis 8 Zeilen mindestens dreimal und unterscheidet sich nur in Namen, Zahlen und Strings, bleiben die ersten zwei Wiederholungen ganz. Von den übrigen steht je eine Kommentarzeile mit den Werten, die sich ändern. So sieht das LLM alle Tabellen und Spalten.
- Als Name gilt, was in `[...]` steht oder `_` oder eine Ziffer enthält. Namen ohne beides erkennt die Verdichtung nicht.
- Reicht auch das nicht, wird wie bisher gekürzt.

Gemessen an der längsten Procedure im Testbestand: 66'792 Zeichen vorher, 49'795 verdichtet mit Kommentaren, 44'009 ohne. Der Platz bei 32'768 Tokens reicht für etwa 52'000 Zeichen. Die Procedure geht also mit Kommentaren ganz ans LLM. Mit dem LLM getestet: nicht gekürzt, Beschreibung in 103 Sekunden, kein Befund.

Offen: 4 und 5.

## Weiteres Vorgehen (Entscheid 2026-12-22)

Kürzen ist nur eine Notlösung. Wird der Code abgeschnitten, sieht das LLM nur den Anfang und kann den Zweck falsch einschätzen. Beispiel: Die Procedure baut erst Hilfstabellen auf und lädt erst ganz am Schluss die eigentliche Zieltabelle. Die Verweise bleiben auch dann vollständig, weil sie aus der Lineage kommen. Falsch oder dünn wird nur die Erklärung.

Darum in dieser Reihenfolge:

1. **3, Code verdichten:** gleich gebaute Anweisungen zusammenfassen. Billig, und bei den langen Procedures im Testbestand reicht das wahrscheinlich.
2. **4, in Teilen beschreiben,** für alles, was danach noch zu lang ist:
   - **Aufteilen:** Code an Anweisungsgrenzen in Stücke teilen, z. B. je Block mit `INSERT`, `UPDATE` oder `MERGE`. Kommentare bleiben bei ihrem Stück, weil sie oft gerade dieses Stück erklären. Code und Kommentare nicht getrennt schicken, sonst geht der Bezug verloren.
   - **Verstehen:** Das LLM beschreibt jedes Stück kurz: was es liest, was es schreibt, wozu.
   - **Ablegen:** jede Zusammenfassung mit Prüfsumme des Stücks speichern. Ändert sich der Code, liest mAIgrate nur die geänderten Stücke neu.
   - **Zusammenführen:** Aus den Zusammenfassungen und den Verweisen aus der Lineage schreibt das LLM die Beschreibung des ganzen Objekts.
   - Kurze Objekte bleiben bei einem Aufruf.
3. Gekürzt beschreiben nur noch, wenn auch 3 und 4 nicht reichen.

Ein Vector Store hilft hier nicht. Er findet zu einer Frage die passenden Stücke, eine Beschreibung braucht aber alle Stücke. Er ist eigenes Todo U36.

