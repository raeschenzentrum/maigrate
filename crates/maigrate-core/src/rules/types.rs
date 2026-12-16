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

pub fn map_type(dt: &DataType, cfg: &Config) -> TdType {
    if let Some(t) = from_config(dt, cfg) {
        return t;
    }
    from_rules(dt, super::book::active())
}

/// Typ-Mapping aus dem Regelwerk. `CHARACTER SET UNICODE` setzt immer der Code.
pub fn from_rules(dt: &DataType, book: &super::book::RuleBook) -> TdType {
    let mut t = TdType::default();
    let Some(r) = book.type_rule(&dt.name) else {
        t.sql = "VARCHAR(1) CHARACTER SET UNICODE".into();
        t.manual = Some(format!("Datentyp {dt} hat kein Mapping"));
        return t;
    };
    if let Some(m) = &r.manual {
        t.sql = "VARCHAR(1) CHARACTER SET UNICODE".into();
        t.manual = Some(format!(
            "Datentyp {dt}: {}",
            m.replace("{dt}", &dt.to_string())
        ));
        return t;
    }
    let max = matches!(arg(dt, 0), Some(TypeArg::Max));
    let (mut sql, lob, note) = match (&r.max, max) {
        (Some(m), true) => (m.sql.clone(), m.lob, m.note.clone()),
        _ => (r.sql.clone().unwrap_or_default(), r.lob, r.note.clone()),
    };
    // Argumente einsetzen, fehlende aus defaults; clamp begrenzt das erste Argument
    let n_args = r.defaults.len().max(dt.args.len());
    for i in 0..n_args {
        let default = r.defaults.get(i).copied().unwrap_or(0);
        let mut v = num(dt, i, default);
        if i == 0
            && let Some(c) = r.clamp
            && v > c
        {
            t.notes
                .push(format!("{dt}: {v} Nachkommastellen auf {c} gekürzt"));
            v = c;
        }
        sql = sql.replace(&format!("{{{}}}", i + 1), &v.to_string());
    }
    if r.text {
        sql.push_str(" CHARACTER SET UNICODE");
        t.character = true;
    }
    if let Some(n) = note {
        t.notes.push(n.replace("{dt}", &dt.to_string()));
    }
    if let Some(w) = &r.warning {
        t.warnings.push(w.replace("{dt}", &dt.to_string()));
    }
    t.lob = lob;
    t.bit = r.bit_check;
    t.date = r.date;
    if r.timestamp {
        // Genauigkeit aus dem fertigen Typ, z. B. TIMESTAMP(3)
        t.timestamp_precision = sql
            .split_once('(')
            .and_then(|(_, rest)| rest.split(')').next())
            .and_then(|n| n.trim().parse().ok());
    }
    t.sql = sql;
    t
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
