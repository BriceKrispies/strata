//! The typed mapping of a record type: one column per declared field, with a SQL type per field
//! type, so a projection can be indexed and aggregated without decoding JSON (D-8709).

use rusqlite::types::{ToSqlOutput, Value as SqlValue, ValueRef};
use rusqlite::ToSql;
use serde::{Deserialize, Serialize};
use strata_kernel::{canon, FieldId, FieldType, ObjectTypeDef, ObjectTypeId, Record, Value};

/// How a column holds its values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColumnKind {
    /// Integers, times (milliseconds), booleans (0 or 1) and references (the record id).
    Int,
    /// Strings and language tags.
    Text,
    /// Lists and files, as canonical JSON.
    Json,
}

/// One declared field of the type and its column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Column {
    pub field: FieldId,
    pub kind: ColumnKind,
    /// The type a reference points at, so a report can join along it.
    pub target: Option<ObjectTypeId>,
    pub time: bool,
}

/// The columns of a type's typed table, in field order after the fixed columns `id`, `version`,
/// `created_at`, `updated_at` and `created_by`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shape {
    pub object: ObjectTypeId,
    pub columns: Vec<Column>,
}

/// The fixed columns that come before the fields.
pub const FIXED: [&str; 5] = ["id", "version", "created_at", "updated_at", "created_by"];

/// A typed value of one cell.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Cell {
    Null,
    Int(i64),
    Text(String),
}

impl ToSql for Cell {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(match self {
            Cell::Null => ToSqlOutput::Owned(SqlValue::Null),
            Cell::Int(i) => ToSqlOutput::Owned(SqlValue::Integer(*i)),
            Cell::Text(s) => ToSqlOutput::Borrowed(ValueRef::Text(s.as_bytes())),
        })
    }
}

impl Cell {
    pub fn from_sql(v: ValueRef<'_>) -> Cell {
        match v {
            ValueRef::Null => Cell::Null,
            ValueRef::Integer(i) => Cell::Int(i),
            ValueRef::Real(r) => Cell::Text(r.to_string()),
            ValueRef::Text(t) | ValueRef::Blob(t) => {
                Cell::Text(String::from_utf8_lossy(t).into_owned())
            }
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        match self {
            Cell::Int(i) => Some(*i),
            _ => None,
        }
    }
}

/// A row of a typed table: the fixed columns then one cell per column of the shape.
pub type Row = Vec<Cell>;

impl Shape {
    pub fn of(def: &ObjectTypeDef) -> Shape {
        let columns = def
            .fields
            .values()
            .map(|f| {
                let (kind, target, time) = match &f.ty {
                    FieldType::Int => (ColumnKind::Int, None, false),
                    FieldType::Time => (ColumnKind::Int, None, true),
                    FieldType::Bool => (ColumnKind::Int, None, false),
                    FieldType::Ref { target, .. } => (ColumnKind::Int, Some(target.clone()), false),
                    FieldType::Str | FieldType::Language => (ColumnKind::Text, None, false),
                    FieldType::List(_) | FieldType::File { .. } => (ColumnKind::Json, None, false),
                };
                Column {
                    field: f.id.clone(),
                    kind,
                    target,
                    time,
                }
            })
            .collect();
        Shape {
            object: def.id.clone(),
            columns,
        }
    }

    /// The canonical hash of the shape: a schema change that changes it makes every build of the
    /// type stale (SCL-054).
    pub fn hash(&self) -> String {
        crate::nm_bridge::of(&crate::nm_bridge::call(|| {
            nmj_app::nm_export_typed__Shape__hash(crate::nm_bridge::to(self))
        }))
    }

    /// The column position of a field, after the fixed columns.
    pub fn position(&self, field: &str) -> Option<usize> {
        if let Some(i) = FIXED.iter().position(|c| *c == field) {
            return Some(i);
        }
        let field = field.strip_prefix('$').unwrap_or(field);
        if let Some(i) = FIXED.iter().position(|c| *c == field) {
            return Some(i);
        }
        self.columns
            .iter()
            .position(|c| c.field.as_str() == field)
            .map(|i| i + FIXED.len())
    }

    /// The SQL column name of a position: `id`, ... for the fixed ones, `c<n>` for fields.
    pub fn column_name(&self, position: usize) -> String {
        if position < FIXED.len() {
            FIXED[position].to_string()
        } else {
            format!("c{}", position - FIXED.len())
        }
    }

    /// The column named by a report or an index: a field id, or one of the fixed names.
    pub fn column(&self, name: &str) -> Option<Column> {
        let p = self.position(name)?;
        Some(if p < FIXED.len() {
            Column {
                field: FieldId::new(FIXED[p]).unwrap_or_else(|_| self.columns[0].field.clone()),
                kind: if p == 4 {
                    ColumnKind::Text
                } else {
                    ColumnKind::Int
                },
                target: None,
                time: p == 2 || p == 3,
            }
        } else {
            self.columns[p - FIXED.len()].clone()
        })
    }

    pub fn width(&self) -> usize {
        FIXED.len() + self.columns.len()
    }

    /// The typed mapping of one record (SCL-031): a pure function of the record and the shape.
    pub fn row(&self, record: &Record) -> Row {
        let mut row = Vec::with_capacity(self.width());
        row.push(Cell::Int(record.id.0 as i64));
        row.push(Cell::Int(record.version as i64));
        row.push(Cell::Int(record.created_at.0));
        row.push(Cell::Int(record.updated_at.0));
        row.push(match &record.created_by {
            Some(p) => Cell::Text(p.as_str().to_string()),
            None => Cell::Null,
        });
        for c in &self.columns {
            row.push(match record.fields.get(&c.field) {
                None => Cell::Null,
                Some(v) => cell_of(c.kind, v),
            });
        }
        row
    }
}

/// A value in a column of `kind`. A value of another kind than the column's (one a schema change
/// kept) is held as its canonical JSON, so the mapping stays total.
pub fn cell_of(kind: ColumnKind, v: &Value) -> Cell {
    match (kind, v) {
        (_, Value::Null) => Cell::Null,
        (ColumnKind::Int, Value::Int(i)) | (ColumnKind::Int, Value::Time(i)) => Cell::Int(*i),
        (ColumnKind::Int, Value::Bool(b)) => Cell::Int(*b as i64),
        (ColumnKind::Int, Value::Ref(id)) => Cell::Int(id.0 as i64),
        (ColumnKind::Text, Value::Str(s)) => Cell::Text(s.clone()),
        _ => Cell::Text(canon::canonical_json(v)),
    }
}
