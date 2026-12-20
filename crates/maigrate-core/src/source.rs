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
    /// Liest die Dateien, deren Pfad `art` durchlässt, sortiert nach Pfad.
    fn lies(&self, art: fn(&str) -> bool) -> Result<Vec<SourceFile>>;
    /// Liefert alle `.sql`-Dateien, sortiert nach Pfad.
    fn files(&self) -> Result<Vec<SourceFile>> {
        self.lies(is_sql)
    }
    /// SSIS-Pakete und ihre Verbindungen, nur für die Lineage.
    fn ssis(&self) -> Result<Vec<SourceFile>> {
        self.lies(is_ssis)
    }
    /// Kurze Beschreibung für den Bericht.
    fn describe(&self) -> String;
    /// Nur die Pfade der `.sql`-Dateien, ohne Inhalt (für Übersichten).
    fn paths(&self) -> Result<Vec<String>> {
        Ok(self.files()?.into_iter().map(|f| f.path).collect())
    }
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

/// Liest nur die Dateien, die der Filter durchlässt.
pub struct Filtered {
    pub inner: Box<dyn Source>,
    pub filter: crate::config::SourceFilter,
}

impl Source for Filtered {
    fn lies(&self, art: fn(&str) -> bool) -> Result<Vec<SourceFile>> {
        let mut all = self.inner.lies(art)?;
        all.retain(|x| keep(&self.filter, &x.path));
        Ok(all)
    }

    fn files(&self) -> Result<Vec<SourceFile>> {
        let f = &self.filter;
        let all = self.inner.files()?;
        let n = all.len();
        let out: Vec<SourceFile> = all.into_iter().filter(|x| keep(f, &x.path)).collect();
        if out.is_empty() && n > 0 {
            bail!("Filter lässt keine der {n} Dateien durch (include/exclude prüfen)");
        }
        Ok(out)
    }

    fn describe(&self) -> String {
        let f = &self.filter;
        let mut s = self.inner.describe();
        if !f.include.is_empty() {
            s.push_str(&format!(", nur {}", f.include.join(", ")));
        }
        if !f.exclude.is_empty() {
            s.push_str(&format!(", ohne {}", f.exclude.join(", ")));
        }
        s
    }
}

/// Quelle mit Filter; ohne Muster die Quelle selbst. Dazu die Nachlieferung (`zusatz`).
pub fn open_filtered(path: &Path, filter: &crate::config::SourceFilter) -> Result<Box<dyn Source>> {
    let inner = open(path)?;
    let main: Box<dyn Source> = if filter.include.is_empty() && filter.exclude.is_empty() {
        inner
    } else {
        Box::new(Filtered {
            inner,
            filter: filter.clone(),
        })
    };
    if filter.zusatz.is_empty() {
        return Ok(main);
    }
    let mut extra = Vec::new();
    for z in &filter.zusatz {
        let p = Path::new(z);
        let name = p
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "zusatz".into());
        extra.push((name, open(p).with_context(|| format!("Nachlieferung {z}"))?));
    }
    Ok(Box::new(WithExtra { main, extra }))
}

/// Quelle mit Nachlieferung: Dateien der Zusätze unter `zusatz/<name>/`.
pub struct WithExtra {
    pub main: Box<dyn Source>,
    pub extra: Vec<(String, Box<dyn Source>)>,
}

impl Source for WithExtra {
    fn lies(&self, art: fn(&str) -> bool) -> Result<Vec<SourceFile>> {
        let mut out = self.main.lies(art)?;
        self.dazu(&mut out, art)?;
        Ok(out)
    }

    fn files(&self) -> Result<Vec<SourceFile>> {
        let mut out = self.main.files()?;
        self.dazu(&mut out, is_sql)?;
        Ok(out)
    }

    fn describe(&self) -> String {
        let names: Vec<String> = self.extra.iter().map(|(_, s)| s.describe()).collect();
        format!(
            "{}, Nachlieferung: {}",
            self.main.describe(),
            names.join(", ")
        )
    }
}

impl WithExtra {
    fn dazu(&self, out: &mut Vec<SourceFile>, art: fn(&str) -> bool) -> Result<()> {
        for (name, s) in &self.extra {
            out.extend(s.lies(art)?.into_iter().map(|mut f| {
                f.path = format!("zusatz/{name}/{}", f.path);
                f
            }));
        }
        Ok(())
    }
}

/// Datei lesen? `include` leer oder ein Muster passt, und kein `exclude` passt.
pub fn keep(f: &crate::config::SourceFilter, path: &str) -> bool {
    (f.include.is_empty() || f.include.iter().any(|p| matches(p, path)))
        && !f.exclude.iter().any(|p| matches(p, path))
}

/// Muster gegen Pfad, ohne Rücksicht auf Gross/klein.
fn matches(pattern: &str, path: &str) -> bool {
    let p = pattern
        .trim()
        .trim_matches('/')
        .to_lowercase()
        .replace('\\', "/");
    let s = path.to_lowercase();
    if !p.contains('*') && !p.contains('?') {
        return s == p || s.starts_with(&format!("{p}/"));
    }
    // `ordner/*`: nur Dateien direkt im Ordner, nicht in Unterordnern
    if p.ends_with("/*") && !p.ends_with("**/*") {
        return glob(p.as_bytes(), s.as_bytes());
    }
    // Muster passt auf den ganzen Pfad oder auf einen Ordner darüber
    glob(p.as_bytes(), s.as_bytes())
        || s.match_indices('/')
            .any(|(i, _)| glob(p.as_bytes(), &s.as_bytes()[..i]))
}

fn glob(p: &[u8], s: &[u8]) -> bool {
    match p.first() {
        None => s.is_empty(),
        Some(b'*') if p.get(1) == Some(&b'*') => {
            let rest = &p[2..];
            let rest = rest.strip_prefix(b"/").unwrap_or(rest);
            (0..=s.len()).any(|i| glob(rest, &s[i..]))
        }
        Some(b'*') => {
            let mut i = 0;
            loop {
                if glob(&p[1..], &s[i..]) {
                    return true;
                }
                if i >= s.len() || s[i] == b'/' {
                    return false;
                }
                i += 1;
            }
        }
        Some(b'?') => !s.is_empty() && s[0] != b'/' && glob(&p[1..], &s[1..]),
        Some(c) => s.first() == Some(c) && glob(&p[1..], &s[1..]),
    }
}

fn is_sql(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".sql")
}

fn is_ssis(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.ends_with(".dtsx") || n.ends_with(".conmgr")
}

/// Verzeichnis, rekursiv gelesen.
pub struct DirSource {
    pub root: PathBuf,
}

impl Source for DirSource {
    fn lies(&self, art: fn(&str) -> bool) -> Result<Vec<SourceFile>> {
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
            if !art(&rel) {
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
    fn paths(&self) -> Result<Vec<String>> {
        let f = fs::File::open(&self.path)
            .with_context(|| format!("Zip öffnen: {}", self.path.display()))?;
        let mut zip = zip::ZipArchive::new(f).context("Zip lesen")?;
        let mut out = Vec::new();
        for i in 0..zip.len() {
            let e = zip.by_index_raw(i)?;
            let n = String::from_utf8_lossy(e.name_raw()).into_owned();
            if !e.is_dir() && is_sql(&n) {
                out.push(n);
            }
        }
        out.sort();
        Ok(out)
    }

    fn lies(&self, art: fn(&str) -> bool) -> Result<Vec<SourceFile>> {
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
            if !art(&name) {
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
    fn filter_muster() {
        let f = crate::config::SourceFilter {
            include: vec!["1-Einzelobjekte/DB1".into(), "**/proc_*.sql".into()],
            exclude: vec!["*/DB1/Alt/*".into()],
            ..Default::default()
        };
        assert!(keep(&f, "1-Einzelobjekte/DB1/T.sql"));
        assert!(keep(&f, "1-einzelobjekte/db1/Sub/T.sql"));
        assert!(!keep(&f, "1-Einzelobjekte/DB10/T.sql"));
        assert!(keep(&f, "x/y/proc_a.sql"));
        assert!(!keep(&f, "x/y/proc_a.txt"));
        assert!(!keep(&f, "1-Einzelobjekte/DB1/Alt/T.sql"));
        let g = crate::config::SourceFilter {
            include: vec![],
            exclude: vec!["3-Ladeprozesse".into(), "*.bak.sql".into()],
            ..Default::default()
        };
        assert!(keep(&g, "1-Einzelobjekte/DB1/T.sql"));
        assert!(!keep(&g, "3-Ladeprozesse/a/b.sql"));
        assert!(!keep(&g, "x.bak.sql"));
        assert!(keep(&g, "a/x.bak.sql"));
        let h = crate::config::SourceFilter {
            include: vec![],
            exclude: vec!["**/3-Ladeprozesse".into()],
            ..Default::default()
        };
        assert!(!keep(&h, "root/3-Ladeprozesse/a/b.sql"));
        assert!(keep(&h, "root/1-Einzelobjekte/a/b.sql"));
        // `ordner/*`: nur Dateien direkt im Ordner (Ordnerbaum, F11)
        let d = crate::config::SourceFilter {
            include: vec![],
            exclude: vec![
                "root/1-Einzelobjekte/*".into(),
                "root/1-Einzelobjekte/DB2".into(),
            ],
            ..Default::default()
        };
        assert!(!keep(&d, "root/1-Einzelobjekte/liesmich.sql"));
        assert!(keep(&d, "root/1-Einzelobjekte/DB1/T.sql"));
        assert!(!keep(&d, "root/1-Einzelobjekte/DB2/T.sql"));
    }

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
