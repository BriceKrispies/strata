//! Bulk jobs and the archive tier in a tenant file (D-8712, D-8713).
//!
//! `index_withdrawn` lists the object types whose record index a bulk job withdrew: a commit writes
//! no `record_index` or `record_pair_index` row for their records, and every need that would read
//! those rows is answered from the records of the type by the kernel's own definitions
//! ([`strata_storage_api::need_by_scan`]). [`rebuild`] writes the rows again from the records and
//! removes the type from the list, in one transaction.
//!
//! `archived_records` holds the records moved out of the tenant state. No load reads it.

use super::{db, decode, encode, index_page, pair_index, select_strings};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use std::collections::BTreeSet;
use std::sync::Arc;
use strata_kernel::{ObjectTypeId, Record, RecordId, StateNeed};
use strata_storage_api::StoreResult;

/// The tenant migration that adds both tables.
pub(crate) const TIERS_SQL: &str = "
    CREATE TABLE index_withdrawn (
        object TEXT PRIMARY KEY
    ) WITHOUT ROWID;
    CREATE TABLE archived_records (
        object  TEXT NOT NULL,
        id      INTEGER NOT NULL,
        version INTEGER NOT NULL,
        data    TEXT NOT NULL,
        PRIMARY KEY (object, id)
    ) WITHOUT ROWID;
    ";

/// Records read at a time while an index is rebuilt.
const REBUILD_CHUNK: i64 = 5_000;

/// The object types whose index is withdrawn.
pub(crate) fn withdrawn(conn: &Connection) -> StoreResult<BTreeSet<String>> {
    Ok(
        select_strings(conn, "SELECT object FROM index_withdrawn", &[])?
            .into_iter()
            .collect(),
    )
}

/// Whether the index of `object` is withdrawn.
pub(crate) fn is_withdrawn(conn: &Connection, object: &str) -> StoreResult<bool> {
    conn.query_row(
        "SELECT 1 FROM index_withdrawn WHERE object = ?1",
        params![object],
        |_| Ok(()),
    )
    .optional()
    .map(|found| found.is_some())
    .map_err(db)
}

/// The object type a need reads the index of, if it reads one.
pub(crate) fn indexed_object(need: &StateNeed) -> Option<&ObjectTypeId> {
    match need {
        StateNeed::ByField { object, .. }
        | StateNeed::ByFields { object, .. }
        | StateNeed::IndexPage { object, .. }
        | StateNeed::PairPage { object, .. } => Some(object),
        _ => None,
    }
}

/// The rows that answer `need` on a type whose index is withdrawn: its records, read in full and
/// kept as the kernel's definition of the need keeps them.
pub(crate) fn scan_rows(
    conn: &Connection,
    object: &ObjectTypeId,
    need: &StateNeed,
) -> StoreResult<Vec<String>> {
    let rows = super::all_of(conn, object)?;
    let mut records = Vec::with_capacity(rows.len());
    for data in &rows {
        records.push(Arc::new(decode::<Record>(data, "record")?));
    }
    let keep: BTreeSet<RecordId> = strata_storage_api::need_by_scan(&records, need)
        .into_iter()
        .map(|record| record.id)
        .collect();
    Ok(rows
        .into_iter()
        .zip(&records)
        .filter(|(_, record)| keep.contains(&record.id))
        .map(|(data, _)| data)
        .collect())
}

pub(crate) fn withdraw(tx: &Transaction<'_>, object: &ObjectTypeId) -> StoreResult<()> {
    tx.execute(
        "INSERT INTO index_withdrawn (object) VALUES (?1) ON CONFLICT DO NOTHING",
        params![object.as_str()],
    )
    .map_err(db)?;
    Ok(())
}

/// Write the index and pair rows of every record of `object` again, and mark the index ready.
pub(crate) fn rebuild(tx: &Transaction<'_>, object: &ObjectTypeId) -> StoreResult<()> {
    let name = object.as_str();
    tx.execute("DELETE FROM record_index WHERE object = ?1", params![name])
        .map_err(db)?;
    tx.execute(
        "DELETE FROM record_pair_index WHERE object = ?1",
        params![name],
    )
    .map_err(db)?;
    let mut after = -1_i64;
    loop {
        let rows = select_strings(
            tx,
            "SELECT data FROM records WHERE object = ?1 AND id > ?2 ORDER BY id LIMIT ?3",
            &[&name, &after, &REBUILD_CHUNK],
        )?;
        for data in &rows {
            let record: Record = decode(data, "record")?;
            index_page::insert_rows(tx, &record)?;
            pair_index::write_rows(tx, &record)?;
            after = record.id.0 as i64;
        }
        if (rows.len() as i64) < REBUILD_CHUNK {
            break;
        }
    }
    tx.execute(
        "DELETE FROM index_withdrawn WHERE object = ?1",
        params![name],
    )
    .map_err(db)?;
    Ok(())
}

/// Move the records of `object` named in `ids` that the file holds to the archive. Their index,
/// pair and search rows go with the record row.
pub(crate) fn move_to_archive(
    tx: &Transaction<'_>,
    object: &ObjectTypeId,
    ids: &[RecordId],
) -> StoreResult<Vec<RecordId>> {
    let name = object.as_str();
    let mut moved = Vec::new();
    for id in ids {
        let row: Option<(i64, String)> = tx
            .query_row(
                "SELECT version, data FROM records WHERE object = ?1 AND id = ?2",
                params![name, id.0 as i64],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(db)?;
        let Some((version, data)) = row else {
            continue;
        };
        // The type's statistics count live records only (ST-4).
        crate::field_stats::delete(tx, object, id.0 as i64)?;
        tx.execute(
            "INSERT INTO archived_records (object, id, version, data) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (object, id) DO UPDATE SET version = excluded.version, data = excluded.data",
            params![name, id.0 as i64, version, data],
        )
        .map_err(db)?;
        tx.execute(
            "DELETE FROM records WHERE object = ?1 AND id = ?2",
            params![name, id.0 as i64],
        )
        .map_err(db)?;
        pair_index::delete_rows(tx, object, id.0)?;
        moved.push(*id);
    }
    Ok(moved)
}

pub(crate) fn archived(
    conn: &Connection,
    object: &ObjectTypeId,
    after: Option<RecordId>,
    limit: usize,
) -> StoreResult<Vec<Arc<Record>>> {
    select_strings(
        conn,
        "SELECT data FROM archived_records WHERE object = ?1 AND id > ?2 ORDER BY id LIMIT ?3",
        &[
            &object.as_str(),
            &after.map_or(-1_i64, |a| a.0 as i64),
            &(limit as i64),
        ],
    )?
    .iter()
    .map(|data| decode::<Record>(data, "archived record").map(Arc::new))
    .collect()
}

pub(crate) fn counts(conn: &Connection) -> StoreResult<Vec<(ObjectTypeId, u64)>> {
    let mut statement = conn
        .prepare("SELECT object, COUNT(*) FROM archived_records GROUP BY object ORDER BY object")
        .map_err(db)?;
    let rows = statement
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        .map_err(db)?;
    let mut out = Vec::new();
    for row in rows {
        let (object, count) = row.map_err(db)?;
        let object = ObjectTypeId::new(&object).map_err(|_| {
            strata_storage_api::StoreError::Corrupt(format!("archived object type {object}"))
        })?;
        out.push((object, count as u64));
    }
    Ok(out)
}

/// Replace archived records; refused whole when one of them is not archived.
pub(crate) fn replace(tx: &Transaction<'_>, records: &[Arc<Record>]) -> StoreResult<()> {
    for record in records {
        let changed = tx
            .execute(
                "UPDATE archived_records SET version = ?3, data = ?4 WHERE object = ?1 AND id = ?2",
                params![
                    record.object.as_str(),
                    record.id.0 as i64,
                    record.version as i64,
                    encode(&**record)
                ],
            )
            .map_err(db)?;
        if changed == 0 {
            return Err(strata_storage_api::StoreError::Invalid(format!(
                "record {} of {} is not archived",
                record.id, record.object
            )));
        }
    }
    Ok(())
}

pub(crate) fn delete(
    tx: &Transaction<'_>,
    object: &ObjectTypeId,
    ids: &[RecordId],
) -> StoreResult<u64> {
    let mut deleted = 0;
    for id in ids {
        deleted += tx
            .execute(
                "DELETE FROM archived_records WHERE object = ?1 AND id = ?2",
                params![object.as_str(), id.0 as i64],
            )
            .map_err(db)? as u64;
    }
    Ok(deleted)
}
