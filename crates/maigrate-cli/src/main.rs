//! Kommandozeile von maigrate.

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use maigrate_core::llm::LlmClient;
use maigrate_core::mcp::McpExecutor;
use maigrate_core::progress::{Event, Progress};
use maigrate_core::rules::book;
use maigrate_core::rules::table::Status;
use maigrate_core::td::Executor;
use maigrate_core::{Config, deploy, report, source};

#[derive(Parser)]
#[command(
    name = "maigrate",
    version,
    about = "Migriert MS-SQL-Skripte nach Teradata"
)]
struct Cli {
    /// Zusätzliche Konfigurationsdatei. Immer gelesen werden, falls vorhanden,
    /// `maigrate.toml` und danach `maigrate.local.toml` im aktuellen Ordner.
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    /// Nur diesen Teil der Quelle lesen (Ordner, Datei oder Muster mit * und **); mehrfach möglich
    #[arg(long, global = true, value_name = "muster")]
    nur: Vec<String>,
    /// Diesen Teil der Quelle auslassen; mehrfach möglich
    #[arg(long, global = true, value_name = "muster")]
    ohne: Vec<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Regelwerk: eingebaute Fassung herausschreiben
    Rules {
        #[command(subcommand)]
        cmd: RulesCmd,
    },
    /// Quelle lesen und Übersicht ausgeben, ohne Dateien zu schreiben
    Analyse {
        /// Zip-Datei oder Verzeichnis mit .sql-Dateien
        quelle: PathBuf,
    },
    /// Quelle nach Teradata übersetzen und Ziel-SQL samt Bericht schreiben
    Translate {
        /// Zip-Datei oder Verzeichnis mit .sql-Dateien
        quelle: PathBuf,
        /// Ausgabeordner
        #[arg(long)]
        out: PathBuf,
        /// Bestehenden, nicht leeren Ausgabeordner überschreiben
        #[arg(long)]
        force: bool,
    },
    /// Übersetzen und jede Tabelle in der Prüf-Datenbank anlegen und wieder löschen
    Check {
        quelle: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        force: bool,
    },
    /// Übersetzen und Datenbanken und Tabellen auf Teradata anlegen
    Deploy {
        quelle: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        force: bool,
        /// Bestehende Tabellen in maigrate-Datenbanken löschen und neu anlegen
        #[arg(long)]
        replace: bool,
        /// Nur planen, nichts an Teradata senden
        #[arg(long)]
        dry_run: bool,
        /// Nur Views einspielen; Datenbanken und Tabellen müssen bestehen
        #[arg(long)]
        views_only: bool,
        /// Nur eine Stichprobe von n Views (für die Entwicklung)
        #[arg(long, value_name = "n")]
        views_sample: Option<usize>,
        /// Nur Procedures einspielen; Datenbanken, Tabellen und Views müssen bestehen
        #[arg(long)]
        procs_only: bool,
        /// Nur eine Stichprobe von n Procedures (für die Entwicklung)
        #[arg(long, value_name = "n")]
        procs_sample: Option<usize>,
    },
    /// Eingespielte Views lesen (`SELECT TOP 1 *`); findet Fehler, die erst beim Lesen kommen.
    /// Bericht `objekttest.md` und `.json` im Ausgabeordner
    Test {
        /// Zip-Datei oder Verzeichnis mit .sql-Dateien (für die Namen im Ziel)
        quelle: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// Nur eine Stichprobe von n Views
        #[arg(long, value_name = "n", conflicts_with = "alle")]
        sample: Option<usize>,
        /// Alle eingespielten Views lesen
        #[arg(long)]
        alle: bool,
    },
    /// SQL-Datei über den MCP-Server ausführen. Statements trennt eine Zeile mit `@@`.
    /// Zum Ausprobieren von Teradata-Verhalten.
    Sql {
        /// Datei mit SQL
        datei: PathBuf,
    },
}

#[derive(Subcommand)]
enum RulesCmd {
    /// Schreibt rules.toml, reserved_words.txt und prompts/ in einen Ordner
    Export {
        /// Zielordner
        #[arg(long, default_value = "rules")]
        dir: PathBuf,
        /// Bestehende Dateien überschreiben
        #[arg(long)]
        force: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let defaults = [Path::new("maigrate.toml"), Path::new("maigrate.local.toml")];
    let mut cfg = match &cli.config {
        Some(p) => Config::load_layered(&[p.as_path()], &defaults)?,
        None => Config::load_layered(&[], &defaults)?,
    };
    cfg.source.include.extend(cli.nur.iter().cloned());
    cfg.source.exclude.extend(cli.ohne.iter().cloned());
    if let Cmd::Rules {
        cmd: RulesCmd::Export { dir, force },
    } = &cli.cmd
    {
        for p in book::export(dir, *force)? {
            println!("geschrieben: {}", p.display());
        }
        return Ok(());
    }
    let rules_dir = Path::new(&cfg.rules.dir);
    let rb = book::RuleBook::load(rules_dir.is_dir().then_some(rules_dir))?;
    println!("Regeln: {}", rb.source);
    book::install(rb)?;
    match cli.cmd {
        Cmd::Rules { .. } => unreachable!(),
        Cmd::Sql { datei } => {
            let text = std::fs::read_to_string(&datei)?;
            let mut exec = McpExecutor::connect(&cfg.mcp.url, cfg.mcp.sql_tool())?;
            for stmt in text
                .split("\n@@\n")
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let first = stmt.lines().next().unwrap_or_default();
                println!("--- {}", first.chars().take(100).collect::<String>());
                match exec.exec(stmt)? {
                    Ok(rows) => {
                        println!("OK ({} Zeilen)", rows.len());
                        for r in rows.iter().take(20) {
                            println!("  {r:?}");
                        }
                    }
                    Err(e) => println!("FEHLER {e}"),
                }
            }
        }
        Cmd::Test {
            quelle,
            out,
            sample,
            alle,
        } => {
            if sample.is_none() && !alle {
                bail!("--sample n oder --alle angeben");
            }
            let tr = translate(&quelle, &cfg)?;
            let mut exec = McpExecutor::connect(&cfg.mcp.url, cfg.mcp.sql_tool())?;
            let rep = maigrate_core::objtest::test_views(&tr, &mut exec, sample)?;
            maigrate_core::objtest::write(&rep, &out)?;
            println!(
                "Views: {} im Bestand, {} auf Teradata, {} gelesen, {} Fehler",
                rep.views_total,
                rep.views_deployed,
                rep.tested.len(),
                rep.failed()
            );
            for t in rep.tested.iter().filter(|t| !t.ok) {
                if let Some(e) = &t.error {
                    println!("  FEHLER {}.{}: {e}", t.database, t.name);
                }
            }
            println!("\nAusgabe: {}", out.join("objekttest.md").display());
        }
        Cmd::Analyse { quelle } => {
            let tr = translate(&quelle, &cfg)?;
            print_summary(&tr);
        }
        Cmd::Translate { quelle, out, force } => {
            prepare_out(&out, force)?;
            let tr = translate(&quelle, &cfg)?;
            report::write_output(&tr, &out)?;
            print_summary(&tr);
            println!("\nAusgabe: {}", out.display());
        }
        Cmd::Check { quelle, out, force } => {
            prepare_out(&out, force)?;
            let tr = translate(&quelle, &cfg)?;
            report::write_output(&tr, &out)?;
            print_summary(&tr);
            let mut exec = McpExecutor::connect(&cfg.mcp.url, cfg.mcp.sql_tool())?;
            let rep = deploy::check(&tr, &cfg, &mut exec, &mut Konsole::default())?;
            report::write_run(&rep, &out, "pruefung")?;
            print_run(&rep);
            println!("\nAusgabe: {}", out.display());
        }
        Cmd::Deploy {
            quelle,
            out,
            force,
            replace,
            dry_run,
            views_only,
            views_sample,
            procs_only,
            procs_sample,
        } => {
            prepare_out(&out, force)?;
            let tr = translate(&quelle, &cfg)?;
            report::write_output(&tr, &out)?;
            print_summary(&tr);
            let mut exec = McpExecutor::connect(&cfg.mcp.url, cfg.mcp.sql_tool())?;
            let mut llm = if cfg.llm.url.is_empty() {
                None
            } else {
                Some(LlmClient::new(&cfg.llm)?)
            };
            let opts = deploy::DeployOptions {
                replace,
                dry_run,
                views_only,
                views_sample,
                procs_only,
                procs_sample,
            };
            let rep = deploy::deploy(
                &tr,
                &cfg,
                &mut exec,
                llm.as_mut(),
                opts,
                &mut Konsole::default(),
            )?;
            report::write_run(&rep, &out, "einspielen")?;
            // eingespielte Fassung der Views ablegen
            for o in &rep.views {
                if let Some(v) = tr
                    .views
                    .iter()
                    .find(|v| v.database == o.database && v.name == o.name)
                {
                    let note = match (&o.note, &o.error, o.ok) {
                        (Some(n), _, _) => Some(format!("NICHT EINGESPIELT: {n}")),
                        (None, Some(e), false) => {
                            Some(format!("FEHLER nach {} Versuchen: {e}", o.attempts))
                        }
                        (None, _, true) if o.attempts > 1 => {
                            Some(format!("eingespielt nach {} Versuchen", o.attempts))
                        }
                        _ => None,
                    };
                    report::write_view(&out, v, &o.sql, &o.origin, note.as_deref())?;
                }
            }
            // eingespielte Fassung der Procedures ablegen
            for o in &rep.procs {
                if let Some(v) = tr
                    .procs
                    .iter()
                    .find(|v| v.database == o.database && v.name == o.name)
                {
                    let note = match (&o.note, &o.error, o.ok) {
                        (Some(n), _, _) => Some(format!("NICHT EINGESPIELT: {n}")),
                        (None, Some(e), false) => {
                            Some(format!("FEHLER nach {} Versuchen: {e}", o.attempts))
                        }
                        (None, _, true) if o.attempts > 1 => {
                            Some(format!("eingespielt nach {} Versuchen", o.attempts))
                        }
                        _ => None,
                    };
                    report::write_proc(&out, v, &o.sql, &o.origin, note.as_deref())?;
                }
            }
            print_run(&rep);
            println!("\nAusgabe: {}", out.display());
            if rep.aborted.is_some() {
                std::process::exit(2);
            }
        }
    }
    Ok(())
}

fn translate(quelle: &Path, cfg: &Config) -> Result<maigrate_core::Translation> {
    let src = source::open_filtered(quelle, &cfg.source)?;
    maigrate_core::translate(src.as_ref(), cfg)
}

fn prepare_out(out: &Path, force: bool) -> Result<()> {
    if out.exists() && out.read_dir()?.next().is_some() {
        if !force {
            bail!(
                "Ausgabeordner {} ist nicht leer; --force zum Überschreiben",
                out.display()
            );
        }
        std::fs::remove_dir_all(out)?;
    }
    Ok(())
}

/// Fortschritt in der Konsole. Abschnitte bis 50 Objekte Zeile für Zeile,
/// grössere in Schritten von 10 %; Fehler immer.
#[derive(Default)]
struct Konsole {
    started: Option<std::time::Instant>,
}

fn dauer(secs: f64) -> String {
    let s = secs.round() as u64;
    if s >= 3600 {
        format!("{} h {:02} min", s / 3600, (s % 3600) / 60)
    } else if s >= 60 {
        format!("{} min {:02} s", s / 60, s % 60)
    } else {
        format!("{s} s")
    }
}

impl Progress for Konsole {
    fn event(&mut self, e: &Event) {
        match e {
            Event::Phase { name, total } => {
                self.started = Some(std::time::Instant::now());
                if *total > 0 {
                    println!("{name}: {total}");
                }
            }
            Event::Working { object, what, .. } => println!("  … {object}: {what}"),
            Event::Done {
                object,
                index,
                total,
                ok,
                skipped,
                detail,
                secs,
                ..
            } => {
                let elapsed = self
                    .started
                    .map(|s| s.elapsed().as_secs_f64())
                    .unwrap_or(0.0);
                let rest = if *index >= 3 && index < total {
                    format!(
                        ", noch ca. {}",
                        dauer(elapsed / *index as f64 * (total - index) as f64)
                    )
                } else {
                    String::new()
                };
                let detail = detail
                    .as_deref()
                    .map(|d| format!(": {d}"))
                    .unwrap_or_default();
                let step = (*total / 10).max(1);
                if *total <= 50 || !ok {
                    let status = match (ok, skipped) {
                        (true, _) => "ok",
                        (false, true) => "nicht gesendet",
                        (false, false) => "FEHLER",
                    };
                    println!(
                        "  [{index}/{total}] {object} {status}{detail} ({}{rest})",
                        dauer(*secs)
                    );
                } else if index % step == 0 || index == total {
                    println!("  [{index}/{total}] nach {}{rest}", dauer(elapsed));
                }
            }
        }
    }
}

fn print_run(rep: &deploy::RunReport) {
    println!(
        "\n{}{}:",
        rep.kind,
        if rep.dry_run { " (Trockenlauf)" } else { "" }
    );
    if let Some(a) = &rep.aborted {
        println!("  abgebrochen:");
        for l in a.lines() {
            println!("    {l}");
        }
        return;
    }
    if rep.dry_run {
        println!(
            "  {} Statements geplant, {} statisch abgelehnt, {} nicht gesendet (manuell)",
            rep.steps.len(),
            rep.steps.iter().filter(|s| !s.ok).count(),
            rep.skipped.len()
        );
        return;
    }
    println!(
        "  {} Statements, {} ok, {} Fehler, {} nicht gesendet (manuell)",
        rep.steps.len(),
        rep.count(true),
        rep.steps.iter().filter(|s| !s.ok).count(),
        rep.skipped.len()
    );
    if !rep.verify.is_empty() {
        println!("  Abgleich: {} Abweichungen", rep.verify.len());
    }
    if !rep.views.is_empty() {
        let ok = rep.views.iter().filter(|v| v.ok).count();
        let llm = rep
            .views
            .iter()
            .filter(|v| v.ok && v.origin == "llm")
            .count();
        let failed = rep
            .views
            .iter()
            .filter(|v| v.note.is_none() && !v.ok)
            .count();
        let blocked = rep.views.iter().filter(|v| v.note.is_some()).count();
        println!(
            "  Views: {ok} eingespielt (davon {llm} über LLM), {failed} mit Fehler, {blocked} nicht gesendet; LLM-Aufrufe: {}",
            rep.llm_calls
        );
    }
    if !rep.procs.is_empty() {
        let ok = rep.procs.iter().filter(|v| v.ok).count();
        let llm = rep
            .procs
            .iter()
            .filter(|v| v.ok && v.origin == "llm")
            .count();
        let failed = rep
            .procs
            .iter()
            .filter(|v| v.note.is_none() && !v.ok)
            .count();
        let blocked = rep.procs.iter().filter(|v| v.note.is_some()).count();
        let secs: f64 = rep.procs.iter().map(|v| v.llm_secs).sum();
        println!(
            "  Procedures: {ok} eingespielt (davon {llm} über LLM), {failed} mit Fehler, {blocked} nicht gesendet; LLM-Zeit {secs:.0} s"
        );
    }
}

fn print_summary(tr: &maigrate_core::Translation) {
    println!("{}: {} Dateien", tr.source, tr.files);
    for (k, v) in &tr.encodings {
        println!("  {k}: {v}");
    }
    let c = |s| tr.tables.iter().filter(|t| t.status == s).count();
    println!(
        "Datenbanken: {}, Tabellen: {} (ok {}, Warnung {}, manuell {})",
        tr.databases.len(),
        tr.tables.len(),
        c(Status::Ok),
        c(Status::Warnung),
        c(Status::Manuell)
    );
    if !tr.procs.is_empty() {
        let c = |s| tr.procs.iter().filter(|t| t.status == s).count();
        println!(
            "Procedures: {} (über Regeln {}, LLM nötig {}, Objekt fehlt {})",
            tr.procs.len(),
            c(Status::Ok),
            c(Status::Warnung),
            c(Status::Manuell)
        );
    }
    if !tr.scripts.is_empty() {
        let n: usize = tr.scripts.iter().map(|s| s.batches.len()).sum();
        let ok: usize = tr
            .scripts
            .iter()
            .flat_map(|s| &s.batches)
            .filter(|b| b.llm_reasons.is_empty() && b.missing.is_empty())
            .count();
        println!(
            "Skripte: {} mit {n} Batches (über Regeln {ok})",
            tr.scripts.len()
        );
    }
    if !tr.objects.is_empty() {
        let mut m: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
        for o in &tr.objects {
            let e = m.entry(o.kind.label()).or_default();
            e.0 += 1;
            if o.status == Status::Ok {
                e.1 += 1;
            }
        }
        let k: Vec<String> = m
            .iter()
            .map(|(k, (n, ok))| format!("{k} {n} (über Regeln {ok})"))
            .collect();
        println!("Weitere Objekte: {}", k.join(", "));
    }
    let mut kinds = std::collections::BTreeMap::new();
    for d in &tr.deferred {
        *kinds.entry(d.kind.label()).or_insert(0) += 1;
    }
    if !kinds.is_empty() {
        let k: Vec<String> = kinds.iter().map(|(k, v)| format!("{k} {v}")).collect();
        println!("Noch nicht übersetzt: {}", k.join(", "));
    }
    if tr.tables.is_empty() && tr.views.is_empty() {
        println!("\nACHTUNG: keine Tabelle und keine View gefunden.");
        if tr.files == 0 {
            println!("  Die Quelle enthält keine .sql-Dateien.");
        }
    }
    let no_db = tr
        .messages
        .iter()
        .filter(|m| {
            m.level == maigrate_core::model::Level::Fehler && m.text.contains("Datenbank für")
        })
        .count();
    if no_db > 0 {
        println!(
            "ACHTUNG: {no_db} Objekte ohne Datenbank übersprungen. Im Skript fehlt `USE <datenbank>` \
             oder ein dreiteiliger Name wie [db].[dbo].[tabelle]."
        );
        for m in tr
            .messages
            .iter()
            .filter(|m| {
                m.level == maigrate_core::model::Level::Fehler && m.text.contains("Datenbank für")
            })
            .take(3)
        {
            let loc = m.loc.as_ref().map(|l| l.to_string()).unwrap_or_default();
            println!("  z. B. {loc}: {}", m.text);
        }
    }
    let errors = tr
        .messages
        .iter()
        .filter(|m| m.level == maigrate_core::model::Level::Fehler)
        .count();
    if errors > 0 {
        println!("Fehler beim Lesen: {errors} (siehe bericht.md)");
    }
}
