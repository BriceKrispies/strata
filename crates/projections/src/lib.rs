//! Typed projections, paged report jobs and the per-tenant warehouse feed (D-8709, D-8710,
//! D-8711, D-8443).
//!
//! The three share one SQLite connection beside the tenant store ([`ProjectionDb`]): a projection
//! is a typed table per object type, a report job snapshots a projection into a table of its own
//! and pages through it, and the feed keeps its sequence state there.
//!
//! - [`projection`]: a typed table per object type with its pair indexes, kept in the commit
//!   (exact) or fed from the event log (lag bound), stamped by (generation nonce, revision). A new
//!   version is built beside the old one, page by page with a recorded position, and switched by a
//!   ready commit.
//! - [`report`]: report definitions as tenant metadata, run as paged jobs with checkpoints over a
//!   snapshot pinned to a stamp, stored with an expiry, exported as CSV, and scheduled as digests.
//! - [`feed`]: one row per committed change, sequenced by (epoch, revision, index), with
//!   tombstones for erasure and a marker for each restore, written to a sink and applied by a
//!   consumer that is idempotent under redelivery.

mod access;
pub mod bulk;
pub mod feed;
pub mod projection;
pub mod report;
pub mod typed;

// The bridge to the crate's Noema emission (noema/core/swap.py).
mod nm_bridge;

pub use projection::{Mode, ProjectionDb, ProjectionDef};

use std::fmt;
use strata_kernel::StateRevision;
use strata_storage_api::StoreError;

/// The pair a projection, a report pin or a feed position is stamped with: the generation nonce
/// of the store and the revision reflected. A revision alone is not enough: a restore can bring
/// back an earlier revision with other records, and it always draws a new nonce.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stamp {
    pub nonce: u128,
    pub revision: StateRevision,
}

impl Stamp {
    pub fn nonce_text(&self) -> String {
        crate::nm_bridge::of(&crate::nm_bridge::call(|| {
            nmj_app::nm_export_Stamp__nonce_text(crate::nm_bridge::to(self))
        }))
    }
}

pub(crate) fn parse_nonce(text: &str) -> Result<u128> {
    u128::from_str_radix(text, 16).map_err(|e| Error::Corrupt(format!("nonce {text}: {e}")))
}

/// Why a projection, report or feed call did not answer.
#[derive(Debug)]
pub enum Error {
    /// The tenant store failed.
    Store(StoreError),
    /// The projection database failed.
    Sql(rusqlite::Error),
    /// The request was refused: `code` is stable, `detail` says why.
    Refused { code: &'static str, detail: String },
    /// Stored projection data could not be read back.
    Corrupt(String),
}

impl Error {
    pub fn refused(code: &'static str, detail: impl Into<String>) -> Self {
        Error::Refused {
            code,
            detail: detail.into(),
        }
    }

    /// The refusal code, when this is a refusal.
    pub fn code(&self) -> Option<&'static str> {
        match self {
            Error::Refused { code, .. } => Some(code),
            _ => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Store(e) => write!(f, "store: {e}"),
            Error::Sql(e) => write!(f, "projection database: {e}"),
            Error::Refused { code, detail } => write!(f, "{code}: {detail}"),
            Error::Corrupt(d) => write!(f, "corrupt projection data: {d}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<StoreError> for Error {
    fn from(e: StoreError) -> Self {
        Error::Store(e)
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Sql(e)
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Corrupt(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
