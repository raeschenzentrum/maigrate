//! Wo Todos und Wissen liegen: je ein Ordner für die Anwendung und für jedes Projekt.
//!
//! Die Dateien sind Markdown und bleiben die Quelle; man kann sie auch im Editor oder in
//! Obsidian bearbeiten. Ohne eigene Angabe gilt für die Anwendung `[server] todos` und
//! `wissen`, für ein Projekt `todos/` und `wissen/` in seinem Ordner bei den lokalen Regeln.
//! Andere Pfade setzt die Oberfläche unter «Einstellungen»; sie stehen in
//! `<jobs_dir>/pfade.json`.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Art {
    Todos,
    Wissen,
}

impl Art {
    pub fn lies(s: &str) -> Result<Self> {
        match s {
            "todos" => Ok(Art::Todos),
            "wissen" => Ok(Art::Wissen),
            _ => bail!("Ablage {s} unbekannt"),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Art::Todos => "todos",
            Art::Wissen => "wissen",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
struct Eigene {
    todos: String,
    wissen: String,
}

/// Eigene Pfade je Bereich; der leere Name ist die Anwendung.
type Liste = BTreeMap<String, Eigene>;

pub struct Pfade {
    datei: PathBuf,
    liste: Mutex<Liste>,
}

impl Pfade {
    pub fn laden(jobs_dir: &Path) -> Result<Self> {
        let datei = jobs_dir.join("pfade.json");
        let liste = if datei.exists() {
            let t = std::fs::read_to_string(&datei)?;
            serde_json::from_str(&t).with_context(|| format!("{} ungültig", datei.display()))?
        } else {
            Liste::new()
        };
        Ok(Self {
            datei,
            liste: Mutex::new(liste),
        })
    }

    fn eigen(&self, bereich: &str, art: Art) -> Option<String> {
        let l = self.liste.lock().unwrap();
        let e = l.get(bereich)?;
        let p = match art {
            Art::Todos => &e.todos,
            Art::Wissen => &e.wissen,
        };
        (!p.is_empty()).then(|| p.clone())
    }

    fn setze(&self, bereich: &str, art: Art, pfad: &str) -> Result<()> {
        let mut l = self.liste.lock().unwrap();
        let mut neu = l.clone();
        let e = neu.entry(bereich.to_owned()).or_default();
        match art {
            Art::Todos => e.todos = pfad.to_owned(),
            Art::Wissen => e.wissen = pfad.to_owned(),
        }
        let tmp = self.datei.with_extension("json.neu");
        std::fs::write(&tmp, serde_json::to_string_pretty(&neu)?)?;
        std::fs::rename(&tmp, &self.datei)?;
        *l = neu;
        Ok(())
    }
}

/// Bereiche mit Namen: die Anwendung (leere Kennung), dann die Projekte.
pub fn bereiche(sh: &crate::Shared) -> Vec<(String, String, bool)> {
    let mut v = vec![(String::new(), "mAIgrate".to_owned(), false)];
    let mut p = sh.projekte.alle();
    p.sort_by_key(|p| p.name.to_lowercase());
    v.extend(p.into_iter().map(|p| (p.id, p.name, p.archiviert)));
    v
}

pub fn standard(sh: &crate::Shared, bereich: &str, art: Art) -> PathBuf {
    if !bereich.is_empty() {
        return sh.ordner(bereich).join(art.name());
    }
    PathBuf::from(match art {
        Art::Todos => &sh.cfg.server.todos,
        Art::Wissen => &sh.cfg.server.wissen,
    })
}

pub fn ordner(sh: &crate::Shared, bereich: &str, art: Art) -> PathBuf {
    sh.pfade
        .eigen(bereich, art)
        .map_or_else(|| standard(sh, bereich, art), PathBuf::from)
}

/// Absoluter Pfad ohne `.`; auch für Ordner, die es noch nicht gibt.
fn voll(p: &Path) -> PathBuf {
    std::fs::canonicalize(p)
        .or_else(|_| std::path::absolute(p))
        .unwrap_or_else(|_| p.to_owned())
}

/// Alle Pfade für die Einstellungen.
pub fn ansicht(sh: &crate::Shared) -> Value {
    let l: Vec<Value> = bereiche(sh)
        .into_iter()
        .map(|(id, name, archiviert)| {
            let x = |art: Art| {
                let p = ordner(sh, &id, art);
                json!({
                    "pfad": voll(&p).display().to_string(),
                    "standard": voll(&standard(sh, &id, art)).display().to_string(),
                    "dateien": maigrate_core::wissen::dateien(&p).len(),
                    "vorhanden": p.is_dir(),
                })
            };
            json!({"id": id, "name": name, "archiviert": archiviert,
                   "todos": x(Art::Todos), "wissen": x(Art::Wissen)})
        })
        .collect();
    json!({"bereiche": l, "nur_lesen": sh.cfg.server.wissen_lesen})
}

/// Pfad eines Bereichs ändern. `verschieben`: Dateien aus dem bisherigen Ordner mitnehmen.
/// Leerer Pfad: zurück zum Standard. Gibt die Anzahl verschobener Dateien zurück.
pub fn aendern(
    sh: &crate::Shared,
    bereich: &str,
    art: Art,
    pfad: &str,
    verschieben: bool,
) -> Result<usize> {
    if !bereiche(sh).iter().any(|b| b.0 == bereich) {
        bail!("Projekt {bereich} gibt es nicht");
    }
    let pfad = pfad.trim();
    let neu = if pfad.is_empty() {
        standard(sh, bereich, art)
    } else {
        PathBuf::from(pfad)
    };
    if !pfad.is_empty()
        && (!neu.is_absolute() || neu.components().any(|c| c == Component::ParentDir))
    {
        bail!("Bitte den vollen Pfad angeben, zum Beispiel /mnt/ablage/todos");
    }
    let alt = voll(&ordner(sh, bereich, art));
    // Das Dateisystem eines Containers kennt nur eingebundene Ordner. Einen fehlenden
    // Überordner legt mAIgrate darum nicht an: die Dateien wären beim nächsten Start weg.
    if !neu.is_dir() && !pfad.is_empty() && !neu.parent().is_some_and(Path::is_dir) {
        bail!(
            "Den Ordner {} sieht der Dienst nicht. Läuft er im Container, muss der Ordner in maigrate.local.toml unter [server] ordner stehen; danach deploy/dienst.sh ausführen.",
            neu.parent().unwrap_or(&neu).display()
        );
    }
    let ziel = voll(&neu);
    if ziel == alt {
        bail!("Das ist schon der heutige Ordner");
    }
    for (id, name, _) in bereiche(sh) {
        for a in [Art::Todos, Art::Wissen] {
            if id == bereich && a == art {
                continue;
            }
            let p = voll(&ordner(sh, &id, a));
            if p.starts_with(&ziel) || ziel.starts_with(&p) {
                bail!(
                    "{} überschneidet sich mit dem Ordner für {} von «{name}»: {}",
                    ziel.display(),
                    if a == Art::Todos { "Todos" } else { "Wissen" },
                    p.display()
                );
            }
        }
    }
    let frisch = !neu.exists();
    std::fs::create_dir_all(&neu).with_context(|| format!("Ordner {} anlegen", neu.display()))?;
    schreibbar(&neu)?;
    let n = if verschieben && alt.is_dir() {
        match verschiebe(&alt, &voll(&neu)) {
            Ok(n) => n,
            Err(e) => {
                if frisch {
                    let _ = std::fs::remove_dir(&neu);
                }
                return Err(e);
            }
        }
    } else {
        0
    };
    let wert = if pfad.is_empty() {
        String::new()
    } else {
        voll(&neu).display().to_string()
    };
    sh.pfade.setze(bereich, art, &wert)?;
    Ok(n)
}

fn schreibbar(d: &Path) -> Result<()> {
    let p = d.join(".maigrate-schreibtest");
    std::fs::write(&p, b"")
        .and_then(|_| std::fs::remove_file(&p))
        .with_context(|| format!("In {} darf der Dienst nicht schreiben", d.display()))
}

/// Alle Dateien eines Ordners (auch Bilder), relativ. Verweise (Symlinks) sind ein Fehler.
fn alles(d: &Path, vor: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for e in std::fs::read_dir(d)? {
        let e = e?;
        let art = e.file_type()?;
        let rel = vor.join(e.file_name());
        if art.is_symlink() {
            bail!(
                "{} ist ein Verweis (Symlink). Bitte zuerst von Hand klären.",
                e.path().display()
            );
        }
        if art.is_dir() {
            if e.file_name() == ".git" {
                bail!("{} ist ein eigenes Git-Repository", d.display());
            }
            alles(&e.path(), &rel, out)?;
        } else {
            out.push(rel);
        }
    }
    Ok(())
}

/// Dateien verschieben: zuerst alles kopieren, dann erst im alten Ordner löschen. Bricht das
/// Kopieren ab, bleibt der alte Ordner ganz. Überschrieben wird nie etwas.
pub fn verschiebe(alt: &Path, neu: &Path) -> Result<usize> {
    if neu.starts_with(alt) || alt.starts_with(neu) {
        bail!("Der neue Ordner darf nicht im alten liegen und umgekehrt");
    }
    let mut l = Vec::new();
    alles(alt, Path::new(""), &mut l)?;
    let doppelt: Vec<String> = l
        .iter()
        .filter(|r| neu.join(r).exists())
        .map(|r| r.display().to_string())
        .collect();
    if !doppelt.is_empty() {
        bail!(
            "Nichts verschoben: Im neuen Ordner gibt es schon {}",
            doppelt[..doppelt.len().min(5)].join(", ")
        );
    }
    let mut fertig: Vec<PathBuf> = Vec::new();
    let kopiert = l.iter().try_for_each(|r| -> Result<()> {
        let (von, nach) = (alt.join(r), neu.join(r));
        if let Some(d) = nach.parent() {
            std::fs::create_dir_all(d)?;
        }
        fertig.push(nach.clone());
        std::fs::copy(&von, &nach).with_context(|| format!("{} kopieren", von.display()))?;
        if std::fs::read(&von)? != std::fs::read(&nach)? {
            bail!("{} kam nicht richtig an", nach.display());
        }
        Ok(())
    });
    if let Err(e) = kopiert {
        for f in fertig {
            let _ = std::fs::remove_file(f);
        }
        return Err(e.context("Nichts verschoben"));
    }
    for r in &l {
        std::fs::remove_file(alt.join(r))
            .with_context(|| format!("{} löschen", alt.join(r).display()))?;
    }
    // Leere Unterordner wegräumen, tiefste zuerst; nicht leere bleiben
    let mut ordner: Vec<PathBuf> = l
        .iter()
        .flat_map(|r| {
            r.ancestors()
                .skip(1)
                .map(Path::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    ordner.sort_by_key(|o| std::cmp::Reverse(o.components().count()));
    ordner.dedup();
    for o in ordner {
        let _ = std::fs::remove_dir(alt.join(o));
    }
    Ok(l.len())
}

/// Markdown-Datei in einem Ordner: nur relative Namen, nichts Verstecktes, nichts ausserhalb.
pub fn md_pfad(ordner: &Path, rel: &str) -> Result<PathBuf> {
    let p = Path::new(rel);
    let gut = !rel.is_empty()
        && !rel.contains(['\\', '\0'])
        && rel.to_lowercase().ends_with(".md")
        && p.components()
            .all(|c| matches!(c, Component::Normal(n) if !n.to_string_lossy().starts_with('.')));
    if !gut {
        bail!("Ungültiger Name: {rel}");
    }
    let voll = ordner.join(p);
    // Der tiefste vorhandene Ordner muss im Bereich liegen (Symlinks)
    if let (Ok(w), Some(d)) = (
        std::fs::canonicalize(ordner),
        voll.ancestors().find(|a| a.exists()),
    ) {
        let d = std::fs::canonicalize(d)?;
        if !d.starts_with(&w) {
            bail!("Ungültiger Name: {rel}");
        }
    }
    Ok(voll)
}

/// Prüfsumme eines Textes, gegen gleichzeitiges Bearbeiten.
pub fn version(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

static SCHREIBEN: Mutex<()> = Mutex::new(());

/// Text schreiben. `bisher`: Prüfsumme der geladenen Fassung; leer heisst neue Datei.
pub fn schreibe(datei: &Path, text: &str, bisher: &str) -> Result<()> {
    if text.len() > 2_000_000 {
        bail!("Text zu lang (höchstens 2 MB)");
    }
    let _g = SCHREIBEN.lock().unwrap();
    match std::fs::read(datei) {
        Ok(_) if bisher.is_empty() => bail!("Diese Datei gibt es schon"),
        Ok(b) if version(&String::from_utf8_lossy(&b)) != bisher => {
            bail!("Die Datei wurde inzwischen geändert. Bitte neu laden.")
        }
        Err(_) if !bisher.is_empty() => bail!("Die Datei gibt es nicht mehr. Bitte neu laden."),
        _ => {}
    }
    if let Some(d) = datei.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = datei.with_extension("md.neu");
    std::fs::write(&tmp, text).with_context(|| format!("{} schreiben", datei.display()))?;
    std::fs::rename(&tmp, datei).with_context(|| format!("{} schreiben", datei.display()))
}

/// Dateiname aus einem Titel: Kleinbuchstaben, Ziffern, `-`.
pub fn kurzname(t: &str) -> String {
    let mut s = String::new();
    for c in t.to_lowercase().chars() {
        match c {
            'ä' => s.push_str("ae"),
            'ö' => s.push_str("oe"),
            'ü' => s.push_str("ue"),
            'ß' => s.push_str("ss"),
            c if c.is_ascii_alphanumeric() => s.push(c),
            _ if !s.is_empty() && !s.ends_with('-') => s.push('-'),
            _ => {}
        }
    }
    let mut k: String = s.chars().take(60).collect();
    if s.len() > 60
        && let Some(i) = k.rfind('-')
    {
        k.truncate(i);
    }
    k.trim_matches('-').to_owned()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn temp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("maigrate-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn verschiebt_alles_oder_nichts() {
        let d = temp("ablage");
        let (a, b) = (d.join("a"), d.join("b"));
        std::fs::create_dir_all(a.join("x/y")).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(a.join("1.md"), "eins").unwrap();
        std::fs::write(a.join("x/y/2.png"), "zwei").unwrap();
        std::fs::write(b.join("1.md"), "da").unwrap();
        let e = verschiebe(&a, &b).unwrap_err().to_string();
        assert!(e.contains("1.md"), "{e}");
        assert!(a.join("x/y/2.png").exists() && !b.join("x").exists());
        std::fs::remove_file(b.join("1.md")).unwrap();
        assert_eq!(verschiebe(&a, &b).unwrap(), 2);
        assert_eq!(
            std::fs::read_to_string(b.join("x/y/2.png")).unwrap(),
            "zwei"
        );
        assert!(!a.join("x").exists());
        assert!(verschiebe(&b, &b.join("c")).is_err());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn nur_im_ordner_und_keine_verlorenen_aenderungen() {
        let d = temp("md");
        for x in [
            "../a.md",
            "/etc/a.md",
            ".x/a.md",
            "a.txt",
            "",
            "a/../../b.md",
        ] {
            assert!(md_pfad(&d, x).is_err(), "{x}");
        }
        let o = temp("md-aussen");
        std::os::unix::fs::symlink(&o, d.join("link")).unwrap();
        assert!(md_pfad(&d, "link/a.md").is_err());
        let p = md_pfad(&d, "neu/a.md").unwrap();
        schreibe(&p, "eins", "").unwrap();
        assert!(schreibe(&p, "zwei", "").is_err());
        assert!(schreibe(&p, "zwei", "falsch").is_err());
        schreibe(&p, "zwei", &version("eins")).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "zwei");
        assert_eq!(kurzname("Über «Größe»: 5 %!"), "ueber-groesse-5");
        std::fs::remove_dir_all(d).unwrap();
        std::fs::remove_dir_all(o).unwrap();
    }
}
