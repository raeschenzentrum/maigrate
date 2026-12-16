//! Datentyp-Mapping MS SQL → Teradata.

use crate::config::Config;
use crate::model::{DataType, TypeArg};

/// Grösste Länge für `VARCHAR … CHARACTER SET UNICODE` in Zeichen.
pub const MAX_UNICODE_VARCHAR: u32 = 32000;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TdType {
    /// Teradata-Typ inklusive `CHARACTER SET UNICODE` bei Text.
    pub sql: String,
    /// Text-Typ: bekommt `[NOT] CASESPECIFIC`.
    pub character: bool,
    /// LOB oder XML: nicht im Primary Index erlaubt.
    pub lob: bool,
    /// `bit`: bekommt `CHECK (x IN (0,1))`.
    pub bit: bool,
    /// Genauigkeit bei `TIMESTAMP(n)`, für `CURRENT_TIMESTAMP(n)`.
    pub timestamp_precision: Option<u32>,
    pub date: bool,
    pub notes: Vec<String>,
    pub warnings: Vec<String>,
    /// Kein Mapping: ein Mensch muss entscheiden.
    pub manual: Option<String>,
}

fn arg(dt: &DataType, i: usize) -> Option<TypeArg> {
    dt.args.get(i).copied()
}

fn num(dt: &DataType, i: usize, default: u32) -> u32 {
    match arg(dt, i) {
        Some(TypeArg::Num(n)) => n,
        _ => default,
    }
}

fn is_max(dt: &DataType) -> bool {
    matches!(arg(dt, 0), Some(TypeArg::Max))
}

pub fn map_type(dt: &DataType, cfg: &Config) -> TdType {
    if let Some(t) = from_config(dt, cfg) {
        return t;
    }
    let mut t = TdType::default();
    let n = dt.name.as_str();
    match n {
        "bit" => {
            t.sql = "BYTEINT".into();
            t.bit = true;
        }
        "tinyint" => t.sql = "SMALLINT".into(),
        "smallint" => t.sql = "SMALLINT".into(),
        "int" | "integer" => t.sql = "INTEGER".into(),
        "bigint" => t.sql = "BIGINT".into(),
        "decimal" | "numeric" | "dec" => {
            t.sql = format!("DECIMAL({},{})", num(dt, 0, 18), num(dt, 1, 0));
        }
        "money" => t.sql = "DECIMAL(19,4)".into(),
        "smallmoney" => t.sql = "DECIMAL(10,4)".into(),
        "float" | "real" => t.sql = "FLOAT".into(),
        "char" | "nchar" | "character" => {
            t.sql = format!("CHAR({}) CHARACTER SET UNICODE", num(dt, 0, 1));
            t.character = true;
        }
        "varchar" | "nvarchar" => {
            if is_max(dt) {
                t.sql = format!("VARCHAR({MAX_UNICODE_VARCHAR}) CHARACTER SET UNICODE");
                t.notes.push(format!(
                    "{dt} → VARCHAR({MAX_UNICODE_VARCHAR}); längere Werte gehen nicht"
                ));
            } else {
                t.sql = format!("VARCHAR({}) CHARACTER SET UNICODE", num(dt, 0, 1));
            }
            t.character = true;
        }
        "text" | "ntext" => {
            t.sql = format!("VARCHAR({MAX_UNICODE_VARCHAR}) CHARACTER SET UNICODE");
            t.character = true;
            t.notes.push(format!(
                "{dt} → VARCHAR({MAX_UNICODE_VARCHAR}); längere Werte gehen nicht"
            ));
        }
        "sysname" => {
            t.sql = "VARCHAR(128) CHARACTER SET UNICODE".into();
            t.character = true;
        }
        "uniqueidentifier" => {
            t.sql = "CHAR(36) CHARACTER SET UNICODE".into();
            t.character = true;
        }
        "date" => {
            t.sql = "DATE".into();
            t.date = true;
        }
        "time" => {
            let p = precision(dt, 7, &mut t);
            t.sql = format!("TIME({p})");
        }
        "datetime" => {
            t.sql = "TIMESTAMP(3)".into();
            t.timestamp_precision = Some(3);
        }
        "datetime2" => {
            let p = precision(dt, 7, &mut t);
            t.sql = format!("TIMESTAMP({p})");
            t.timestamp_precision = Some(p);
        }
        "smalldatetime" => {
            t.sql = "TIMESTAMP(0)".into();
            t.timestamp_precision = Some(0);
        }
        "datetimeoffset" => {
            let p = precision(dt, 7, &mut t);
            t.sql = format!("TIMESTAMP({p}) WITH TIME ZONE");
        }
        "binary" => t.sql = format!("BYTE({})", num(dt, 0, 1)),
        "varbinary" => {
            if is_max(dt) {
                t.sql = "BLOB".into();
                t.lob = true;
            } else {
                t.sql = format!("VARBYTE({})", num(dt, 0, 1));
            }
        }
        "image" => {
            t.sql = "BLOB".into();
            t.lob = true;
        }
        "xml" => {
            t.sql = "XML".into();
            t.lob = true;
        }
        "rowversion" | "timestamp" => {
            t.sql = "BYTE(8)".into();
            t.warnings.push(format!(
                "{dt} → BYTE(8); Teradata füllt den Wert nicht automatisch"
            ));
        }
        _ => {
            t.sql = "VARCHAR(1) CHARACTER SET UNICODE".into();
            t.manual = Some(format!("Datentyp {dt} hat kein Mapping"));
        }
    }
    t
}

/// Bruchteil-Sekunden: Teradata erlaubt höchstens 6.
fn precision(dt: &DataType, default: u32, t: &mut TdType) -> u32 {
    let p = num(dt, 0, default);
    if p > 6 {
        t.notes
            .push(format!("{dt}: {p} Nachkommastellen auf 6 gekürzt"));
        6
    } else {
        p
    }
}

fn from_config(dt: &DataType, cfg: &Config) -> Option<TdType> {
    let full = dt.to_string();
    let tpl = cfg.types.get(&full).or_else(|| cfg.types.get(&dt.name))?;
    let mut sql = tpl.clone();
    for (i, a) in dt.args.iter().enumerate() {
        let v = match a {
            TypeArg::Num(n) => n.to_string(),
            TypeArg::Max => "MAX".into(),
        };
        sql = sql.replace(&format!("{{{}}}", i + 1), &v);
    }
    let up = sql.to_uppercase();
    let mut t = TdType {
        notes: vec![format!("{full} → {sql} (Konfiguration)")],
        ..Default::default()
    };
    t.character = up.starts_with("CHAR") || up.starts_with("VARCHAR") || up.starts_with("CLOB");
    t.lob = up.starts_with("CLOB") || up.starts_with("BLOB") || up.starts_with("XML");
    t.date = up == "DATE";
    if up.contains("LATIN") {
        t.manual = Some(format!(
            "Konfiguration für {full} verlangt LATIN; erlaubt ist nur UNICODE"
        ));
    } else if t.character && !up.contains("CHARACTER SET") {
        sql.push_str(" CHARACTER SET UNICODE");
    }
    t.sql = sql;
    Some(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dt(name: &str, args: &[TypeArg]) -> DataType {
        DataType {
            name: name.into(),
            args: args.to_vec(),
        }
    }

    #[test]
    fn standard_mapping() {
        let c = Config::default();
        assert_eq!(map_type(&dt("tinyint", &[]), &c).sql, "SMALLINT");
        assert_eq!(
            map_type(&dt("varchar", &[TypeArg::Num(15)]), &c).sql,
            "VARCHAR(15) CHARACTER SET UNICODE"
        );
        assert_eq!(
            map_type(&dt("nvarchar", &[TypeArg::Max]), &c).sql,
            "VARCHAR(32000) CHARACTER SET UNICODE"
        );
        assert_eq!(
            map_type(&dt("decimal", &[TypeArg::Num(10), TypeArg::Num(2)]), &c).sql,
            "DECIMAL(10,2)"
        );
        assert_eq!(map_type(&dt("smalldatetime", &[]), &c).sql, "TIMESTAMP(0)");
        let t = map_type(&dt("datetime2", &[]), &c);
        assert_eq!(t.sql, "TIMESTAMP(6)");
        assert_eq!(t.notes.len(), 1);
        assert!(map_type(&dt("bit", &[]), &c).bit);
        assert!(map_type(&dt("sql_variant", &[]), &c).manual.is_some());
    }

    #[test]
    fn konfiguration_erzwingt_unicode() {
        let mut c = Config::default();
        c.types.insert("varchar(max)".into(), "CLOB".into());
        c.types.insert("money".into(), "DECIMAL(18,2)".into());
        c.types
            .insert("char".into(), "CHAR({1}) CHARACTER SET LATIN".into());
        assert_eq!(
            map_type(&dt("varchar", &[TypeArg::Max]), &c).sql,
            "CLOB CHARACTER SET UNICODE"
        );
        assert_eq!(map_type(&dt("money", &[]), &c).sql, "DECIMAL(18,2)");
        assert!(
            map_type(&dt("char", &[TypeArg::Num(2)]), &c)
                .manual
                .is_some()
        );
    }
}
