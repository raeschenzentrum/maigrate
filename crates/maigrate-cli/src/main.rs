//! Kommandozeile von maigrate.

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use maigrate_core::mcp::McpExecutor;
use maigrate_core::rules::table::Status;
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
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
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
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let defaults = [Path::new("maigrate.toml"), Path::new("maigrate.local.toml")];
    let cfg = match &cli.config {
        Some(p) => Config::load_layered(&[p.as_path()], &defaults)?,
        None => Config::load_layered(&[], &defaults)?,
    };
    match cli.cmd {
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
            let rep = deploy::check(&tr, &cfg, &mut exec)?;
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
        } => {
            prepare_out(&out, force)?;
            let tr = translate(&quelle, &cfg)?;
            report::write_output(&tr, &out)?;
            print_summary(&tr);
            let mut exec = McpExecutor::connect(&cfg.mcp.url, cfg.mcp.sql_tool())?;
            let rep = deploy::deploy(&tr, &cfg, &mut exec, replace, dry_run)?;
            report::write_run(&rep, &out, "einspielen")?;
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
    let src = source::open(quelle)?;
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
    let mut kinds = std::collections::BTreeMap::new();
    for d in &tr.deferred {
        *kinds.entry(d.kind.label()).or_insert(0) += 1;
    }
    if !kinds.is_empty() {
        let k: Vec<String> = kinds.iter().map(|(k, v)| format!("{k} {v}")).collect();
        println!("Noch nicht übersetzt: {}", k.join(", "));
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
