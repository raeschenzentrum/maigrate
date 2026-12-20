//! Objektmodell der Quelle (MS SQL).

use serde::Serialize;

/// Fundstelle in der Quelle.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Loc {
    pub file: String,
    pub line: u32,
}

impl std::fmt::Display for Loc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.file, self.line)
    }
}

/// Mehrteiliger Name `[server].[db].[schema].[objekt]`, wie im Skript.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct ObjName {
    pub database: Option<String>,
    pub schema: Option<String>,
    pub name: String,
}

impl std::fmt::Display for ObjName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(d) = &self.database {
            write!(f, "{d}.")?;
        }
        if let Some(s) = &self.schema {
            write!(f, "{s}.")?;
        } else if self.database.is_some() {
            write!(f, ".")?;
        }
        write!(f, "{}", self.name)
    }
}

/// Datentyp wie in der Quelle, z. B. `varchar(15)`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DataType {
    /// Name in Kleinbuchstaben, z. B. `varchar`, bei Benutzertypen `schema.typ`.
    pub name: String,
    pub args: Vec<TypeArg>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub enum TypeArg {
    Num(u32),
    Max,
}

impl std::fmt::Display for DataType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)?;
        if !self.args.is_empty() {
            let a: Vec<String> = self
                .args
                .iter()
                .map(|a| match a {
                    TypeArg::Num(n) => n.to_string(),
                    TypeArg::Max => "max".into(),
                })
                .collect();
            write!(f, "({})", a.join(","))?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Identity {
    pub seed: i64,
    pub increment: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    pub data_type: DataType,
    /// `Some(false)` bei `NOT NULL`, `Some(true)` bei `NULL`, `None` ohne Angabe.
    pub nullable: Option<bool>,
    pub identity: Option<Identity>,
    /// Default-Ausdruck als Text, wie im Skript.
    pub default: Option<String>,
    pub collation: Option<String>,
    /// Formel einer berechneten Spalte.
    pub computed: Option<String>,
    /// Beschreibung aus `MS_Description`.
    pub comment: Option<String>,
}

/// Primary Key oder Unique Constraint.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct KeyDef {
    pub name: Option<String>,
    pub columns: Vec<String>,
    pub clustered: Option<bool>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ForeignKey {
    pub name: Option<String>,
    pub columns: Vec<String>,
    pub ref_table: ObjName,
    pub ref_columns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CheckDef {
    pub name: Option<String>,
    pub expr: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct IndexDef {
    pub name: String,
    pub unique: bool,
    pub clustered: Option<bool>,
    /// Columnstore-Index; als `CLUSTERED` umfasst er alle Spalten, `columns` ist dann leer.
    pub columnstore: bool,
    pub columns: Vec<String>,
    pub include: Vec<String>,
    /// Bedingung eines Filtered Index.
    pub filter: Option<String>,
    pub loc: Loc,
}

#[derive(Debug, Clone, Serialize)]
pub struct Table {
    /// Datenbank, aufgelöst aus Name oder `USE`.
    pub database: String,
    /// Schema, ohne Angabe `dbo`.
    pub schema: String,
    pub name: String,
    pub columns: Vec<Column>,
    pub primary_key: Option<KeyDef>,
    pub uniques: Vec<KeyDef>,
    pub foreign_keys: Vec<ForeignKey>,
    pub checks: Vec<CheckDef>,
    pub indexes: Vec<IndexDef>,
    /// Beschreibung aus `MS_Description`.
    pub comment: Option<String>,
    pub loc: Loc,
}

impl Table {
    /// Schlüssel für Vergleiche: Datenbank, Schema, Name in Grossbuchstaben.
    pub fn key(&self) -> (String, String, String) {
        (
            self.database.to_uppercase(),
            self.schema.to_uppercase(),
            self.name.to_uppercase(),
        )
    }

    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(name))
    }
}

/// Objektarten, die Stufe 1 noch nicht übersetzt.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ObjectKind {
    View,
    Procedure,
    Function,
    Trigger,
    Synonym,
    Sequence,
    Type,
    Schema,
    Dml,
}

impl ObjectKind {
    pub fn label(self) -> &'static str {
        match self {
            ObjectKind::View => "View",
            ObjectKind::Procedure => "Procedure",
            ObjectKind::Function => "Function",
            ObjectKind::Trigger => "Trigger",
            ObjectKind::Synonym => "Synonym",
            ObjectKind::Sequence => "Sequence",
            ObjectKind::Type => "Benutzertyp",
            ObjectKind::Schema => "Schema",
            ObjectKind::Dml => "DML-Statement",
        }
    }
}

/// Objekt, das gefunden, aber noch nicht übersetzt wird.
#[derive(Debug, Clone, Serialize)]
pub struct Deferred {
    pub kind: ObjectKind,
    pub database: Option<String>,
    pub name: Option<String>,
    pub loc: Loc,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Info,
    Warnung,
    Fehler,
}

#[derive(Debug, Clone, Serialize)]
pub struct Message {
    pub level: Level,
    pub loc: Option<Loc>,
    pub text: String,
}

impl Message {
    pub fn info(loc: Option<Loc>, text: impl Into<String>) -> Self {
        Self {
            level: Level::Info,
            loc,
            text: text.into(),
        }
    }
    pub fn warn(loc: Option<Loc>, text: impl Into<String>) -> Self {
        Self {
            level: Level::Warnung,
            loc,
            text: text.into(),
        }
    }
    pub fn error(loc: Option<Loc>, text: impl Into<String>) -> Self {
        Self {
            level: Level::Fehler,
            loc,
            text: text.into(),
        }
    }
}
