//! Kommandozeile von maigrate.

use std::path::PathBuf;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use maigrate_core::rules::table::Status;
use maigrate_core::{Config, report, source};

#[derive(Parser)]
#[command(
    name = "maigrate",
    version,
    about = "Migriert MS-SQL-Skripte nach Teradata"
)]
struct Cli {
    /// Konfigurationsdatei; ohne Angabe gelten die Standardregeln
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
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let cfg = match &cli.config {
        Some(p) => Config::load(p)?,
        None => Config::default(),
    };
    match cli.cmd {
        Cmd::Analyse { quelle } => {
            let src = source::open(&quelle)?;
            let tr = maigrate_core::translate(src.as_ref(), &cfg)?;
            print_summary(&tr);
        }
        Cmd::Translate { quelle, out, force } => {
            if out.exists() && out.read_dir()?.next().is_some() {
                if !force {
                    bail!(
                        "Ausgabeordner {} ist nicht leer; --force zum Überschreiben",
                        out.display()
                    );
                }
                std::fs::remove_dir_all(&out)?;
            }
            let src = source::open(&quelle)?;
            let tr = maigrate_core::translate(src.as_ref(), &cfg)?;
            report::write_output(&tr, &out)?;
            print_summary(&tr);
            println!("\nAusgabe: {}", out.display());
        }
    }
    Ok(())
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
