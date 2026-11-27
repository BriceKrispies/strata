//! The field statistics of the tenant file (D-8705, ST-4), maintained in the transaction of every
//! record write by the rule of [`strata_storage_api::stats`]. `stat_fields` holds per type and
//! field how many records hold a value and how many distinct values there are (the record count
//! under the field `''`), and `stat_values` the count of each value's key. Keys compare as bytes
//! (`BINARY`), as the memory store and PostgreSQL (`COLLATE "C"`) compare them.

use super::{db, decode, select_strings};
use rusqlite::{params, Connection, OptionalExtension};
use strata_kernel::query_plan::{TypeStats, COMMON_VALUES};
use strata_kernel::{ObjectTypeId, Record};
use strata_storage_api::stats::{self, StatRows, RECORDS};
use strata_storage_api::StoreResult;

/// The tenant migration that adds the statistics; it marks the file to be counted when opened.
pub(crate) const STATS_SQL: &str = "
    CREATE TABLE stat_fields (
        object   TEXT NOT NULL,
        field    TEXT NOT NULL,
        present  INTEGER NOT NULL,
        distinct_values INTEGER NOT NULL,
        PRIMARY KEY (object, field)
    );
    CREATE TABLE stat_values (
        object TEXT NOT NULL,
        field  TEXT NOT NULL,
        key    TEXT NOT NULL,
        n      INTEGER NOT NULL,
        PRIMARY KEY (object, field, key)
    );
    CREATE INDEX stat_values_common ON stat_values(object, field, n DESC, key);
    CREATE TABLE stat_rebuild (marked INTEGER NOT NULL);
    INSERT INTO stat_rebuild (marked) VALUES (1);
    ";

struct Rows<'a>(&'a Connection);

impl StatRows for Rows<'_> {
    fn count(&mut self, object: &ObjectTypeId, field: &str, key: &str) -> StoreResult<u64> {
        let n = self
            .0
            .prepare_cached(
                "SELECT n FROM stat_values WHERE object = ?1 AND field = ?2 AND key = ?3",
            )
            .map_err(db)?
            .query_row(params![object.as_str(), field, key], |r| r.get::<_, i64>(0))
            .optional()
            .map_err(db)?;
        Ok(n.unwrap_or(0).max(0) as u64)
    }

    fn set_count(
        &mut self,
        object: &ObjectTypeId,
        field: &str,
        key: &str,
        n: u64,
    ) -> StoreResult<()> {
        if n == 0 {
            self.0
                .prepare_cached(
                    "DELETE FROM stat_values WHERE object = ?1 AND field = ?2 AND key = ?3",
                )
                .map_err(db)?
                .execute(params![object.as_str(), field, key])
                .map_err(db)?;
        } else {
            self.0
                .prepare_cached(
                    "INSERT INTO stat_values (object, field, key, n) VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT (object, field, key) DO UPDATE SET n = excluded.n",
                )
                .map_err(db)?
                .execute(params![object.as_str(), field, key, n as i64])
                .map_err(db)?;
        }
        Ok(())
    }

    fn bump(
        &mut self,
        object: &ObjectTypeId,
        field: &str,
        present: i64,
        distinct: i64,
    ) -> StoreResult<()> {
        self.0
            .prepare_cached(
                "INSERT INTO stat_fields (object, field, present, distinct_values)
                 VALUES (?1, ?2, MAX(?3, 0), MAX(?4, 0))
                 ON CONFLICT (object, field) DO UPDATE SET
                     present = MAX(present + ?3, 0),
                     distinct_values = MAX(distinct_values + ?4, 0)",
            )
            .map_err(db)?
            .execute(params![object.as_str(), field, present, distinct])
            .map_err(db)?;
        Ok(())
    }
}

/// The stored record a write replaces, when there is one.
fn stored(tx: &Connection, object: &ObjectTypeId, id: i64) -> StoreResult<Option<Record>> {
    let data = tx
        .prepare_cached("SELECT data FROM records WHERE object = ?1 AND id = ?2")
        .map_err(db)?
        .query_row(params![object.as_str(), id], |r| r.get::<_, String>(0))
        .optional()
        .map_err(db)?;
    data.map(|text| decode(&text, "record")).transpose()
}

/// Count a put, before the record's row is written. A version 1 record replaces nothing.
pub(crate) fn put(tx: &Connection, record: &Record) -> StoreResult<()> {
    let old = if record.version == 1 {
        None
    } else {
        stored(tx, &record.object, record.id.0 as i64)?
    };
    stats::apply(&mut Rows(tx), old.as_ref(), Some(record))
}

/// Count a delete, before the record's row is removed.
pub(crate) fn delete(tx: &Connection, object: &ObjectTypeId, id: i64) -> StoreResult<()> {
    let old = stored(tx, object, id)?;
    stats::apply(&mut Rows(tx), old.as_ref(), None)
}

/// Forget every count, before the records are replaced (a restore writes them again).
pub(crate) fn clear(tx: &Connection) -> StoreResult<()> {
    tx.execute("DELETE FROM stat_fields", []).map_err(db)?;
    tx.execute("DELETE FROM stat_values", []).map_err(db)?;
    Ok(())
}

/// Count every record when the migration marked the file.
pub(crate) fn rebuild_if_marked(tx: &rusqlite::Transaction<'_>) -> StoreResult<()> {
    let marked: bool = tx
        .query_row("SELECT EXISTS (SELECT 1 FROM stat_rebuild)", [], |r| {
            r.get(0)
        })
        .map_err(db)?;
    if !marked {
        return Ok(());
    }
    clear(tx)?;
    for text in select_strings(tx, "SELECT data FROM records ORDER BY object, id", &[])? {
        let record: Record = decode(&text, "record")?;
        stats::apply(&mut Rows(tx), None, Some(&record))?;
    }
    tx.execute("DELETE FROM stat_rebuild", []).map_err(db)?;
    Ok(())
}

/// The statistics of one type.
pub(crate) fn read(conn: &Connection, object: &ObjectTypeId) -> StoreResult<TypeStats> {
    let mut fields = Vec::new();
    let mut records = 0;
    let mut statement = conn
        .prepare_cached(
            "SELECT field, present, distinct_values FROM stat_fields WHERE object = ?1
             ORDER BY field",
        )
        .map_err(db)?;
    let rows = statement
        .query_map(params![object.as_str()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })
        .map_err(db)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db)?;
    let mut top = conn
        .prepare_cached(
            "SELECT key, n FROM stat_values WHERE object = ?1 AND field = ?2
             ORDER BY n DESC, key LIMIT ?3",
        )
        .map_err(db)?;
    for (field, present, distinct) in rows {
        if field == RECORDS {
            records = present.max(0) as u64;
            continue;
        }
        let common = top
            .query_map(params![object.as_str(), field, COMMON_VALUES as i64], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?.max(0) as u64))
            })
            .map_err(db)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db)?;
        fields.push((field, present.max(0) as u64, distinct.max(0) as u64, common));
    }
    Ok(stats::assemble(records, fields))
}
