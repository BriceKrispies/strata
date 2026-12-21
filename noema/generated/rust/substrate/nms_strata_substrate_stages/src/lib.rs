#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
use nms_std_char_cyc_4::*;
use nms_std_cmp::*;
use nms_std_crypto::*;
use nms_std_eq::*;
use nms_std_f64::*;
use nms_std_int::*;
use nms_std_json::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_agents::*;
use nms_strata_kernel_aggregates::*;
use nms_strata_kernel_approvals::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_canon::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_declared_types::*;
use nms_strata_kernel_definitions::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_holds::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_json::*;
use nms_strata_kernel_json_de::*;
use nms_strata_kernel_json_de_types_1::*;
use nms_strata_kernel_json_de_types_2::*;
use nms_strata_kernel_json_de_types_3::*;
use nms_strata_kernel_json_decodes::*;
use nms_strata_kernel_json_str::*;
use nms_strata_kernel_json_types::*;
use nms_strata_kernel_ledger::*;
use nms_strata_kernel_ledger_policy::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_products::*;
use nms_strata_kernel_read::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_segments::*;
use nms_strata_kernel_settings::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_kernel_ui::*;
use nms_strata_substrate_bundle::*;
use nms_strata_substrate_json_cyc::*;
use nms_strata_substrate_project::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

#[derive(Clone)]
pub struct Tstrata_substrate_stages_Stage {
pub f_0: Arc<String>,
pub f_1: Arc<Vec<Tstrata_types_SchemaChange>>,
pub f_2: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>,
}

impl Tstrata_substrate_stages_Stage {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_stages_Stage { f_0: Arc::new(String::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_stages_StagePlan {
pub f_0: Arc<Vec<Tstrata_substrate_stages_Stage>>,
pub f_1: Tstrata_substrate_product_SegmentChanges,
}

impl Tstrata_substrate_stages_StagePlan {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_stages_StagePlan { f_0: Arc::new(Vec::new()), f_1: Tstrata_substrate_product_SegmentChanges { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } } }
}

pub fn k_strata_substrate_stages_staging_role_b2a884d3(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307(0u8);
return __nm_cat(a0, &*{t_0});
}

