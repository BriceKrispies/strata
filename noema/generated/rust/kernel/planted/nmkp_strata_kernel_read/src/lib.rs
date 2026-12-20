#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_int::*;
use nmkp_std_set::*;
use nmkp_std_str_cyc_1::*;
use nmkp_std_str_cyc_2::*;
use nmkp_std_str_cyc_3::*;
use nmkp_std_str_cyc_4::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_automation::*;
use nmkp_strata_kernel_debug::*;
use nmkp_strata_kernel_expr_cyc::*;
use nmkp_strata_kernel_intent::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_model_core::*;
use nmkp_strata_kernel_schema::*;
use nmkp_strata_kernel_scoped::*;
use nmkp_strata_kernel_state::*;
use nmkp_strata_kernel_types::*;
use nmkp_strata_types::*;

pub fn k_strata_kernel_read_visible_in_a16c2a52_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_3: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_6: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_7: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_8: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_9: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_10: u8 = 0u8;
let mut v_11: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_15: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_16: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a0.f_0.clone();
t_2 = t_0.f_5.clone();
t_3 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_4 = a2.f_1.clone();
t_5 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_4)) };
t_6 = k_strata_kernel_rules_Subject_stored_2b30de6e(a2);
t_7 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
t_8 = k_strata_kernel_rules_authorize_needing_68404312_u(t_1, t_2, a1, a3, t_3, t_5, t_6, t_7);
t_9 = t_8.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_10 = t_8.f_0.clone();
r_16 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_10)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_11 = __f0.clone();
t_12 = t_8.f_0.clone();
if (t_12) != 0 {
t_13 = t_8.f_0.clone();
r_15 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_13)) };
} else {
t_14 = k_strata_kernel_rules_insufficient_f1fa08ec(v_11);
r_15 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_14)) };
}
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

