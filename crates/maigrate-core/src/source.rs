//! Quellen: Zip-Datei oder Verzeichnis mit MS-SQL-Skripten.
//!
//! Später kommen Git und eine MS-SQL-Datenbank als weitere Umsetzungen von [`Source`] dazu.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// Eine gelesene Skript-Datei.
#[derive(Debug, Clone)]
pub struct SourceFile {
    /// Pfad innerhalb der Quelle, mit `/` getrennt.
    pub path: String,
    /// Inhalt als Text.
    pub text: String,
    /// Erkanntes Encoding, z. B. `UTF-8`, `UTF-16LE`, `windows-1252`.
    pub encoding: &'static str,
}

/// Eine Quelle für MS-SQL-Skripte.
pub trait Source {
    /// Liefert alle `.sql`-Dateien, sortiert nach Pfad.
    fn files(&self) -> Result<Vec<SourceFile>>;
    /// Kurze Beschreibung für den Bericht.
    fn describe(&self) -> String;
}

/// Wählt die passende Quelle für einen Pfad: Zip-Datei oder Verzeichnis.
pub fn open(path: &Path) -> Result<Box<dyn Source>> {
    if path.is_dir() {
        Ok(Box::new(DirSource {
            root: path.to_path_buf(),
        }))
    } else if path.is_file() {
        let is_zip = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
        if !is_zip {
            bail!(
                "Quelle ist weder Verzeichnis noch Zip-Datei: {}",
                path.display()
            );
        }
        Ok(Box::new(ZipSource {
            path: path.to_path_buf(),
        }))
    } else {
        bail!("Quelle nicht gefunden: {}", path.display());
    }
}

fn is_sql(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".sql")
}

/// Verzeichnis, rekursiv gelesen.
pub struct DirSource {
    pub root: PathBuf,
}

impl Source for DirSource {
    fn files(&self) -> Result<Vec<SourceFile>> {
        let mut paths = Vec::new();
        walk(&self.root, &mut paths)?;
        let mut out = Vec::new();
        for p in paths {
            let rel = p
                .strip_prefix(&self.root)
                .unwrap_or(&p)
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            if !is_sql(&rel) {
                continue;
            }
            let bytes = fs::read(&p).with_context(|| format!("Datei lesen: {}", p.display()))?;
            let (text, encoding) = decode(&bytes);
            out.push(SourceFile {
                path: rel,
                text,
                encoding,
            });
        }
        out.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(out)
    }

    fn describe(&self) -> String {
        format!("Verzeichnis {}", self.root.display())
    }
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in
        fs::read_dir(dir).with_context(|| format!("Verzeichnis lesen: {}", dir.display()))?
    {
        let p = entry?.path();
        if p.is_dir() {
            walk(&p, out)?;
        } else {
            out.push(p);
        }
    }
    Ok(())
}

/// Zip-Datei.
pub struct ZipSource {
    pub path: PathBuf,
}

impl Source for ZipSource {
    fn files(&self) -> Result<Vec<SourceFile>> {
        let f = fs::File::open(&self.path)
            .with_context(|| format!("Zip öffnen: {}", self.path.display()))?;
        let mut zip = zip::ZipArchive::new(f).context("Zip lesen")?;
        let mut out = Vec::new();
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i)?;
            if entry.is_dir() {
                continue;
            }
            let name = String::from_utf8_lossy(entry.name_raw()).into_owned();
            if !is_sql(&name) {
                continue;
            }
            let mut bytes = Vec::new();
            entry
                .read_to_end(&mut bytes)
                .with_context(|| format!("Zip-Eintrag lesen: {name}"))?;
            let (text, encoding) = decode(&bytes);
            out.push(SourceFile {
                path: name,
                text,
                encoding,
            });
        }
        out.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(out)
    }

    fn describe(&self) -> String {
        format!("Zip {}", self.path.display())
    }
}

/// Erkennt das Encoding und liefert den Text.
///
/// Reihenfolge: BOM (UTF-8, UTF-16), dann gültiges UTF-8, sonst Windows-1252.
/// Windows-1252 statt Latin-1, weil MS-SQL-Werkzeuge so exportieren und es Latin-1 abdeckt.
pub fn decode(bytes: &[u8]) -> (String, &'static str) {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return (String::from_utf8_lossy(rest).into_owned(), "UTF-8 (BOM)");
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let (t, _) = encoding_rs::UTF_16LE.decode_with_bom_removal(bytes);
        return (t.into_owned(), "UTF-16LE");
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let (t, _) = encoding_rs::UTF_16BE.decode_with_bom_removal(bytes);
        return (t.into_owned(), "UTF-16BE");
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => (s.to_owned(), "UTF-8"),
        Err(_) => {
            let (t, _, _) = encoding_rs::WINDOWS_1252.decode(bytes);
            (t.into_owned(), "windows-1252")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erkennt_encodings() {
        assert_eq!(decode("Grüsse".as_bytes()), ("Grüsse".into(), "UTF-8"));
        assert_eq!(decode(b"Gr\xfcsse"), ("Grüsse".into(), "windows-1252"));
        assert_eq!(decode(b"\xEF\xBB\xBFab").1, "UTF-8 (BOM)");
        assert_eq!(
            decode(&[0xFF, 0xFE, b'a', 0, b'b', 0]),
            ("ab".into(), "UTF-16LE")
        );
    }
}
