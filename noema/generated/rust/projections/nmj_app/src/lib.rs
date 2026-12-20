#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmj_rt::*;
pub use nmj_std::*;
pub use nmj_strata::*;

pub fn nm_export_feed__Consumer__typed_rows(mut a0: Tstrata_projections_feed_Consumer, mut a1: Tstrata_projections_typed_Shape) -> Arc<Vec<Arc<Vec<Tstrata_projections_typed_Cell>>>> {
return k_strata_projections_feed_Consumer_typed_r_b9807f86_u(a0, a1);
}

pub fn nm_export_feed__digest(mut a0: Tstd_Map_1be38b83) -> Arc<String> {
return k_strata_projections_feed_digest_eb3f03ad(a0);
}

pub fn nm_export_projection__BuildStatus__as_str(mut a0: Tstrata_projections_projection_BuildStatus) -> Arc<String> {
return k_strata_projections_projection_BuildStatu_33bcf6a9(a0);
}

pub fn nm_export_report__is_ready(mut a0: Tstrata_projections_projection_BuildStatus) -> u8 {
return k_strata_projections_report_is_ready_0557affe(a0);
}

pub fn nm_export_typed__Shape__hash(mut a0: Tstrata_projections_typed_Shape) -> Arc<String> {
return k_strata_projections_typed_Shape_hash_e2413512(a0);
}


/// The guards of a root call (WG-6874): the host sets the fuel before each call of the program.
pub use nmj_rt::{__nm_guard_begin, __nm_guard_left, __nm_lazy_sweep};
