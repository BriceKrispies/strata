#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_char_cyc_4::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_aggregates_cyc_1::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_definitions::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_segments_cyc_1::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_segments_Referencing_need_ca28391b(mut a0: Tstrata_kernel_segments_Referencing) -> Tstrata_types_StateNeed {
let mut t_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = a0.f_2.clone();
t_2 = a0.f_3.clone();
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_2)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_0, t_1, t_3)) };
}

