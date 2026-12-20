#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmj_rt::*;
pub use nmj_std::*;
pub use nmj_strata::*;

pub fn nm_export_Stamp__nonce_text(mut a0: Tstrata_projections_Stamp) -> Arc<str> {
return k_strata_projections_Stamp_nonce_text_7706b46f(a0);
}

pub fn nm_export_feed__Consumer__current(mut a0: Tstrata_projections_feed_Consumer) -> Tstd_Map_1be38b83 {
return k_strata_projections_feed_Consumer_current_09c2d33c(a0);
}

pub fn nm_export_feed__Consumer__typed_rows(mut a0: Tstrata_projections_feed_Consumer, mut a1: Tstrata_projections_typed_Shape) -> Arc<Vec<Arc<Vec<Tstrata_projections_typed_Cell>>>> {
return k_strata_projections_feed_Consumer_typed_r_b9807f86_u(a0, a1);
}

pub fn nm_export_feed__FeedRow__record(mut a0: Tstrata_projections_feed_FeedRow) -> Tstd_Option_f8e46209 {
return k_strata_projections_feed_FeedRow_record_447dc6af(a0);
}

pub fn nm_export_feed__digest(mut a0: Tstd_Map_1be38b83) -> Arc<str> {
return k_strata_projections_feed_digest_eb3f03ad(a0);
}

pub fn nm_export_projection__Build__table(mut a0: Tstrata_projections_projection_Build) -> Arc<str> {
return k_strata_projections_projection_Build_tabl_a33d78d6(a0);
}

pub fn nm_export_report__csv(mut a0: Tstrata_projections_report_ReportDef, mut a1: Tstrata_projections_report_ReportResult) -> Arc<str> {
return k_strata_projections_report_csv_caa21272_u(a0, a1);
}

pub fn nm_export_report__is_ready(mut a0: Tstrata_projections_projection_BuildStatus) -> u8 {
return k_strata_projections_report_is_ready_0557affe(a0);
}

pub fn nm_export_typed__Cell__as_int(mut a0: Tstrata_projections_typed_Cell) -> Tstd_Option_960e8fd3 {
return k_strata_projections_typed_Cell_as_int_6df918a3(a0);
}

pub fn nm_export_typed__Shape__column(mut a0: Tstrata_projections_typed_Shape, mut a1: Arc<str>) -> Tstd_Option_ce99f817 {
return k_strata_projections_typed_Shape_column_8cc36546_u(a0, a1);
}

pub fn nm_export_typed__Shape__column_name(mut a0: Tstrata_projections_typed_Shape, mut a1: Big) -> Arc<str> {
return k_strata_projections_typed_Shape_column_na_632b2b3e_u(a0, a1);
}

pub fn nm_export_typed__Shape__hash(mut a0: Tstrata_projections_typed_Shape) -> Arc<str> {
return k_strata_projections_typed_Shape_hash_e2413512(a0);
}

pub fn nm_export_typed__Shape__of(mut a0: Tstrata_types_ObjectTypeDef) -> Tstrata_projections_typed_Shape {
return k_strata_projections_typed_Shape_of_a67aaa92(a0);
}

pub fn nm_export_typed__Shape__position(mut a0: Tstrata_projections_typed_Shape, mut a1: Arc<str>) -> Tstd_Option_fe180200 {
return k_strata_projections_typed_Shape_position_6a7c673c_u(a0, a1);
}

pub fn nm_export_typed__Shape__row(mut a0: Tstrata_projections_typed_Shape, mut a1: Tstrata_types_Record) -> Arc<Vec<Tstrata_projections_typed_Cell>> {
return k_strata_projections_typed_Shape_row_40981159_u(a0, a1);
}

pub fn nm_export_typed__Shape__width(mut a0: Tstrata_projections_typed_Shape) -> Big {
return k_strata_projections_typed_Shape_width_67da1677(a0);
}

pub fn nm_export_typed__cell_of(mut a0: Tstrata_projections_typed_ColumnKind, mut a1: Tstrata_types_Value) -> Tstrata_projections_typed_Cell {
return k_strata_projections_typed_cell_of_f8134662_u(a0, a1);
}


/// The guards of a root call (WG-6874): the host sets the fuel before each call of the program.
pub use nmj_rt::{__nm_guard_begin, __nm_guard_left, __nm_lazy_sweep};
