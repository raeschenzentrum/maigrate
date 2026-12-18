//! Fehlende Objekte (U9, U16): welche Objekte fehlen im Export, und was würde frei,
//! wenn eines nachgeliefert oder ersetzt wird?
//!
//! Ein Objekt ist blockiert, wenn ihm selbst ein Objekt fehlt oder wenn es eine View,
//! Procedure oder Function nutzt, die blockiert ist. «Würde freigeben» zählt die Objekte,
//! denen nur dieses eine fehlende Objekt im Weg steht. Damit lässt sich die Nachlieferung
//! nach Wirkung ordnen.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;

use serde::Serialize;

use crate::pipeline::Translation;

#[derive(Debug, Clone, Serialize)]
pub struct MissingItem {
    /// Name in der Quelle, `DB.schema.NAME`.
    pub name: String,
    /// `Function`, `Procedure` oder `Tabelle/View`.
    pub art: String,
    /// Die Datenbank des Objekts ist im Export (sonst fehlt die ganze Datenbank).
    pub db_im_export: bool,
    /// Objekte, die es direkt nutzen.
    pub direkt: usize,
    /// Objekte, die es direkt oder über andere Objekte brauchen.
    pub gesamt: usize,
    /// Objekte, die frei würden, wenn nur dieses Objekt kommt.
    pub frei: usize,
    /// Einige Nutzer als Beispiel.
    pub nutzer: Vec<String>,
}

struct Node {
    label: String,
    direct: BTreeSet<String>,
    refs: Vec<String>,
    source: String,
}

fn up(s: &str) -> String {
    s.to_uppercase()
}

/// Fehlende Objekte mit Wirkung, wichtigste zuerst.
pub fn analyse(tr: &Translation) -> Vec<MissingItem> {
    let mut nodes: Vec<Node> = Vec::new();
    let key = |d: &str, n: &str| format!("{}.{}", up(d), up(n));
    for v in &tr.views {
        nodes.push(Node {
            label: key(&v.database, &v.name),
            direct: v.missing.iter().cloned().collect(),
            refs: v
                .view_refs
                .iter()
                .chain(&v.func_refs)
                .map(|(d, n)| key(d, n))
                .collect(),
            source: v.source_sql.clone(),
        });
    }
    for p in &tr.procs {
        nodes.push(Node {
            label: key(&p.database, &p.name),
            direct: p.missing.iter().cloned().collect(),
            refs: p
                .view_refs
                .iter()
                .chain(&p.proc_refs)
                .chain(&p.func_refs)
                .map(|(d, n)| key(d, n))
                .collect(),
            source: p.source_sql.clone(),
        });
    }
    for o in &tr.objects {
        nodes.push(Node {
            label: key(&o.database, &o.name),
            direct: o.missing.iter().cloned().collect(),
            refs: o
                .view_refs
                .iter()
                .chain(&o.func_refs)
                .map(|(d, n)| key(d, n))
                .collect(),
            source: String::new(),
        });
    }
    for s in &tr.scripts {
        for (i, b) in s.batches.iter().enumerate() {
            nodes.push(Node {
                label: format!("{} (Batch {})", s.file, i + 1),
                direct: b.missing.iter().cloned().collect(),
                refs: vec![],
                source: String::new(),
            });
        }
    }
    // Blockiert: eigene fehlende Objekte und die der genutzten Objekte, bis stabil
    let idx: HashMap<String, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.label.clone(), i))
        .collect();
    let mut blocked: Vec<BTreeSet<String>> = nodes.iter().map(|n| n.direct.clone()).collect();
    loop {
        let mut changed = false;
        for i in 0..nodes.len() {
            let mut add = BTreeSet::new();
            for r in &nodes[i].refs {
                if let Some(&j) = idx.get(r)
                    && j != i
                {
                    add.extend(blocked[j].iter().cloned());
                }
            }
            let before = blocked[i].len();
            blocked[i].extend(add);
            changed |= blocked[i].len() != before;
        }
        if !changed {
            break;
        }
    }
    let src_dbs: BTreeSet<String> = tr.databases.iter().map(|d| up(&d.source)).collect();
    let mut all: BTreeMap<String, MissingItem> = BTreeMap::new();
    for (i, n) in nodes.iter().enumerate() {
        for m in &blocked[i] {
            let e = all.entry(m.clone()).or_insert_with(|| {
                let (name, art) = match m.strip_suffix(" (Procedure)") {
                    Some(x) => (x.to_owned(), "Procedure"),
                    None => (m.clone(), "Tabelle/View"),
                };
                MissingItem {
                    db_im_export: src_dbs.contains(&up(name.split('.').next().unwrap_or(""))),
                    name,
                    art: art.into(),
                    direkt: 0,
                    gesamt: 0,
                    frei: 0,
                    nutzer: vec![],
                }
            });
            e.gesamt += 1;
            if n.direct.contains(m) {
                e.direkt += 1;
                if e.nutzer.len() < 3 {
                    e.nutzer.push(n.label.clone());
                }
                // Function: Name mit `(` dahinter in der Quelle
                let short = m.rsplit('.').next().unwrap_or(m);
                if e.art == "Tabelle/View" && is_call(&n.source, short) {
                    e.art = "Function".into();
                }
            }
            if blocked[i].len() == 1 {
                e.frei += 1;
            }
        }
    }
    let mut v: Vec<MissingItem> = all.into_values().collect();
    v.sort_by(|a, b| {
        b.frei
            .cmp(&a.frei)
            .then(b.gesamt.cmp(&a.gesamt))
            .then(a.name.cmp(&b.name))
    });
    v
}

/// `name(` oder `[name](` im Quelltext.
fn is_call(src: &str, name: &str) -> bool {
    let s = src.to_uppercase();
    let n = name.to_uppercase();
    let mut from = 0;
    while let Some(p) = s[from..].find(&n) {
        let end = from + p + n.len();
        let rest = s[end..].trim_start_matches(']').trim_start();
        if rest.starts_with('(') {
            return true;
        }
        from = end;
    }
    false
}

/// Liste als Markdown mit Erklärung, wie man nachliefert oder ersetzt.
pub fn markdown(items: &[MissingItem]) -> String {
    let mut s = String::from("# Fehlende Objekte\n\n");
    if items.is_empty() {
        s.push_str("Im Bestand fehlt kein Objekt.\n");
        return s;
    }
    let blocked_total = items.iter().map(|i| i.frei).sum::<usize>();
    let _ = writeln!(
        s,
        "{} Objekte fehlen im Export. Sie blockieren Views, Procedures, Functions und Skripte. \
         Die Liste ist nach Wirkung geordnet: «würde freigeben» zählt die Objekte, denen nur \
         dieses eine Objekt fehlt ({} zusammen). «gesamt» zählt alle, die es direkt oder über \
         andere Objekte brauchen.\n",
        items.len(),
        blocked_total
    );
    s.push_str(
        "Je Objekt gibt es drei Wege:\n\n\
         1. **Nachliefern:** Skripte der fehlenden Objekte aus dem Altsystem exportieren und als \
         Zusatz angeben: `--zusatz <zip-oder-ordner>` oder `[source] zusatz = [\"…\"]`. \
         mAIgrate übersetzt sie wie den Rest.\n\
         2. **Ersetzen:** in den lokalen Regeln `[missing.\"DB.dbo.NAME\"]` mit \
         `target = \"DB.dbo.ANDERES\"` (Objekt aus dem Bestand) oder, für eine Function, \
         `sql = \"Ausdruck mit {1}, {2}\"` statt des Aufrufs. Schlüssel nur `NAME` gilt für alle Datenbanken.\n\
         3. **Weglassen** (nur Aufrufe von Procedures): `[procedure.calls.NAME] action = \"drop\"` \
         mit `note`.\n\n",
    );
    s.push_str(
        "| Objekt | Art | Datenbank im Export | würde freigeben | gesamt | direkt | Beispiele |\n\
         |---|---|---|---:|---:|---:|---|\n",
    );
    for i in items {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} | {} |",
            i.name,
            i.art,
            if i.db_im_export { "ja" } else { "nein" },
            i.frei,
            i.gesamt,
            i.direkt,
            i.nutzer.join(", ")
        );
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aufruf_erkennen() {
        assert!(is_call("SELECT [dbo].[F_X] (a)", "F_X"));
        assert!(is_call("select dbo.f_x(a)", "F_X"));
        assert!(!is_call("FROM dbo.F_X a", "F_X"));
    }
}
