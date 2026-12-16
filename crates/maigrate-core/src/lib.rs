//! maigrate-core: Backend von maigrate.
//!
//! Stufe 1: MS-SQL-Skripte aus Zip oder Verzeichnis lesen, Tabellen parsen
//! und regelbasiert nach Teradata übersetzen. Kein LLM, kein Zugriff auf Teradata.

pub mod config;
pub mod lexer;
pub mod model;
pub mod parse;
pub mod pipeline;
pub mod report;
pub mod rules;
pub mod source;

pub use config::Config;
pub use pipeline::{Translation, translate};
