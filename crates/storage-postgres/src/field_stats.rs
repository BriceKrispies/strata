//! The field statistics of a tenant schema (D-8705, ST-4), as the SQLite adapter's
//! `field_stats.rs` keeps them: maintained in the transaction of every record write by the rule of
//! [`strata_storage_api::stats`]. Keys are ordered `COLLATE "C"`, as bytes, so the most common
//! values break ties as the memory store and SQLite break them.

use crate::{db, decode, get, select_strings};
use postgres::Transaction;
use strata_kernel::query_plan::{TypeStats, COMMON_VALUES};
use strata_kernel::{ObjectTypeId, Record};
use strata_storage_api::stats::{self, StatRows, RECORDS};
use strata_storage_api::StoreResult;

/// The tenant migration that adds the statistics; it marks the schema to be counted when opened.
pub(crate) const STATS_SQL: &str = r#"
    CREATE TABLE stat_fields (
        object   TEXT NOT NULL,
        field    TEXT NOT NULL,
        present  BIGINT NOT NULL,
        distinct_values BIGINT NOT NULL,
        PRIMARY KEY (object, field)
    );
    CREATE TABLE stat_values (
        object TEXT NOT NULL,
        field  TEXT NOT NULL,
        key    TEXT NOT NULL,
        n      BIGINT NOT NULL,
        PRIMARY KEY (object, field, key)
    );
    CREATE INDEX stat_values_common ON stat_values(object, field, n DESC, key COLLATE "C");
    CREATE TABLE stat_rebuild (marked INTEGER NOT NULL);
    INSERT INTO stat_rebuild (marked) VALUES (1);
    "#;

struct Rows<'a, 'b>(&'a mut Transaction<'b>);

impl StatRows for Rows<'_, '_> {
    fn count(&mut self, object: &ObjectTypeId, field: &str, key: &str) -> StoreResult<u64> {
        let row = self
            .0
            .query_opt(
                "SELECT n FROM stat_values WHERE object = $1 AND field = $2 AND key = $3",
                &[&object.as_str(), &field, &key],
            )
            .map_err(db)?;
        let n: i64 = match row {
            Some(row) => get(&row, 0)?,
            None => 0,
        };
        Ok(n.max(0) as u64)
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
                .execute(
                    "DELETE FROM stat_values WHERE object = $1 AND field = $2 AND key = $3",
                    &[&object.as_str(), &field, &key],
                )
                .map_err(db)?;
        } else {
            self.0
                .execute(
                    "INSERT INTO stat_values (object, field, key, n) VALUES ($1, $2, $3, $4)
                     ON CONFLICT (object, field, key) DO UPDATE SET n = EXCLUDED.n",
                    &[&object.as_str(), &field, &key, &(n as i64)],
                )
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
            .execute(
                "INSERT INTO stat_fields (object, field, present, distinct_values)
                 VALUES ($1, $2, GREATEST($3::BIGINT, 0), GREATEST($4::BIGINT, 0))
                 ON CONFLICT (object, field) DO UPDATE SET
                     present = GREATEST(stat_fields.present + $3::BIGINT, 0),
                     distinct_values = GREATEST(stat_fields.distinct_values + $4::BIGINT, 0)",
                &[&object.as_str(), &field, &present, &distinct],
            )
            .map_err(db)?;
        Ok(())
    }
}

/// The stored record a write replaces, when there is one.
fn stored(t: &mut Transaction<'_>, object: &ObjectTypeId, id: i64) -> StoreResult<Option<Record>> {
    let row = t
        .query_opt(
            "SELECT data FROM records WHERE object = $1 AND id = $2",
            &[&object.as_str(), &id],
        )
        .map_err(db)?;
    match row {
        Some(row) => {
            let text: String = get(&row, 0)?;
            Ok(Some(decode(&text, "record")?))
        }
        None => Ok(None),
    }
}

/// Count a put, before the record's row is written. A version 1 record replaces nothing.
pub(crate) fn put(t: &mut Transaction<'_>, record: &Record) -> StoreResult<()> {
    let old = if record.version == 1 {
        None
    } else {
        stored(t, &record.object, record.id.0 as i64)?
    };
    stats::apply(&mut Rows(t), old.as_ref(), Some(record))
}

/// Count a delete, before the record's row is removed.
pub(crate) fn delete(t: &mut Transaction<'_>, object: &ObjectTypeId, id: i64) -> StoreResult<()> {
    let old = stored(t, object, id)?;
    stats::apply(&mut Rows(t), old.as_ref(), None)
}

/// Forget every count, before the records are replaced (a restore writes them again).
pub(crate) fn clear(t: &mut Transaction<'_>) -> StoreResult<()> {
    t.execute("DELETE FROM stat_fields", &[]).map_err(db)?;
    t.execute("DELETE FROM stat_values", &[]).map_err(db)?;
    Ok(())
}

/// Count every record when the migration marked the schema.
pub(crate) fn rebuild_if_marked(t: &mut Transaction<'_>) -> StoreResult<()> {
    let row = t
        .query_one("SELECT EXISTS (SELECT 1 FROM stat_rebuild)", &[])
        .map_err(db)?;
    let marked: bool = get(&row, 0)?;
    if !marked {
        return Ok(());
    }
    clear(t)?;
    for text in select_strings(t, "SELECT data FROM records ORDER BY object, id", &[])? {
        let record: Record = decode(&text, "record")?;
        stats::apply(&mut Rows(t), None, Some(&record))?;
    }
    t.execute("DELETE FROM stat_rebuild", &[]).map_err(db)?;
    Ok(())
}

/// The statistics of one type.
pub(crate) fn read(t: &mut Transaction<'_>, object: &ObjectTypeId) -> StoreResult<TypeStats> {
    let rows = t
        .query(
            "SELECT field, present, distinct_values FROM stat_fields WHERE object = $1
             ORDER BY field COLLATE \"C\"",
            &[&object.as_str()],
        )
        .map_err(db)?;
    let mut records = 0;
    let mut fields = Vec::new();
    for row in &rows {
        let field: String = get(row, 0)?;
        let present: i64 = get(row, 1)?;
        let distinct: i64 = get(row, 2)?;
        if field == RECORDS {
            records = present.max(0) as u64;
            continue;
        }
        let mut common = Vec::new();
        for row in &t
            .query(
                "SELECT key, n FROM stat_values WHERE object = $1 AND field = $2
                 ORDER BY n DESC, key COLLATE \"C\" LIMIT $3::BIGINT",
                &[&object.as_str(), &field, &(COMMON_VALUES as i64)],
            )
            .map_err(db)?
        {
            let key: String = get(row, 0)?;
            let n: i64 = get(row, 1)?;
            common.push((key, n.max(0) as u64));
        }
        fields.push((field, present.max(0) as u64, distinct.max(0) as u64, common));
    }
    Ok(stats::assemble(records, fields))
}
