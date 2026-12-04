//! Bulk jobs and the archive tier in a tenant database (D-8712, D-8713), as in the SQLite adapter.
//!
//! `index_withdrawn` lists the object types whose record index a bulk job withdrew: a commit writes
//! no `record_index` or `record_pair_index` row for their records, and every need that would read
//! those rows is answered from the records of the type ([`strata_storage_api::need_by_scan`]).
//! `archived_records` holds the records moved out of the tenant state; no load reads it.

use crate::{all_of, db, decode, encode, get, index_page, pair_index, select_strings};
use postgres::Transaction;
use std::collections::BTreeSet;
use std::sync::Arc;
use strata_kernel::{ObjectTypeId, Record, RecordId, StateNeed};
use strata_storage_api::{StoreError, StoreResult};

/// The tenant migration that adds both tables.
pub(crate) const TIERS_SQL: &str = r#"
    CREATE TABLE index_withdrawn (
        object TEXT COLLATE "C" PRIMARY KEY
    );
    CREATE TABLE archived_records (
        object  TEXT COLLATE "C" NOT NULL,
        id      BIGINT NOT NULL,
        version BIGINT NOT NULL,
        data    TEXT NOT NULL,
        PRIMARY KEY (object, id)
    );
    "#;

/// Records read at a time while an index is rebuilt.
const REBUILD_CHUNK: i64 = 5_000;

pub(crate) fn withdrawn(t: &mut Transaction<'_>) -> StoreResult<BTreeSet<String>> {
    Ok(
        select_strings(t, "SELECT object FROM index_withdrawn", &[])?
            .into_iter()
            .collect(),
    )
}

pub(crate) fn is_withdrawn(t: &mut Transaction<'_>, object: &str) -> StoreResult<bool> {
    let row = t
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM index_withdrawn WHERE object = $1)",
            &[&object],
        )
        .map_err(db)?;
    get(&row, 0)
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

/// The rows that answer `need` on a type whose index is withdrawn.
pub(crate) fn scan_rows(
    t: &mut Transaction<'_>,
    object: &ObjectTypeId,
    need: &StateNeed,
) -> StoreResult<Vec<String>> {
    let rows = all_of(t, object)?;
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

pub(crate) fn withdraw(t: &mut Transaction<'_>, object: &ObjectTypeId) -> StoreResult<()> {
    t.execute(
        "INSERT INTO index_withdrawn (object) VALUES ($1) ON CONFLICT DO NOTHING",
        &[&object.as_str()],
    )
    .map_err(db)?;
    Ok(())
}

/// Write the index and pair rows of every record of `object` again, and mark the index ready.
pub(crate) fn rebuild(t: &mut Transaction<'_>, object: &ObjectTypeId) -> StoreResult<()> {
    let name = object.as_str();
    t.execute("DELETE FROM record_index WHERE object = $1", &[&name])
        .map_err(db)?;
    t.execute("DELETE FROM record_pair_index WHERE object = $1", &[&name])
        .map_err(db)?;
    let mut after = -1_i64;
    loop {
        let rows = select_strings(
            t,
            "SELECT data FROM records WHERE object = $1 AND id > $2 ORDER BY id LIMIT $3",
            &[&name, &after, &REBUILD_CHUNK],
        )?;
        for data in &rows {
            let record: Record = decode(data, "record")?;
            index_page::insert_rows(t, &record)?;
            pair_index::write_rows(t, &record)?;
            after = record.id.0 as i64;
        }
        if (rows.len() as i64) < REBUILD_CHUNK {
            break;
        }
    }
    t.execute("DELETE FROM index_withdrawn WHERE object = $1", &[&name])
        .map_err(db)?;
    Ok(())
}

/// Move the records of `object` named in `ids` that the tenant holds to the archive.
pub(crate) fn move_to_archive(
    t: &mut Transaction<'_>,
    object: &ObjectTypeId,
    ids: &[RecordId],
) -> StoreResult<Vec<RecordId>> {
    let name = object.as_str();
    let mut moved = Vec::new();
    for id in ids {
        let row_id = id.0 as i64;
        // The type's statistics count live records only (ST-4); a record not held counts nothing.
        crate::field_stats::delete(t, object, row_id)?;
        let rows = t
            .query(
                "DELETE FROM records WHERE object = $1 AND id = $2 RETURNING version, data",
                &[&name, &row_id],
            )
            .map_err(db)?;
        let Some(row) = rows.first() else {
            continue;
        };
        let version: i64 = get(row, 0)?;
        let data: String = get(row, 1)?;
        t.execute(
            "INSERT INTO archived_records (object, id, version, data) VALUES ($1, $2, $3, $4)
             ON CONFLICT (object, id) DO UPDATE SET version = EXCLUDED.version, data = EXCLUDED.data",
            &[&name, &row_id, &version, &data],
        )
        .map_err(db)?;
        pair_index::delete_rows(t, object, id.0)?;
        moved.push(*id);
    }
    Ok(moved)
}

pub(crate) fn archived(
    t: &mut Transaction<'_>,
    object: &ObjectTypeId,
    after: Option<RecordId>,
    limit: usize,
) -> StoreResult<Vec<Arc<Record>>> {
    let after: i64 = after.map_or(-1_i64, |a| a.0 as i64);
    let limit: i64 = limit as i64;
    select_strings(
        t,
        "SELECT data FROM archived_records WHERE object = $1 AND id > $2 ORDER BY id LIMIT $3",
        &[&object.as_str(), &after, &limit],
    )?
    .iter()
    .map(|data| decode::<Record>(data, "archived record").map(Arc::new))
    .collect()
}

pub(crate) fn counts(t: &mut Transaction<'_>) -> StoreResult<Vec<(ObjectTypeId, u64)>> {
    let rows = t
        .query(
            "SELECT object, COUNT(*) FROM archived_records GROUP BY object ORDER BY object",
            &[],
        )
        .map_err(db)?;
    let mut out = Vec::new();
    for row in &rows {
        let object: String = get(row, 0)?;
        let count: i64 = get(row, 1)?;
        let object = ObjectTypeId::new(&object)
            .map_err(|_| StoreError::Corrupt(format!("archived object type {object}")))?;
        out.push((object, count as u64));
    }
    Ok(out)
}

/// Replace archived records; refused whole when one of them is not archived.
pub(crate) fn replace(t: &mut Transaction<'_>, records: &[Arc<Record>]) -> StoreResult<()> {
    for record in records {
        let id = record.id.0 as i64;
        let version = record.version as i64;
        let changed = t
            .execute(
                "UPDATE archived_records SET version = $3, data = $4 WHERE object = $1 AND id = $2",
                &[&record.object.as_str(), &id, &version, &encode(&**record)],
            )
            .map_err(db)?;
        if changed == 0 {
            return Err(StoreError::Invalid(format!(
                "record {} of {} is not archived",
                record.id, record.object
            )));
        }
    }
    Ok(())
}

pub(crate) fn delete(
    t: &mut Transaction<'_>,
    object: &ObjectTypeId,
    ids: &[RecordId],
) -> StoreResult<u64> {
    let mut deleted = 0;
    for id in ids {
        let id = id.0 as i64;
        deleted += t
            .execute(
                "DELETE FROM archived_records WHERE object = $1 AND id = $2",
                &[&object.as_str(), &id],
            )
            .map_err(db)?;
    }
    Ok(deleted)
}
