//! Abläufe für CLI und HTTP-Service: übersetzen, prüfen, einspielen, testen.
//!
//! Jeder Ablauf liest die Quelle, schreibt seine Ergebnisse in einen Ausgabeordner und gibt
//! sie zurück. Wie das Ergebnis gezeigt wird, entscheidet das Frontend.

use std::path::Path;

use anyhow::Result;

use crate::config::Config;
use crate::deploy::{self, DeployOptions, RunReport};
use crate::llm::LlmClient;
use crate::mcp::McpExecutor;
use crate::objtest::{self, TestReport};
use crate::pipeline::Translation;
use crate::progress::Progress;
use crate::{report, source};

/// Quelle lesen (mit Filter aus `[source]`) und nach den Regeln übersetzen.
pub fn translate(quelle: &Path, cfg: &Config) -> Result<Translation> {
    let src = source::open_filtered(quelle, &cfg.source)?;
    let mut tr = crate::pipeline::translate(src.as_ref(), cfg)?;
    tr.auswahl(&cfg.auswahl);
    Ok(tr)
}

/// Ganze Quelle übersetzen (ohne Auswahl), dazu die Lineage der Quelle.
pub fn translate_mit_herkunft(
    quelle: &Path,
    cfg: &Config,
) -> Result<(Translation, crate::herkunft::Herkunft)> {
    let src = source::open_filtered(quelle, &cfg.source)?;
    let tr = crate::pipeline::translate(src.as_ref(), cfg)?;
    let h = crate::herkunft::herkunft(&tr, &src.files()?, &src.ssis()?);
    Ok((tr, h))
}

/// Übersetzen und Ziel-SQL samt Bericht schreiben.
pub fn run_translate(quelle: &Path, cfg: &Config, out: &Path) -> Result<Translation> {
    let tr = translate(quelle, cfg)?;
    report::write_output(&tr, out)?;
    Ok(tr)
}

/// Übersetzen, dann jede Tabelle in der Prüf-Datenbank anlegen und wieder löschen.
/// `on_translated` sieht die Übersetzung, bevor Teradata angesprochen wird.
pub fn run_check(
    quelle: &Path,
    cfg: &Config,
    out: &Path,
    on_translated: &mut dyn FnMut(&Translation),
    progress: &mut dyn Progress,
) -> Result<(Translation, RunReport)> {
    let tr = run_translate(quelle, cfg, out)?;
    on_translated(&tr);
    let mut exec = McpExecutor::connect(&cfg.mcp.url, cfg.mcp.sql_tool())?;
    let rep = deploy::check(&tr, cfg, &mut exec, progress)?;
    report::write_run(&rep, out, "pruefung")?;
    Ok((tr, rep))
}

/// Übersetzen und einspielen; legt danach die eingespielte Fassung der Views und
/// Procedures im Ausgabeordner ab.
pub fn run_deploy(
    quelle: &Path,
    cfg: &Config,
    out: &Path,
    opts: DeployOptions,
    on_translated: &mut dyn FnMut(&Translation),
    progress: &mut dyn Progress,
) -> Result<(Translation, RunReport)> {
    let tr = run_translate(quelle, cfg, out)?;
    on_translated(&tr);
    let mut exec = McpExecutor::connect(&cfg.mcp.url, cfg.mcp.sql_tool())?;
    let mut llm = if cfg.llm.url.is_empty() {
        None
    } else {
        Some(LlmClient::new(&cfg.llm)?)
    };
    let rep = deploy::deploy(&tr, cfg, &mut exec, llm.as_mut(), opts, progress)?;
    report::write_run(&rep, out, "einspielen")?;
    let note = |n: &Option<String>, e: &Option<crate::td::TdError>, ok: bool, attempts: u32| match (
        n, e, ok,
    ) {
        (Some(n), _, _) => Some(format!("NICHT EINGESPIELT: {n}")),
        (None, Some(e), false) => Some(format!("FEHLER nach {attempts} Versuchen: {e}")),
        (None, _, true) if attempts > 1 => Some(format!("eingespielt nach {attempts} Versuchen")),
        _ => None,
    };
    for o in &rep.views {
        if let Some(v) = tr
            .views
            .iter()
            .find(|v| v.database == o.database && v.name == o.name)
        {
            let n = note(&o.note, &o.error, o.ok, o.attempts);
            report::write_view(out, v, &o.sql, &o.origin, n.as_deref())?;
        }
    }
    for o in &rep.procs {
        if let Some(v) = tr
            .procs
            .iter()
            .find(|v| v.database == o.database && v.name == o.name)
        {
            let n = note(&o.note, &o.error, o.ok, o.attempts);
            report::write_proc(out, v, &o.sql, &o.origin, n.as_deref())?;
        }
    }
    Ok((tr, rep))
}

/// Eingespielte Views lesen; `sample`: nur so viele.
pub fn run_test(
    quelle: &Path,
    cfg: &Config,
    out: &Path,
    sample: Option<usize>,
) -> Result<(Translation, TestReport)> {
    let tr = translate(quelle, cfg)?;
    let mut exec = McpExecutor::connect(&cfg.mcp.url, cfg.mcp.sql_tool())?;
    let rep = objtest::test_views(&tr, &mut exec, sample)?;
    objtest::write(&rep, out)?;
    Ok((tr, rep))
}
