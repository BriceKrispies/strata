//! Maintained summaries in a tenant file (D-8707): one row per summary and one per group, changed in
//! the transaction of the commit that carries the change, and loaded by `Need::Summary`.
//!
//! A change of groups is added to the stored rows one group at a time, so a commit rewrites only
//! the groups its records fall in. The arithmetic is the kernel's ([`summary::merge_group`]).

use super::{db, decode, encode};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use std::collections::BTreeMap;
use std::sync::Arc;
use strata_kernel::summary;
use strata_kernel::{
    SchemaVersion, SummaryChange, SummaryDelta, SummaryGroup, SummaryState, TenantState,
};
use strata_runtime::sqlite::Migration;
use strata_storage_api::StoreResult;

/// The tenant migration step that lays out the summaries; steps are only ever appended.
pub(crate) const MIGRATION: Migration = Migration {
    version: 25,
    name: "maintained summaries",
    sql: "
    CREATE TABLE summaries (
        key     TEXT PRIMARY KEY,
        version INTEGER NOT NULL,
        ready   INTEGER NOT NULL
    );
    CREATE TABLE summary_groups (
        key   TEXT NOT NULL,
        grp   TEXT NOT NULL,
        data  TEXT NOT NULL,
        PRIMARY KEY (key, grp)
    );
    ",
};

fn header(tx: &Connection, key: &str) -> StoreResult<Option<(u64, bool)>> {
    tx.query_row(
        "SELECT version, ready FROM summaries WHERE key = ?1",
        params![key],
        |r| Ok((r.get::<_, i64>(0)? as u64, r.get::<_, i64>(1)? != 0)),
    )
    .optional()
    .map_err(db)
}

fn put_state(tx: &Transaction<'_>, key: &str, state: &SummaryState) -> StoreResult<()> {
    tx.execute("DELETE FROM summary_groups WHERE key = ?1", params![key])
        .map_err(db)?;
    tx.execute(
        "INSERT INTO summaries (key, version, ready) VALUES (?1, ?2, ?3)
         ON CONFLICT (key) DO UPDATE SET version = excluded.version, ready = excluded.ready",
        params![key, state.version.0 as i64, i64::from(state.ready)],
    )
    .map_err(db)?;
    for (grp, group) in &state.groups {
        tx.execute(
            "INSERT INTO summary_groups (key, grp, data) VALUES (?1, ?2, ?3)",
            params![key, grp, encode(group)],
        )
        .map_err(db)?;
    }
    Ok(())
}

/// Apply one summary change, with the schema at `in_force` (SCL-024).
pub(crate) fn apply(
    tx: &Transaction<'_>,
    delta: &SummaryDelta,
    in_force: SchemaVersion,
) -> StoreResult<()> {
    let key = delta.summary.as_str();
    match &delta.change {
        SummaryChange::Drop => {
            tx.execute("DELETE FROM summary_groups WHERE key = ?1", params![key])
                .map_err(db)?;
            tx.execute("DELETE FROM summaries WHERE key = ?1", params![key])
                .map_err(db)?;
        }
        SummaryChange::Reset { ready } => put_state(
            tx,
            key,
            &SummaryState {
                version: in_force,
                ready: *ready,
                groups: BTreeMap::new(),
            },
        )?,
        SummaryChange::Replace(state) => {
            let mut state = SummaryState::clone(state);
            state.ready = state.ready && state.version == in_force;
            put_state(tx, key, &state)?;
        }
        SummaryChange::Groups(groups) => {
            if header(tx, key)?.is_none() {
                return Ok(());
            }
            if delta.version != in_force {
                tx.execute(
                    "UPDATE summaries SET ready = 0 WHERE key = ?1",
                    params![key],
                )
                .map_err(db)?;
                return Ok(());
            }
            for change in groups {
                let grp = summary::group_id(&change.key);
                let held: Option<SummaryGroup> = tx
                    .query_row(
                        "SELECT data FROM summary_groups WHERE key = ?1 AND grp = ?2",
                        params![key, grp],
                        |r| r.get::<_, String>(0),
                    )
                    .optional()
                    .map_err(db)?
                    .map(|data| decode(&data, "summary group"))
                    .transpose()?;
                match summary::merge_group(held.as_ref(), change) {
                    Some(next) => tx.execute(
                        "INSERT INTO summary_groups (key, grp, data) VALUES (?1, ?2, ?3)
                         ON CONFLICT (key, grp) DO UPDATE SET data = excluded.data",
                        params![key, grp, encode(&next)],
                    ),
                    None => tx.execute(
                        "DELETE FROM summary_groups WHERE key = ?1 AND grp = ?2",
                        params![key, grp],
                    ),
                }
                .map_err(db)?;
            }
        }
    }
    Ok(())
}

fn read(tx: &Connection, key: &str) -> StoreResult<Option<SummaryState>> {
    let Some((version, ready)) = header(tx, key)? else {
        return Ok(None);
    };
    let mut stmt = tx
        .prepare("SELECT grp, data FROM summary_groups WHERE key = ?1")
        .map_err(db)?;
    let rows = stmt
        .query_map(params![key], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .map_err(db)?;
    let mut groups = BTreeMap::new();
    for row in rows {
        let (grp, data) = row.map_err(db)?;
        groups.insert(grp, decode::<SummaryGroup>(&data, "summary group")?);
    }
    Ok(Some(SummaryState {
        version: SchemaVersion(version),
        ready,
        groups,
    }))
}

/// Answer `Need::Summary`: the summary, when the file holds it.
pub(crate) fn load(tx: &Connection, state: &mut TenantState, key: &str) -> StoreResult<()> {
    if let Some(held) = read(tx, key)? {
        state
            .summaries
            .get_or_insert_with(BTreeMap::new)
            .insert(key.to_string(), Arc::new(held));
    }
    Ok(())
}

/// Every summary, for a complete load.
pub(crate) fn load_all(tx: &Connection, state: &mut TenantState) -> StoreResult<()> {
    let keys: Vec<String> = {
        let mut stmt = tx
            .prepare("SELECT key FROM summaries ORDER BY key")
            .map_err(db)?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(db)?;
        rows.collect::<Result<_, _>>().map_err(db)?
    };
    for key in keys {
        load(tx, state, &key)?;
    }
    Ok(())
}

/// Put back the summaries a snapshot holds, and only those (a restore).
pub(crate) fn restore(tx: &Transaction<'_>, state: &TenantState) -> StoreResult<()> {
    tx.execute("DELETE FROM summary_groups", []).map_err(db)?;
    tx.execute("DELETE FROM summaries", []).map_err(db)?;
    for (key, held) in state.summaries.iter().flatten() {
        put_state(tx, key, held)?;
    }
    Ok(())
}
