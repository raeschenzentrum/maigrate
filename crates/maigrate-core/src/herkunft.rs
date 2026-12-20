//! Lineage der Quelle und des Ziels: welches Objekt liest, schreibt oder ruft welches andere.
//!
//! [`herkunft`] liest den MS-SQL-Code, [`ziel`] den übersetzten Teradata-Code. In der Quelle
//! zählen darum auch Aufrufe, die nach den Regeln wegfallen, im Ziel nicht mehr. Die Kanten zeigen in Richtung der
//! Daten: gelesene Tabelle → View → Procedure → geschriebene Tabelle. Aufrufe von Procedures
//! zeigen vom Aufrufer zum Aufgerufenen.
//!
//! Dazu kommen die Ladeschritte aus SSIS-Paketen ([`crate::ssis`]). Sie verbinden oft die
//! Stufen eines DWH, wenn weder Views noch Procedures das tun.
//!
//! Grenze: Namen in Texten (dynamisches SQL) erkennt mAIgrate nicht. Objekte mit
//! dynamischem SQL sind markiert (`dynamisch`).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::Serialize;

use crate::lexer::{TokKind, Token, lex};
use crate::pipeline::Translation;
use crate::source::SourceFile;
use crate::ssis::{self, Rolle};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Knoten {
    /// `DB.SCHEMA.NAME` (Ziel: `DB.NAME`) gross geschrieben, bei Skripten der Pfad der Datei.
    pub id: String,
    pub db: String,
    /// Quell-Datenbank, für die Auswahl; in der Lineage der Quelle gleich `db`.
    pub qdb: String,
    /// Id desselben Objekts auf der anderen Seite (Quelle ↔ Ziel).
    pub partner: String,
    pub name: String,
    /// `Tabelle`, `View`, `Procedure`, `Function`, …, `Skript`, `Paket` (SSIS); bei fehlenden Objekten die
    /// Vermutung aus der Verwendung.
    pub art: String,
    /// Nicht im Export.
    pub fehlt: bool,
    /// Enthält dynamisches SQL; Verweise darin fehlen.
    pub dynamisch: bool,
    /// Ziel: der Code enthält noch `-- TODO`, ist also nicht fertig übersetzt.
    pub todo: bool,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Kante {
    Liest,
    Schreibt,
    Ruft,
    Function,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Herkunft {
    pub knoten: Vec<Knoten>,
    /// `(von, nach, Art)` als Index in `knoten`.
    pub kanten: Vec<(usize, usize, Kante)>,
    /// Code je Knoten, für die Anzeige.
    #[serde(skip)]
    pub code: HashMap<String, String>,
    /// Quelle: Text aus der Datei mit den Kommentaren, für Views, Procedures, Functions usw.
    /// `code` ist dort aus den Tokens gebaut und hat keine.
    #[serde(skip)]
    pub original: HashMap<String, String>,
}

/// Bekannte Objekte: `(DB, SCHEMA, NAME)` gross → Art.
type Katalog = HashMap<(String, String, String), String>;

/// Ein Verweis im Code eines Objekts.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Verweis {
    ziel: (String, String, String),
    name: String,
    db: String,
    art: String,
    kante: Kante,
    fehlt: bool,
}

/// Name ab `i`: Teile und Index nach dem Namen. Leere Teile wie in `DB..NAME` bleiben.
fn name_at(t: &[Token], i: usize) -> Option<(Vec<String>, usize)> {
    if !t.get(i)?.is_name() {
        return None;
    }
    let mut parts = vec![t[i].text.clone()];
    let mut j = i + 1;
    while t.get(j).is_some_and(|x| x.is_sym('.')) {
        j += 1;
        if t.get(j).is_some_and(|x| x.is_sym('.')) {
            parts.push(String::new());
            continue;
        }
        match t.get(j) {
            Some(x) if x.is_name() => {
                parts.push(x.text.clone());
                j += 1;
            }
            _ => break,
        }
    }
    Some((parts, j))
}

const KEINE_ALIAS: &[&str] = &[
    "WHERE",
    "ON",
    "INNER",
    "LEFT",
    "RIGHT",
    "FULL",
    "CROSS",
    "OUTER",
    "JOIN",
    "GROUP",
    "ORDER",
    "HAVING",
    "UNION",
    "EXCEPT",
    "INTERSECT",
    "WITH",
    "SET",
    "SELECT",
    "INSERT",
    "UPDATE",
    "DELETE",
    "MERGE",
    "EXEC",
    "EXECUTE",
    "IF",
    "BEGIN",
    "END",
    "ELSE",
    "RETURN",
    "DECLARE",
    "OPTION",
    "WHEN",
    "USING",
    "VALUES",
    "TRUNCATE",
    "DROP",
    "CREATE",
    "PRINT",
    "COMMIT",
    "FOR",
    "PIVOT",
    "UNPIVOT",
    "WHILE",
    "FETCH",
    "OPEN",
    "CLOSE",
    "ROLLBACK",
    "GO",
];

struct Leser<'a> {
    kat: &'a Katalog,
    /// Bekannte Schemas, im Ziel die bekannten Datenbanken: `x.f(…)` ist nur dann ein Aufruf.
    schemas: &'a HashSet<String>,
    /// Nur Ziel: Quell-Datenbank → Ziel-Datenbank. Gesetzt heisst Teradata-Code mit
    /// zweiteiligen Namen; dreiteilige sind Verweise, die nicht übersetzt sind.
    td: Option<&'a HashMap<String, String>>,
    db: String,
    schema: String,
    out: BTreeSet<Verweis>,
    dynamisch: bool,
    /// Im Code selbst angelegte Procedures (Ziel: temporäre Procedure eines Skripts).
    eigene: HashSet<String>,
}

impl Leser<'_> {
    /// Name auflösen. `sicher`: steht an einer Stelle, wo nur ein Objekt stehen kann; dann
    /// zählt ein unbekannter mehrteiliger Name als fehlend.
    fn verweis(&mut self, parts: &[String], sicher: bool, kante: Kante, art: &str) -> bool {
        if parts
            .last()
            .is_none_or(|n| n.is_empty() || n.starts_with(['#', '@']))
        {
            return false;
        }
        let n = parts.len();
        let or = |p: &str, d: &str| {
            if p.is_empty() {
                d.to_owned()
            } else {
                p.to_owned()
            }
        };
        let drei = |p: &[String]| -> (String, String, String) {
            let k = p.len();
            (
                if k >= 3 {
                    or(&p[k - 3], &self.db)
                } else {
                    self.db.clone()
                },
                if k >= 2 {
                    or(&p[k - 2], "dbo")
                } else {
                    self.schema.clone()
                },
                p[k - 1].clone(),
            )
        };
        let key = |d: &(String, String, String)| {
            (d.0.to_uppercase(), d.1.to_uppercase(), d.2.to_uppercase())
        };
        // Ganzer Name, sonst ohne letzten Teil (Spalte: DB.dbo.TABELLE.SPALTE), sonst dbo
        let mut kand = vec![drei(parts)];
        if let Some(dbs) = self.td {
            let leer = String::new;
            kand = match n {
                1 => vec![(self.db.clone(), leer(), parts[0].clone())],
                // alias.spalte, z. B. in EXTRACT(YEAR FROM d.SPALTE)
                2 if !self.schemas.contains(&parts[0].to_uppercase()) => return false,
                2 => vec![(parts[0].clone(), leer(), parts[1].clone())],
                // Nicht übersetzter Verweis DB.dbo.NAME, oder Spalte DB.TABELLE.SPALTE
                _ => {
                    let q = &parts[n - 3];
                    let d = dbs.get(&q.to_uppercase()).unwrap_or(q);
                    vec![
                        (d.clone(), leer(), parts[n - 1].clone()),
                        (q.clone(), leer(), parts[n - 2].clone()),
                    ]
                }
            };
        } else if !sicher && n >= 3 {
            kand.push(drei(&parts[..n - 1]));
        }
        if n == 1 && self.td.is_none() && !self.schema.eq_ignore_ascii_case("dbo") {
            kand.push((self.db.clone(), "dbo".into(), parts[0].clone()));
        }
        for d in &kand {
            let k = key(d);
            if let Some(a) = self.kat.get(&k) {
                let kante = match (kante, a.as_str()) {
                    (Kante::Liest, "Function") => Kante::Function,
                    (Kante::Function, "Function") | (Kante::Ruft, _) | (Kante::Schreibt, _) => {
                        kante
                    }
                    (Kante::Function, _) => Kante::Liest,
                    _ => kante,
                };
                // Procedure ohne EXEC oder eine Spalte gleichen Namens: kein Verweis
                if a == "Procedure" && kante != Kante::Ruft {
                    return false;
                }
                self.out.insert(Verweis {
                    ziel: k,
                    name: d.2.clone(),
                    db: d.0.clone(),
                    art: a.clone(),
                    kante,
                    fehlt: false,
                });
                return true;
            }
        }
        let d = &kand[0];
        let system = matches!(d.1.to_uppercase().as_str(), "SYS" | "INFORMATION_SCHEMA")
            || matches!(
                d.0.to_uppercase().as_str(),
                "MASTER" | "MSDB" | "TEMPDB" | "DBC" | "SYSLIB" | "TD_SYSFNLIB" | "SYSUDTLIB"
            )
            || (kante == Kante::Ruft && {
                let u = d.2.to_lowercase();
                u.starts_with("sp_") || u.starts_with("xp_")
            });
        // Einteilige unbekannte Namen sind CTE, Alias oder Cursor; nur bei EXEC ein Objekt
        if !sicher || system || (n < 2 && kante != Kante::Ruft) {
            return false;
        }
        self.out.insert(Verweis {
            ziel: key(d),
            name: d.2.clone(),
            db: d.0.clone(),
            art: art.to_owned(),
            kante,
            fehlt: true,
        });
        true
    }

    /// `alias.spalte.Methode(…)` bei `geography`, `xml` usw.: kein Aufruf einer Function.
    fn methode(&self, p: &[String]) -> bool {
        crate::rules::view::ist_methode(&p[2])
            && !self.kat.keys().any(|k| k.0.eq_ignore_ascii_case(&p[0]))
    }

    /// Objekt zu einem Alias: nächste Stelle nach `i` mit `FROM|JOIN|, name [AS] alias`.
    fn alias(t: &[Token], i: usize, alias: &str) -> Option<Vec<String>> {
        let mut j = i;
        while j < t.len() {
            if t[j].is_kw("FROM") || t[j].is_kw("JOIN") || t[j].is_sym(',') {
                if let Some((p, mut e)) = name_at(t, j + 1) {
                    if t.get(e).is_some_and(|x| x.is_kw("AS")) {
                        e += 1;
                    }
                    if t.get(e)
                        .is_some_and(|x| x.is_name() && x.text.eq_ignore_ascii_case(alias))
                    {
                        return Some(p);
                    }
                }
            } else if j > i && (t[j].is_kw("UPDATE") || t[j].is_kw("DELETE") || t[j].is_sym(';')) {
                return None;
            }
            j += 1;
        }
        None
    }

    fn schreibt(&mut self, t: &[Token], i: usize) -> Option<usize> {
        let (p, e) = name_at(t, i)?;
        if p.len() == 1
            && let Some(ziel) = Self::alias(t, i, &p[0])
        {
            self.verweis(&ziel, true, Kante::Schreibt, "Tabelle/View");
        } else {
            self.verweis(&p, true, Kante::Schreibt, "Tabelle/View");
        }
        Some(e)
    }

    fn lies(&mut self, t: &[Token]) {
        let mut i = 0;
        // Tiefe der Klammern, in der eine FROM-Liste offen ist (für `FROM a, b`)
        let mut tiefe = 0i32;
        let mut from: Vec<i32> = Vec::new();
        while i < t.len() {
            let x = &t[i];
            let kw = |s: &str| x.is_kw(s);
            if x.is_sym('(') {
                tiefe += 1;
                i += 1;
                continue;
            }
            if x.is_sym(')') {
                tiefe -= 1;
                from.retain(|d| *d <= tiefe);
                i += 1;
                continue;
            }
            if x.kind == TokKind::Word {
                // Ende der FROM-Liste: nächste Klausel oder nächste Anweisung
                if [
                    "WHERE", "GROUP", "ORDER", "HAVING", "UNION", "SET", "SELECT", "ON", "INSERT",
                    "UPDATE", "DELETE", "MERGE", "EXEC", "EXECUTE", "DECLARE", "IF", "RETURN",
                ]
                .iter()
                .any(|k| x.is_kw(k))
                {
                    from.retain(|d| *d != tiefe);
                }
                let call = self.td.is_some() && kw("CALL");
                if call || kw("EXEC") || kw("EXECUTE") {
                    let mut j = i + 1;
                    if self.td.is_some() && t.get(j).is_some_and(|y| y.is_kw("IMMEDIATE")) {
                        self.dynamisch = true;
                        i = j + 1;
                        continue;
                    }
                    if t.get(j).is_some_and(|y| y.is_sym('(')) {
                        self.dynamisch = true;
                        i = j;
                        continue;
                    }
                    // EXECUTE AS OWNER
                    if t.get(j).is_some_and(|y| y.is_kw("AS")) {
                        i = j + 1;
                        continue;
                    }
                    // EXEC @rc = NAME
                    if t.get(j).is_some_and(|y| y.text.starts_with('@'))
                        && t.get(j + 1).is_some_and(|y| y.is_sym('='))
                    {
                        j += 2;
                    }
                    if let Some((p, e)) = name_at(t, j) {
                        if p.last()
                            .is_some_and(|n| n.eq_ignore_ascii_case("sp_executesql"))
                            || p[0].starts_with('@')
                        {
                            self.dynamisch = true;
                        }
                        self.verweis(&p, true, Kante::Ruft, "Procedure");
                        i = e;
                        continue;
                    }
                }

                // DDL und Fremdschlüssel: der Name danach ist kein Datenfluss
                let vor = |k: &str| i > 0 && t[i - 1].is_kw(k);
                let naechstes = |k: &str| t.get(i + 1).is_some_and(|y| y.is_kw(k));
                // Teradata: CREATE MULTISET TABLE t AS (SELECT …) schreibt, ohne AS nicht
                let td_tabelle = self.td.is_some() && kw("TABLE");
                if td_tabelle
                    && let Some((p, e)) = name_at(t, i + 1)
                    && t.get(e).is_some_and(|y| y.is_kw("AS"))
                {
                    self.verweis(&p, true, Kante::Schreibt, "Tabelle/View");
                    i = e;
                    continue;
                }
                let ddl = if kw("REFERENCES") && naechstes("WITH") {
                    // Teradata: REFERENCES WITH [NO] CHECK OPTION tabelle
                    (i + 1..t.len().min(i + 6))
                        .find(|&k| t[k].is_kw("OPTION"))
                        .map(|k| k + 1)
                } else if kw("REFERENCES")
                    || td_tabelle
                    || (kw("TABLE") && (vor("CREATE") || vor("ALTER") || vor("DROP")))
                    || (self.td.is_some() && (kw("PROCEDURE") || kw("VIEW")))
                {
                    Some(i + 1)
                } else if kw("INDEX") && !vor("DROP") {
                    // CREATE INDEX name ON tabelle (spalten)
                    name_at(t, i + 1)
                        .filter(|(_, e)| t.get(*e).is_some_and(|y| y.is_kw("ON")))
                        .map(|(_, e)| e + 1)
                } else {
                    None
                };
                if let Some((p, e)) = ddl.and_then(|z| name_at(t, z)) {
                    if kw("PROCEDURE") {
                        self.eigene
                            .insert(p.last().map(|n| n.to_uppercase()).unwrap_or_default());
                    }
                    i = e;
                    continue;
                }
                // schreibende Anweisungen; `UPDATE STATISTICS`, `UPDATE(spalte)` und
                // `THEN UPDATE SET` zählen nicht
                let ziel = if kw("INSERT") || kw("MERGE") {
                    Some(if naechstes("INTO") { i + 2 } else { i + 1 })
                } else if kw("INTO")
                    || (kw("UPDATE") && !naechstes("SET") && !naechstes("STATISTICS"))
                {
                    Some(i + 1)
                } else if kw("DELETE") {
                    Some(if naechstes("FROM") { i + 2 } else { i + 1 })
                } else if kw("TRUNCATE") && naechstes("TABLE") {
                    Some(i + 2)
                } else {
                    None
                };
                if let Some(z) = ziel {
                    let schluessel = t.get(z).is_some_and(|y| {
                        y.kind == TokKind::Word
                            && (KEINE_ALIAS.iter().any(|k| y.is_kw(k)) || y.is_kw("TOP"))
                    });
                    if !schluessel && let Some(e) = self.schreibt(t, z) {
                        i = e;
                        continue;
                    }
                    i += 1;
                    continue;
                }
                if kw("FROM") || kw("JOIN") || kw("APPLY") || kw("USING") {
                    if kw("FROM") {
                        from.push(tiefe);
                    }
                    if let Some(e) = self.tabelle(t, i + 1) {
                        i = e;
                        continue;
                    }
                    i += 1;
                    continue;
                }
            }
            if x.is_sym(',') && from.contains(&tiefe) {
                if let Some(e) = self.tabelle(t, i + 1) {
                    i = e;
                    continue;
                }
                i += 1;
                continue;
            }
            // Name an anderer Stelle: Function-Aufruf oder voll qualifizierte Spalte
            if x.is_name()
                && let Some((p, e)) = name_at(t, i)
            {
                if p.len() >= 2 {
                    let klammer = t.get(e).is_some_and(|y| y.is_sym('('));
                    let schema = p[p.len() - 2].to_uppercase();
                    let sicher = klammer
                        && ((p.len() == 3 && !self.methode(&p))
                            || (p.len() == 2 && self.schemas.contains(&schema)));
                    let kante = if klammer {
                        Kante::Function
                    } else {
                        Kante::Liest
                    };
                    if sicher || p.len() >= 3 {
                        self.verweis(&p, sicher, kante, "Function");
                    }
                }
                i = e;
                continue;
            }
            i += 1;
        }
    }

    /// Objekt in einer FROM-Liste.
    fn tabelle(&mut self, t: &[Token], i: usize) -> Option<usize> {
        let (p, e) = name_at(t, i)?;
        // Tabellenfunktion `dbo.f(…)`; `T (NOLOCK)` ist eine Tabelle mit altem Hinweis
        let func = t.get(e).is_some_and(|y| y.is_sym('('))
            && !t.get(e + 1).is_some_and(|y| {
                [
                    "NOLOCK", "TABLOCK", "TABLOCKX", "READPAST", "INDEX", "UPDLOCK", "HOLDLOCK",
                ]
                .iter()
                .any(|k| y.is_kw(k))
            });
        if func {
            self.verweis(&p, true, Kante::Function, "Function");
        } else {
            self.verweis(&p, true, Kante::Liest, "Tabelle/View");
        }
        Some(e)
    }
}

/// Ein Objekt, wie es in die Lineage kommt.
struct Obj {
    id: String,
    db: String,
    qdb: String,
    partner: String,
    /// Im Ziel leer.
    schema: String,
    name: String,
    art: String,
    /// Code für die Anzeige.
    code: String,
    /// Code zum Lesen, je Statement mit eigenem Kopf.
    teile: Vec<String>,
    /// Nur SSIS.
    schritt: Option<ssis::Schritt>,
}

fn id(d: &str, s: &str, n: &str) -> String {
    if s.is_empty() {
        format!("{d}.{n}").to_uppercase()
    } else {
        format!("{d}.{s}.{n}").to_uppercase()
    }
}

/// Quell- und Zielname eines Objekts: Datenbank, Schema, Name und Datenbank, Name.
type Namen<'a> = (&'a str, &'a str, &'a str, &'a str, &'a str);

/// Alle Objekte ausser Skripten mit Quell- und Zielcode.
fn objekte(tr: &Translation) -> Vec<(Namen<'_>, &'static str, &str, Vec<String>)> {
    let mut v: Vec<(Namen, &'static str, &str, Vec<String>)> = Vec::new();
    macro_rules! n {
        ($o:expr) => {
            (
                $o.source_database.as_str(),
                $o.source_schema.as_str(),
                $o.source_name.as_str(),
                $o.database.as_str(),
                $o.name.as_str(),
            )
        };
    }
    for t in &tr.tables {
        v.push((n!(t), "Tabelle", &t.source_sql, vec![t.ddl.clone()]));
    }
    for x in &tr.views {
        v.push((n!(x), "View", &x.source_sql, vec![x.sql.clone()]));
    }
    for x in &tr.procs {
        v.push((n!(x), "Procedure", &x.source_sql, vec![x.sql.clone()]));
    }
    for x in &tr.objects {
        v.push((n!(x), x.kind.label(), &x.source_sql, x.sql.clone()));
    }
    v
}

fn skript_name(file: &str) -> String {
    file.rsplit('/').next().unwrap_or(file).to_owned()
}

/// Text zwischen den zwei `GO` um `zeile` (ab 1), ohne reine Trennlinien.
fn batch_text(text: &str, zeile: usize) -> String {
    let l: Vec<&str> = text.lines().collect();
    let go = |x: &str| x.trim().trim_end_matches(';').eq_ignore_ascii_case("GO");
    let hier = zeile.saturating_sub(1).min(l.len());
    let von = l[..hier].iter().rposition(|x| go(x)).map_or(0, |i| i + 1);
    let bis = l[hier..]
        .iter()
        .position(|x| go(x))
        .map_or(l.len(), |i| hier + i);
    l[von..bis]
        .iter()
        .filter(|x| {
            let t = x.trim();
            t.len() < 4 || !t.chars().all(|c| c == '-')
        })
        .map(|x| x.trim_end())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

/// Lineage der Quelle. `files`: Dateien der Quelle, für den Text der Skripte; `pakete`:
/// SSIS-Pakete und ihre Verbindungen.
pub fn herkunft(tr: &Translation, files: &[SourceFile], pakete: &[SourceFile]) -> Herkunft {
    let mut objs: Vec<Obj> = objekte(tr)
        .into_iter()
        .map(|((d, s, n, zd, zn), art, code, _)| Obj {
            id: id(d, s, n),
            db: d.into(),
            qdb: d.into(),
            partner: id(zd, "", zn),
            schema: s.into(),
            name: n.into(),
            art: art.into(),
            code: code.into(),
            teile: vec![code.into()],
            schritt: None,
        })
        .collect();
    let mut schemas: HashSet<String> = objs.iter().map(|o| o.schema.to_uppercase()).collect();
    schemas.insert("DBO".into());
    let text: HashMap<&str, &str> = files
        .iter()
        .map(|f| (f.path.as_str(), f.text.as_str()))
        .collect();
    for s in &tr.scripts {
        let db = tr.source_db(&s.database);
        let code = text.get(s.file.as_str()).copied().unwrap_or_default();
        objs.push(Obj {
            id: s.file.clone(),
            db: db.clone(),
            qdb: db,
            partner: s.file.clone(),
            schema: "dbo".into(),
            name: skript_name(&s.file),
            art: "Skript".into(),
            code: code.to_owned(),
            teile: vec![code.to_owned()],
            schritt: None,
        });
    }
    let mut original = HashMap::new();
    let mut merke = |d: &str, s: &str, n: &str, l: &crate::model::Loc| {
        if let Some(t) = text.get(l.file.as_str()) {
            original.insert(id(d, s, n), batch_text(t, l.line as usize));
        }
    };
    for x in &tr.views {
        merke(&x.source_database, &x.source_schema, &x.source_name, &x.loc);
    }
    for x in &tr.procs {
        merke(&x.source_database, &x.source_schema, &x.source_name, &x.loc);
    }
    for x in &tr.objects {
        merke(&x.source_database, &x.source_schema, &x.source_name, &x.loc);
    }
    let dbs: HashMap<String, String> = objs
        .iter()
        .map(|o| (o.db.to_uppercase(), o.db.clone()))
        .collect();
    for mut s in ssis::schritte(pakete) {
        for t in &mut s.teile {
            if let Some(d) = dbs.get(&t.db.to_uppercase()) {
                t.db = d.clone();
            }
        }
        // Der Schritt gehört zur Datenbank, in die er schreibt
        let Some(db) = s
            .teile
            .iter()
            .find(|t| t.rolle == Rolle::Ziel)
            .or_else(|| s.teile.iter().find(|t| t.rolle == Rolle::Befehl))
            .or(s.teile.first())
            .map(|t| {
                // Das Ziel kann ausserhalb der Verbindung liegen: `DB.schema.tabelle`
                lex(&t.sql)
                    .iter()
                    .filter(|_| t.rolle == Rolle::Ziel)
                    .find_map(|b| name_at(&b.tokens, 2))
                    .filter(|(p, _)| p.len() == 3)
                    .map(|(p, _)| {
                        dbs.get(&p[0].to_uppercase())
                            .cloned()
                            .unwrap_or(p[0].clone())
                    })
                    .unwrap_or(t.db.clone())
            })
        else {
            continue;
        };
        let id = format!("{}|{}", s.datei, s.name);
        objs.push(Obj {
            id: id.clone(),
            db: db.clone(),
            qdb: db,
            partner: id,
            schema: "dbo".into(),
            name: s.name.clone(),
            art: "Paket".into(),
            code: ssis::text(&s),
            teile: Vec::new(),
            schritt: Some(s),
        });
    }
    let mut h = baue(objs, schemas, None);
    h.original = original;
    h
}

/// Lineage des Ziels aus dem Teradata-Code. `code`: Fassungen, die statt der Übersetzung
/// gelten (z. B. aus einem Lauf), je `DB.NAME` gross geschrieben. SSIS-Schritte kommen aus der
/// Lineage der `quelle`: mAIgrate übersetzt sie nicht, ohne sie fehlt aber die Verbindung.
pub fn ziel(tr: &Translation, code: &HashMap<String, Vec<String>>, quelle: &Herkunft) -> Herkunft {
    let mut objs: Vec<Obj> = objekte(tr)
        .into_iter()
        .map(|((d, s, n, zd, zn), art, _, sql)| {
            let key = id(zd, "", zn);
            let teile = code.get(&key).cloned().unwrap_or(sql);
            Obj {
                id: key,
                db: zd.into(),
                qdb: d.into(),
                partner: id(d, s, n),
                schema: String::new(),
                name: zn.into(),
                art: art.into(),
                code: teile.join(";\n\n"),
                teile,
                schritt: None,
            }
        })
        .collect();
    for s in &tr.scripts {
        let teile: Vec<String> = s.batches.iter().flat_map(|b| b.sql.clone()).collect();
        objs.push(Obj {
            id: s.file.clone(),
            db: s.database.clone(),
            qdb: tr.source_db(&s.database),
            partner: s.file.clone(),
            schema: String::new(),
            name: skript_name(&s.file),
            art: "Skript".into(),
            code: teile.join("\n\n"),
            teile,
            schritt: None,
        });
    }
    let dbs: HashMap<String, String> = tr
        .databases
        .iter()
        .map(|d| (d.source.to_uppercase(), d.name.clone()))
        .collect();
    let bekannt = objs
        .iter()
        .map(|o| o.db.to_uppercase())
        .chain(dbs.values().map(|d| d.to_uppercase()))
        .collect();
    let mut h = baue(objs, bekannt, Some(&dbs));
    pakete_dazu(&mut h, quelle, &dbs);
    h
}

/// SSIS-Schritte der Quelle ins Ziel übernehmen, mit Verweisen auf die Objekte im Ziel.
fn pakete_dazu(h: &mut Herkunft, quelle: &Herkunft, dbs: &HashMap<String, String>) {
    let partner: HashMap<String, usize> = h
        .knoten
        .iter()
        .enumerate()
        .filter(|(_, k)| !k.partner.is_empty())
        .map(|(i, k)| (k.partner.clone(), i))
        .collect();
    let mut neu: HashMap<usize, usize> = HashMap::new();
    for (i, k) in quelle.knoten.iter().enumerate() {
        if k.art != "Paket" {
            continue;
        }
        neu.insert(i, h.knoten.len());
        let mut k = k.clone();
        if let Some(d) = dbs.get(&k.db.to_uppercase()) {
            k.db = d.clone();
        }
        if let Some(c) = quelle.code.get(&k.id) {
            h.code.insert(k.id.clone(), c.clone());
        }
        h.knoten.push(k);
    }
    let finde = |i: usize| {
        neu.get(&i)
            .or_else(|| partner.get(&quelle.knoten[i].id))
            .copied()
    };
    for &(a, b, k) in &quelle.kanten {
        if (neu.contains_key(&a) || neu.contains_key(&b))
            && let (Some(a), Some(b)) = (finde(a), finde(b))
        {
            h.kanten.push((a, b, k));
        }
    }
    // Schemas können im Ziel eigene Datenbanken sein: der Schritt gehört dorthin, wo er
    // schreibt, sonst zur Procedure, die er aufruft
    for &i in neu.values() {
        let nach = |art: Kante| {
            h.kanten
                .iter()
                .find(|(a, _, k)| *a == i && *k == art)
                .map(|(_, b, _)| h.knoten[*b].db.clone())
        };
        if let Some(d) = nach(Kante::Schreibt).or_else(|| nach(Kante::Ruft)) {
            h.knoten[i].db = d;
        }
    }
}

fn baue(
    objs: Vec<Obj>,
    schemas: HashSet<String>,
    td: Option<&HashMap<String, String>>,
) -> Herkunft {
    let kat: Katalog = objs
        .iter()
        .filter(|o| o.art != "Skript" && o.art != "Paket")
        .map(|o| {
            let k = (
                o.db.to_uppercase(),
                o.schema.to_uppercase(),
                o.name.to_uppercase(),
            );
            (k, o.art.clone())
        })
        .collect();
    let mut h = Herkunft::default();
    let mut index: BTreeMap<String, usize> = BTreeMap::new();
    let mut roh: Vec<(String, BTreeSet<Verweis>)> = Vec::new();
    for o in objs {
        let mut l = Leser {
            kat: &kat,
            schemas: &schemas,
            td,
            db: o.db.clone(),
            schema: o.schema.clone(),
            out: BTreeSet::new(),
            dynamisch: false,
            eigene: HashSet::new(),
        };
        if let Some(s) = &o.schritt {
            l.dynamisch = s.dynamisch;
            for t in &s.teile {
                l.db = t.db.clone();
                let bisher = std::mem::take(&mut l.out);
                for b in lex(&t.sql) {
                    l.lies(&b.tokens);
                }
                let gelesen = std::mem::replace(&mut l.out, bisher);
                l.out.extend(gelesen.into_iter().map(|mut r| {
                    r.kante = match (t.rolle, r.kante) {
                        // Die Procedure liefert dem Datenfluss die Zeilen
                        (Rolle::Quelle, Kante::Ruft) => Kante::Liest,
                        (Rolle::Ziel, Kante::Liest) => Kante::Schreibt,
                        (_, k) => k,
                    };
                    r
                }));
            }
        } else if o.art != "Tabelle" {
            for b in o.teile.iter().flat_map(|c| lex(c)) {
                let t = &b.tokens;
                if o.art == "Skript" {
                    if t.first().is_some_and(|x| x.is_kw("USE")) && t.len() >= 2 {
                        l.db = t[1].text.clone();
                    }
                    // Definitionen in derselben Datei sind eigene Objekte
                    let def = td.is_none()
                        && t.first()
                            .is_some_and(|x| x.is_kw("CREATE") || x.is_kw("ALTER"))
                        && t.iter().take(4).any(|x| {
                            ["VIEW", "PROCEDURE", "PROC", "FUNCTION", "TRIGGER"]
                                .iter()
                                .any(|k| x.is_kw(k))
                        });
                    if def {
                        continue;
                    }
                    l.lies(t);
                    continue;
                }
                // Kopf überspringen: CREATE ART name; dahinter Trigger `ON t`, Synonym `FOR x`
                let kopf = (0..t.len().min(8))
                    .find(|&k| {
                        [
                            "VIEW",
                            "PROCEDURE",
                            "PROC",
                            "FUNCTION",
                            "TRIGGER",
                            "SYNONYM",
                        ]
                        .iter()
                        .any(|w| t[k].is_kw(w))
                    })
                    .and_then(|k| name_at(t, k + 1).map(|(_, e)| e))
                    .unwrap_or(0);
                // Teradata: REPLACE TRIGGER x AFTER UPDATE ON t REFERENCING …
                if td.is_some()
                    && o.art == "Trigger"
                    && let Some(k) = (kopf..t.len()).find(|&k| t[k].is_kw("ON"))
                    && let Some((p, e)) = name_at(t, k + 1)
                {
                    l.verweis(&p, true, Kante::Liest, "Tabelle/View");
                    l.lies(&t[e..]);
                    continue;
                }
                let quelle = match o.art.as_str() {
                    "Trigger" => t.get(kopf).is_some_and(|x| x.is_kw("ON")),
                    "Synonym" => t.get(kopf).is_some_and(|x| x.is_kw("FOR")),
                    _ => false,
                };
                if quelle && let Some((p, e)) = name_at(t, kopf + 1) {
                    l.verweis(&p, true, Kante::Liest, "Tabelle/View");
                    // `AFTER INSERT, UPDATE` ist keine schreibende Anweisung
                    let ab = (e..t.len()).find(|&k| t[k].is_kw("AS")).unwrap_or(t.len());
                    l.lies(&t[ab..]);
                    continue;
                }
                l.lies(&t[kopf..]);
            }
        }
        let eigene = std::mem::take(&mut l.eigene);
        l.out.retain(|r| !(r.fehlt && eigene.contains(&r.ziel.2)));
        if !index.contains_key(&o.id) {
            index.insert(o.id.clone(), h.knoten.len());
            h.knoten.push(Knoten {
                id: o.id.clone(),
                db: o.db,
                qdb: o.qdb,
                partner: o.partner,
                name: o.name,
                art: o.art,
                fehlt: false,
                dynamisch: l.dynamisch,
                todo: td.is_some() && o.code.contains("-- TODO"),
            });
            h.code.insert(o.id.clone(), o.code);
        }
        roh.push((o.id, l.out));
    }
    let mut kanten: BTreeSet<(usize, usize, Kante)> = BTreeSet::new();
    for (von, refs) in roh {
        let ich = index[&von];
        for r in refs {
            let z = id(&r.ziel.0, &r.ziel.1, &r.ziel.2);
            let du = *index.entry(z.clone()).or_insert_with(|| {
                h.knoten.push(Knoten {
                    id: z,
                    qdb: r.db.clone(),
                    db: r.db,
                    partner: String::new(),
                    name: r.name,
                    art: r.art,
                    fehlt: r.fehlt,
                    dynamisch: false,
                    todo: false,
                });
                h.knoten.len() - 1
            });
            if du == ich {
                continue;
            }
            kanten.insert(match r.kante {
                Kante::Liest | Kante::Function => (du, ich, r.kante),
                Kante::Schreibt | Kante::Ruft => (ich, du, r.kante),
            });
        }
    }
    h.kanten = kanten.into_iter().collect();
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lies(code: &str) -> (Vec<String>, bool) {
        let mut kat = Katalog::new();
        for (d, n, a) in [
            ("A", "T1", "Tabelle"),
            ("A", "T2", "Tabelle"),
            ("B", "T3", "Tabelle"),
            ("A", "V1", "View"),
            ("A", "F1", "Function"),
            ("A", "P1", "Procedure"),
        ] {
            kat.insert((d.into(), "DBO".into(), n.into()), a.into());
        }
        let schemas = HashSet::from(["DBO".to_owned()]);
        let mut l = Leser {
            kat: &kat,
            schemas: &schemas,
            td: None,
            db: "A".into(),
            schema: "dbo".into(),
            out: BTreeSet::new(),
            dynamisch: false,
            eigene: HashSet::new(),
        };
        for b in lex(code) {
            l.lies(&b.tokens);
        }
        let mut v: Vec<String> = l
            .out
            .iter()
            .map(|r| {
                let k = match r.kante {
                    Kante::Liest => "liest",
                    Kante::Schreibt => "schreibt",
                    Kante::Ruft => "ruft",
                    Kante::Function => "function",
                };
                format!(
                    "{k} {}.{}{}",
                    r.ziel.0,
                    r.ziel.2,
                    if r.fehlt { "?" } else { "" }
                )
            })
            .collect();
        v.sort();
        (v, l.dynamisch)
    }

    #[test]
    fn lesen_und_schreiben() {
        let (v, _) = lies(
            "INSERT INTO T1 (a) SELECT x.a, dbo.F1(x.b) FROM [B].[dbo].[T3] AS x WITH (NOLOCK) LEFT JOIN V1 v ON v.a = x.a",
        );
        assert_eq!(
            v,
            ["function A.F1", "liest A.V1", "liest B.T3", "schreibt A.T1"]
        );
        // Kommaliste, Unterabfrage; Spaltenliste danach ist keine Tabelle
        let (v, _) = lies("SELECT a, T2 FROM T1, (SELECT b FROM B..T3) q, V1 WHERE a IN (1, 2)");
        assert_eq!(v, ["liest A.T1", "liest A.V1", "liest B.T3"]);
    }

    #[test]
    fn alias_beim_schreiben() {
        let (v, _) = lies("UPDATE t SET a = 1 FROM dbo.T1 AS t JOIN V1 ON 1 = 1");
        assert_eq!(v, ["liest A.T1", "liest A.V1", "schreibt A.T1"]);
        let (v, _) = lies("DELETE FROM T2 WHERE a = 1; TRUNCATE TABLE B.dbo.T3");
        assert_eq!(v, ["schreibt A.T2", "schreibt B.T3"]);
        let (v, _) = lies(
            "MERGE INTO T1 AS z USING V1 AS q ON z.a = q.a WHEN MATCHED THEN UPDATE SET a = 1 WHEN NOT MATCHED THEN INSERT (a) VALUES (1);",
        );
        assert_eq!(v, ["liest A.V1", "schreibt A.T1"]);
    }

    #[test]
    fn aufrufe_fehlende_und_cte() {
        let (v, dynamisch) = lies("EXEC @rc = dbo.P1 1; EXECUTE [ADM].[dbo].[P9] 'x'; EXEC (@sql)");
        assert_eq!(v, ["ruft A.P1", "ruft ADM.P9?"]);
        assert!(dynamisch);
        let (v, _) = lies(
            "WITH c AS (SELECT a FROM T1) SELECT c.a, #t.b FROM c JOIN #t ON 1 = 1 JOIN X.dbo.WEG w ON 1 = 1",
        );
        assert_eq!(v, ["liest A.T1", "liest X.WEG?"]);
        // DDL und Fremdschlüssel sind kein Datenfluss
        let (v, _) = lies(
            "CREATE TABLE X.dbo.N (a INT, CONSTRAINT f FOREIGN KEY (a) REFERENCES X.dbo.M (a)); CREATE CLUSTERED INDEX i ON X.dbo.N (a); ALTER TABLE X.dbo.N ADD b INT; SELECT a INTO X.dbo.K FROM T1",
        );
        assert_eq!(v, ["liest A.T1", "schreibt X.K?"]);
        // Namen in Texten und Systemobjekte zählen nicht
        let (v, _) = lies("SELECT 'dbo.T1' FROM sys.objects; EXEC sp_rename 'a', 'b'");
        assert!(v.is_empty(), "{v:?}");
    }

    fn ziel_lies(code: &str) -> (Vec<String>, bool) {
        let mut kat = Katalog::new();
        for (d, n, a) in [
            ("MG_A", "T1", "Tabelle"),
            ("MG_A", "V1", "View"),
            ("MG_B", "T3", "Tabelle"),
            ("MG_A", "F1", "Function"),
            ("MG_A", "P1", "Procedure"),
        ] {
            kat.insert((d.into(), String::new(), n.into()), a.into());
        }
        let dbs = HashSet::from(["MG_A".to_owned(), "MG_B".to_owned()]);
        let td = HashMap::from([
            ("A".to_owned(), "MG_A".to_owned()),
            ("B".to_owned(), "MG_B".to_owned()),
        ]);
        let mut l = Leser {
            kat: &kat,
            schemas: &dbs,
            td: Some(&td),
            db: "MG_A".into(),
            schema: String::new(),
            out: BTreeSet::new(),
            dynamisch: false,
            eigene: HashSet::new(),
        };
        for b in lex(code) {
            l.lies(&b.tokens);
        }
        let mut v: Vec<String> = l
            .out
            .iter()
            .map(|r| {
                format!(
                    "{:?} {}.{}{}",
                    r.kante,
                    r.ziel.0,
                    r.ziel.2,
                    if r.fehlt { "?" } else { "" }
                )
            })
            .collect();
        v.sort();
        (v, l.dynamisch)
    }

    #[test]
    fn teradata_code() {
        // EXTRACT(… FROM alias.spalte) ist keine Tabelle, INTO v_x keine Schreibstelle
        let (v, _) = ziel_lies(
            "INSERT INTO MG_B.T3 (a) SELECT EXTRACT(YEAR FROM d.A), MG_A.F1(d.B), TRIM(BOTH ' ' FROM d.C) FROM MG_A.V1 AS d; SELECT MAX(a) INTO v_max FROM MG_A.T1; CALL MG_A.P1(v_max);",
        );
        assert_eq!(
            v,
            [
                "Function MG_A.F1",
                "Liest MG_A.T1",
                "Liest MG_A.V1",
                "Ruft MG_A.P1",
                "Schreibt MG_B.T3"
            ]
        );
        // Nicht übersetzte dreiteilige Namen fehlen, unter der Ziel-Datenbank, wenn es sie gibt
        let (v, d) = ziel_lies(
            "CREATE MULTISET TABLE MG_B.NEU AS (SELECT * FROM A.dbo.WEG JOIN X.dbo.FERN ON 1 = 1) WITH DATA; SET v = B.dbo.F9 ('x'); EXECUTE IMMEDIATE v_sql;",
        );
        assert_eq!(
            v,
            [
                "Function MG_B.F9?",
                "Liest MG_A.WEG?",
                "Liest X.FERN?",
                "Schreibt MG_B.NEU?"
            ]
        );
        assert!(d);
        // Temporäre Procedure eines Skripts, DDL und Systemtabellen sind kein Verweis
        let (v, _) = ziel_lies(
            "REPLACE PROCEDURE MG_A.X () BEGIN UPDATE t FROM MG_A.T1 AS t SET a = 1; END; DROP PROCEDURE MG_A.X; CREATE TABLE MG_A.N (a INT); ALTER TABLE MG_A.N ADD CONSTRAINT f FOREIGN KEY (a) REFERENCES WITH NO CHECK OPTION MG_B.T3 (a); SELECT 1 FROM DBC.TablesV",
        );
        assert_eq!(v, ["Liest MG_A.T1", "Schreibt MG_A.T1"]);
    }

    #[test]
    fn ssis_verbindet_datenbanken() {
        struct S;
        impl crate::source::Source for S {
            fn lies(&self, _: fn(&str) -> bool) -> anyhow::Result<Vec<SourceFile>> {
                let sql = "USE SRC;\nGO\nCREATE TABLE dbo.KUNDE (ID int);\nGO\n\
                    CREATE PROCEDURE dbo.HOLE_KUNDE @d int AS SELECT ID FROM dbo.KUNDE;\nGO\n\
                    USE DWH;\nGO\nCREATE TABLE dbo.KUNDE_STG (ID int);\nGO\n\
                    CREATE TABLE dbo.KUNDE (ID int);\nGO\n\
                    CREATE PROCEDURE dbo.LADE_KUNDE AS INSERT INTO dbo.KUNDE SELECT ID FROM dbo.KUNDE_STG;\nGO\n";
                Ok(vec![SourceFile {
                    path: "a.sql".into(),
                    text: sql.into(),
                    encoding: "UTF-8",
                }])
            }
            fn describe(&self) -> String {
                "Test".into()
            }
        }
        use crate::source::Source;
        let cfg = crate::Config::default();
        let tr = crate::pipeline::translate(&S, &cfg).unwrap();
        let q = herkunft(&tr, &S.files().unwrap(), &ssis::tests::dateien());
        let kanten = |h: &Herkunft| -> Vec<String> {
            let mut v: Vec<String> = h
                .kanten
                .iter()
                .filter(|(a, b, _)| [*a, *b].iter().any(|&i| h.knoten[i].name == "Laden: Kunde"))
                .map(|(a, b, k)| format!("{} {k:?} {}", h.knoten[*a].name, h.knoten[*b].name))
                .collect();
            v.sort();
            v
        };
        let soll = [
            "HOLE_KUNDE Liest Laden: Kunde",
            "Laden: Kunde Ruft LADE_KUNDE",
            "Laden: Kunde Schreibt KUNDE_STG",
        ];
        assert_eq!(kanten(&q), soll);
        // Datenbank aus der Verbindung `dwh`, geschrieben wie in den Skripten
        let k = q.knoten.iter().find(|k| k.name == "Laden: Kunde").unwrap();
        assert_eq!((k.db.as_str(), k.art.as_str()), ("DWH", "Paket"));
        assert_eq!(kanten(&ziel(&tr, &HashMap::new(), &q)), soll);
    }
}
