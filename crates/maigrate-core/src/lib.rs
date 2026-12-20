//! maigrate-core: Backend von maigrate.
//!
//! Stufe 1: MS-SQL-Skripte aus Zip oder Verzeichnis lesen, Tabellen parsen
//! und regelbasiert nach Teradata übersetzen.
//! Stufe 2: Ziel-SQL über den Teradata-MCP-Server prüfen und einspielen.

pub mod aufgabe;
pub mod beschreibung;
pub mod config;
pub mod deploy;
pub mod deploy_proc;
pub mod herkunft;
pub mod lexer;
pub mod lineage;
pub mod lint;
pub mod llm;
pub mod mcp;
pub mod missing;
pub mod model;
pub mod objtest;
pub mod parse;
pub mod pipeline;
pub mod progress;
pub mod report;
pub mod review;
pub mod rules;
pub mod runner;
pub mod source;
pub mod ssis;
pub mod td;
pub mod wissen;

pub use config::Config;
pub use pipeline::{Translation, translate};
