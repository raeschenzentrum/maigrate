//! Reihenfolge der Datenbanken wie in einem DWH: Quelle vor Ziel (Lineage).
//!
//! Eine Datenbank B kommt nach A, wenn ein Objekt in B auf ein Objekt in A verweist
//! (Tabelle, View, Procedure, Function). Bei Gleichstand entscheidet der Name, mit Zahlen
//! nach ihrem Wert (DWH2 vor DWH11). Bei Zyklen kommt die Datenbank mit den wenigsten
//! offenen Vorgängern zuerst.
//!
//! `sort` ordnet alle Objekte einer Übersetzung danach. Jeder Abschnitt beim Einspielen
//! (Tabellen, Functions, Views, Procedures) läuft so von der ersten bis zur letzten Datenbank.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::pipeline::Translation;

/// Vergleich mit Zahlen nach Wert: `DWH2` < `DWH11`.
fn natural(a: &str, b: &str) -> Ordering {
    let chunks = |s: &str| -> Vec<(bool, String)> {
        let mut out: Vec<(bool, String)> = Vec::new();
        for c in s.to_uppercase().chars() {
            let d = c.is_ascii_digit();
            match out.last_mut() {
                Some((ld, t)) if *ld == d => t.push(c),
                _ => out.push((d, c.to_string())),
            }
        }
        out
    };
    let (x, y) = (chunks(a), chunks(b));
    for (p, q) in x.iter().zip(y.iter()) {
        let o = match (p.0, q.0) {
            (true, true) => {
                let (m, n) = (p.1.trim_start_matches('0'), q.1.trim_start_matches('0'));
                m.len().cmp(&n.len()).then_with(|| m.cmp(n))
            }
            _ => p.1.cmp(&q.1),
        };
        if o != Ordering::Equal {
            return o;
        }
    }
    x.len().cmp(&y.len())
}

/// Kanten «Quelle → Ziel» zwischen Datenbanken (gross geschrieben).
fn edges(tr: &Translation) -> BTreeSet<(String, String)> {
    let mut e = BTreeSet::new();
    let mut add = |from: &str, to: &str| {
        let (f, t) = (from.to_uppercase(), to.to_uppercase());
        if f != t {
            e.insert((f, t));
        }
    };
    for v in &tr.views {
        for (d, _) in v.view_refs.iter().chain(&v.table_refs).chain(&v.func_refs) {
            add(d, &v.database);
        }
    }
    for p in &tr.procs {
        for (d, _) in p
            .view_refs
            .iter()
            .chain(&p.table_refs)
            .chain(&p.proc_refs)
            .chain(&p.func_refs)
        {
            add(d, &p.database);
        }
    }
    for o in &tr.objects {
        for (d, _) in o.table_refs.iter().chain(&o.view_refs).chain(&o.func_refs) {
            add(d, &o.database);
        }
    }
    e
}

/// Alle Datenbanken der Übersetzung in Lineage-Reihenfolge (Namen wie im Ziel).
pub fn db_order(tr: &Translation) -> Vec<String> {
    // Name im Ziel je gross geschriebenem Namen
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    let all = tr
        .databases
        .iter()
        .map(|d| d.name.as_str())
        .chain(tr.tables.iter().map(|t| t.database.as_str()))
        .chain(tr.views.iter().map(|v| v.database.as_str()))
        .chain(tr.procs.iter().map(|p| p.database.as_str()))
        .chain(tr.objects.iter().map(|o| o.database.as_str()));
    for n in all {
        if !n.is_empty() {
            names
                .entry(n.to_uppercase())
                .or_insert_with(|| n.to_owned());
        }
    }
    let edges: Vec<(String, String)> = edges(tr)
        .into_iter()
        .filter(|(f, t)| names.contains_key(f) && names.contains_key(t))
        .collect();
    let mut open: HashMap<&str, usize> = names.keys().map(|k| (k.as_str(), 0)).collect();
    for (_, t) in &edges {
        *open.get_mut(t.as_str()).unwrap() += 1;
    }
    let mut out: Vec<String> = Vec::new();
    while !open.is_empty() {
        // Nächste: wenigste offene Vorgänger (0 ausser bei Zyklen), dann Name
        let next = open
            .iter()
            .min_by(|a, b| {
                a.1.cmp(b.1)
                    .then_with(|| natural(names[*a.0].as_str(), names[*b.0].as_str()))
            })
            .map(|(k, _)| (*k).to_owned())
            .unwrap();
        open.remove(next.as_str());
        for (f, t) in &edges {
            if *f == next
                && let Some(c) = open.get_mut(t.as_str())
            {
                *c = c.saturating_sub(1);
            }
        }
        out.push(names[&next].clone());
    }
    out
}

/// Objekte der Übersetzung nach der Lineage ordnen (stabil: innerhalb einer Datenbank
/// bleibt die bisherige Reihenfolge).
pub fn sort(tr: &mut Translation) -> Vec<String> {
    let order = db_order(tr);
    let rank: HashMap<String, usize> = order
        .iter()
        .enumerate()
        .map(|(i, d)| (d.to_uppercase(), i))
        .collect();
    let r = |d: &str| rank.get(&d.to_uppercase()).copied().unwrap_or(usize::MAX);
    tr.databases.sort_by_key(|d| r(&d.name));
    tr.tables.sort_by_key(|t| r(&t.database));
    tr.views.sort_by_key(|v| r(&v.database));
    tr.procs.sort_by_key(|p| r(&p.database));
    tr.objects.sort_by_key(|o| r(&o.database));
    tr.scripts.sort_by_key(|s| r(&s.database));
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zahlen_nach_wert() {
        let mut v = vec!["DWH51", "DWH11", "DWH2", "DWH01", "ABC"];
        v.sort_by(|a, b| natural(a, b));
        assert_eq!(v, ["ABC", "DWH01", "DWH2", "DWH11", "DWH51"]);
    }

    fn view(db: &str, refs: &[&str]) -> crate::rules::view::TargetView {
        crate::rules::view::TargetView {
            source_database: "A".into(),
            source_schema: "dbo".into(),
            source_name: "V".into(),
            database: db.into(),
            name: "V".into(),
            loc: crate::model::Loc {
                file: String::new(),
                line: 0,
            },
            status: crate::rules::table::Status::Ok,
            sql: String::new(),
            source_sql: String::new(),
            llm_reasons: vec![],
            missing: vec![],
            view_refs: vec![],
            table_refs: refs
                .iter()
                .map(|d| (d.to_string(), "T".to_string()))
                .collect(),
            func_refs: vec![],
        }
    }

    #[test]
    fn quelle_vor_ziel() {
        // DWH11 liest aus DWH01, DWH12 aus DWH11, DWH51 aus DWH12
        let mut tr = Translation {
            views: vec![
                view("MG_DWH51", &["MG_DWH12"]),
                view("MG_DWH11", &["MG_DWH01"]),
                view("MG_DWH12", &["MG_DWH11"]),
                view("MG_DWH01", &[]),
            ],
            ..Default::default()
        };
        let order = sort(&mut tr);
        assert_eq!(order, ["MG_DWH01", "MG_DWH11", "MG_DWH12", "MG_DWH51"]);
        let dbs: Vec<&str> = tr.views.iter().map(|v| v.database.as_str()).collect();
        assert_eq!(dbs, ["MG_DWH01", "MG_DWH11", "MG_DWH12", "MG_DWH51"]);
    }

    #[test]
    fn lineage_schlaegt_namen() {
        let mut tr = Translation {
            views: vec![view("MG_A", &["MG_B"]), view("MG_B", &[])],
            ..Default::default()
        };
        assert_eq!(sort(&mut tr), ["MG_B", "MG_A"]);
    }
}
