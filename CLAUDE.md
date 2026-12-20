# mAIgrate

Migriert MS-SQL-Skripte nach Teradata. Konzept: `docs/wissen/konzept.md`, Todos: `docs/todos/` (je Todo eine Datei, Aufbau in `docs/todos/README.md`).

## Aufbau

- Cargo-Workspace: `crates/maigrate-core` (Backend als Bibliothek), `crates/maigrate-cli` (Binary `maigrate`).
- Bauen und prüfen: `cargo build`, `cargo test`, `cargo clippy --all-targets`, `cargo fmt`.
- `cargo` liegt unter `$HOME/.cargo/bin`. Interaktive Shells laden es über `~/.bashrc`. In Skripten und nicht-interaktiven Shells (auch Claude-Bash) vorher `source "$HOME/.cargo/env"`.
- Aufruf: `cargo run -- translate|check|deploy <zip-oder-verzeichnis> --out <ordner>`; Ausgaben nach `target/…`, das ignoriert Git.
- Regelwerk: `crates/maigrate-core/rules/` (eingebaut). Eigene Regeln im Ordner `rules/` oder `[rules] dir`; `maigrate rules export` schreibt die Vorlage. UNICODE bleibt fest im Code.
- LLM-Läufe über alle Views oder alle Procedures nur auf ausdrückliches Kommando; für Entwicklung `deploy --views-only --views-sample 25` bzw. `deploy --procs-only --procs-sample 20`.
- `maigrate sql <datei>` führt SQL über den MCP-Server aus (Statements getrennt durch eine Zeile `@@`), zum Ausprobieren von Teradata-Verhalten.
- Konfiguration: `maigrate.toml` (im Repo, falls nötig) und `maigrate.local.toml` (ignoriert: MCP-Endpunkt, Präfix, PERM).
- Golden Tests: `crates/maigrate-core/tests/golden/<fall>/` mit `input/` und `expected/`. Nur selbst geschriebene Beispiele, nie Skripte aus Kundenbeständen.

## Arbeitsweise

- Rust, Edition 2024, Build mit `cargo`.
- Wissen, Regeln und Best Practices stehen in einem externen Doku-Vault. Wo er liegt, steht in `CLAUDE.local.md` (nicht im Repo).
- Den Vault nur lesen, dort nichts ändern.

## Öffentlich

Dieses Repo liegt auf GitHub. Darum gehören hier nicht hinein:

- Kundennamen, Kundendaten, interne Hostnamen oder IP-Adressen
- Inhalte aus Kundenprojekten des Vaults
- Zugangsdaten
