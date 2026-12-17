//! Golden Tests: Eingabe in `tests/golden/<fall>/input`, erwartetes Ziel-SQL in `expected`.
//!
//! Bei Abweichung schreibt der Test das Ergebnis nach `tests/golden/<fall>/actual`.
//! Ist das Ergebnis richtig, `actual` nach `expected` kopieren.

use std::fs;
use std::path::{Path, PathBuf};

use maigrate_core::{Config, report, source};

fn sql_files(root: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "sql") {
                let rel = p
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, fs::read_to_string(&p).unwrap()));
            }
        }
    }
    out.sort();
    out
}

fn run_case(name: &str) {
    let case: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "golden", name]
        .iter()
        .collect();
    let src = source::open(&case.join("input")).unwrap();
    let tr = maigrate_core::translate(src.as_ref(), &Config::default()).unwrap();
    let actual = case.join("actual");
    let _ = fs::remove_dir_all(&actual);
    report::write_output(&tr, &actual).unwrap();

    let got = sql_files(&actual.join("sql"));
    let want = sql_files(&case.join("expected"));
    assert_eq!(
        got,
        want,
        "Abweichung in {name}; Ergebnis liegt in {}",
        actual.display()
    );
    fs::remove_dir_all(&actual).unwrap();
}

#[test]
fn basis() {
    run_case("basis");
}

#[test]
fn objekte() {
    run_case("objekte");
}

#[test]
fn skripte() {
    run_case("skripte");
}
