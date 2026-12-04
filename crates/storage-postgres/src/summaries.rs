//! Maintained summaries in a tenant schema (D-8707), as the SQLite adapter keeps them: one row per
//! summary and one per group, changed in the transaction of the commit that carries the change, and
//! loaded by `StateNeed::Summary`. The arithmetic is the kernel's ([`summary::merge_group`]).

use crate::migrations::Migration;
use crate::{db, decode, encode, get};
use postgres::Transaction;
use std::collections::BTreeMap;
use std::sync::Arc;
use strata_kernel::summary;
use strata_kernel::{
    SchemaVersion, SummaryChange, SummaryDelta, SummaryGroup, SummaryState, TenantState,
};
use strata_storage_api::StoreResult;

/// Tenant step 27: the maintained summaries.
pub(crate) const MIGRATION: Migration = Migration {
    version: 27,
    name: "maintained summaries",
    sql: r#"
    CREATE TABLE summaries (
        key     TEXT COLLATE "C" PRIMARY KEY,
        version BIGINT NOT NULL,
        ready   BOOLEAN NOT NULL
    );
    CREATE TABLE summary_groups (
        key   TEXT COLLATE "C" NOT NULL,
        grp   TEXT COLLATE "C" NOT NULL,
        data  TEXT NOT NULL,
        PRIMARY KEY (key, grp)
    );
    "#,
};

fn header(t: &mut Transaction<'_>, key: &str) -> StoreResult<Option<(u64, bool)>> {
    let row = t
        .query_opt(
            "SELECT version, ready FROM summaries WHERE key = $1",
            &[&key],
        )
        .map_err(db)?;
    row.map(|r| Ok((get::<i64>(&r, 0)? as u64, get::<bool>(&r, 1)?)))
        .transpose()
}

fn put_state(t: &mut Transaction<'_>, key: &str, state: &SummaryState) -> StoreResult<()> {
    t.execute("DELETE FROM summary_groups WHERE key = $1", &[&key])
        .map_err(db)?;
    t.execute(
        "INSERT INTO summaries (key, version, ready) VALUES ($1, $2, $3)
         ON CONFLICT (key) DO UPDATE SET version = excluded.version, ready = excluded.ready",
        &[&key, &(state.version.0 as i64), &state.ready],
    )
    .map_err(db)?;
    for (grp, group) in &state.groups {
        t.execute(
            "INSERT INTO summary_groups (key, grp, data) VALUES ($1, $2, $3)",
            &[&key, grp, &encode(group)],
        )
        .map_err(db)?;
    }
    Ok(())
}

/// Apply one summary change, with the schema at `in_force` (SCL-024).
pub(crate) fn apply(
    t: &mut Transaction<'_>,
    delta: &SummaryDelta,
    in_force: SchemaVersion,
) -> StoreResult<()> {
    let key = delta.summary.as_str();
    match &delta.change {
        SummaryChange::Drop => {
            t.execute("DELETE FROM summary_groups WHERE key = $1", &[&key])
                .map_err(db)?;
            t.execute("DELETE FROM summaries WHERE key = $1", &[&key])
                .map_err(db)?;
        }
        SummaryChange::Reset { ready } => put_state(
            t,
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
            put_state(t, key, &state)?;
        }
        SummaryChange::Groups(groups) => {
            if header(t, key)?.is_none() {
                return Ok(());
            }
            if delta.version != in_force {
                t.execute("UPDATE summaries SET ready = false WHERE key = $1", &[&key])
                    .map_err(db)?;
                return Ok(());
            }
            for change in groups {
                let grp = summary::group_id(&change.key);
                let held: Option<SummaryGroup> = t
                    .query_opt(
                        "SELECT data FROM summary_groups WHERE key = $1 AND grp = $2 FOR UPDATE",
                        &[&key, &grp],
                    )
                    .map_err(db)?
                    .map(|r| get::<String>(&r, 0))
                    .transpose()?
                    .map(|data| decode(&data, "summary group"))
                    .transpose()?;
                match summary::merge_group(held.as_ref(), change) {
                    Some(next) => t.execute(
                        "INSERT INTO summary_groups (key, grp, data) VALUES ($1, $2, $3)
                         ON CONFLICT (key, grp) DO UPDATE SET data = excluded.data",
                        &[&key, &grp, &encode(&next)],
                    ),
                    None => t.execute(
                        "DELETE FROM summary_groups WHERE key = $1 AND grp = $2",
                        &[&key, &grp],
                    ),
                }
                .map_err(db)?;
            }
        }
    }
    Ok(())
}

/// Answer `StateNeed::Summary`: the summary, when the schema holds it.
pub(crate) fn load(t: &mut Transaction<'_>, state: &mut TenantState, key: &str) -> StoreResult<()> {
    let Some((version, ready)) = header(t, key)? else {
        return Ok(());
    };
    let mut groups = BTreeMap::new();
    for row in t
        .query(
            "SELECT grp, data FROM summary_groups WHERE key = $1",
            &[&key],
        )
        .map_err(db)?
    {
        let grp: String = get(&row, 0)?;
        let data: String = get(&row, 1)?;
        groups.insert(grp, decode::<SummaryGroup>(&data, "summary group")?);
    }
    state.summaries.get_or_insert_with(BTreeMap::new).insert(
        key.to_string(),
        Arc::new(SummaryState {
            version: SchemaVersion(version),
            ready,
            groups,
        }),
    );
    Ok(())
}

/// Every summary, for a complete load.
pub(crate) fn load_all(t: &mut Transaction<'_>, state: &mut TenantState) -> StoreResult<()> {
    let keys: Vec<String> = t
        .query("SELECT key FROM summaries ORDER BY key", &[])
        .map_err(db)?
        .iter()
        .map(|r| get::<String>(r, 0))
        .collect::<StoreResult<_>>()?;
    for key in keys {
        load(t, state, &key)?;
    }
    Ok(())
}

/// Put back the summaries a snapshot holds, and only those (a restore).
pub(crate) fn restore(t: &mut Transaction<'_>, state: &TenantState) -> StoreResult<()> {
    t.execute("DELETE FROM summary_groups", &[]).map_err(db)?;
    t.execute("DELETE FROM summaries", &[]).map_err(db)?;
    for (key, held) in state.summaries.iter().flatten() {
        put_state(t, key, held)?;
    }
    Ok(())
}
