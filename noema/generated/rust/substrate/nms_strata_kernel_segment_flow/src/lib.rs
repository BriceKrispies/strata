#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_definitions::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_read::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_segments::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_kernel_segments_Segment, mut a2: Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_1: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
t_0 = k_strata_kernel_segment_flow_subject_of_8ce58c8c_u_kb1e46e50();
t_1 = Tstrata_kernel_segments_Target { f_0: a1.f_0.clone(), f_1: a2, f_2: t_0 };
return k_strata_kernel_segments_locate_b6f1ef24_u(a1, a0, t_1);
}

fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_u_kb1e46e50__nm_init() -> Tstrata_kernel_segments_Locate {
return Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_u_kb1e46e50() -> Tstrata_kernel_segments_Locate { __nm_konst(833936400306377565u64, "k_strata_kernel_segment_flow_subject_of_8ce58c8c_u_kb1e46e50", k_strata_kernel_segment_flow_subject_of_8ce58c8c_u_kb1e46e50__nm_init) }

