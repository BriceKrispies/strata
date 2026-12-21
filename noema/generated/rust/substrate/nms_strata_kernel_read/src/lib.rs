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
use nms_std_eq::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_read_visible_in_a16c2a52_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_TenantSchema;
let mut t_1: Tstrata_types_Action;
let mut t_2: Tstrata_types_Resource;
let mut t_3: Tstrata_kernel_rules_Subject;
let mut t_4: Tstd_Option_af2ab5ca;
let mut t_5: Tstd_Tuple3_77dd2460;
let mut r_9: Tstrata_types_Result_c4a3b3f7;
t_0 = a0.f_0.f_5.clone();
t_1 = __nm_cd8553772cad69445();
t_2 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.f_1.clone())) };
t_3 = k_strata_kernel_rules_Subject_stored_2b30de6e(a2);
t_4 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0.clone())) };
t_5 = k_strata_kernel_rules_authorize_needing_68404312_u(a0.f_0, t_0, a1, a3, t_1, t_2, t_3, t_4);
{ let __nm_s = t_5.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_9 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_5.f_0)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_6: Tstrata_types_StateNeed;
let mut r_8: Tstrata_types_Result_c4a3b3f7;
v_6 = __f0;
if (t_5.f_0.clone()) != 0 {
r_8 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_5.f_0)) };
} else {
let mut t_7: Tstrata_types_DomainError;
t_7 = k_strata_kernel_rules_insufficient_f1fa08ec(v_6);
r_8 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_7)) };
}
r_9 = r_8;
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

struct __nm_Ks {
__nm_cd8553772cad69445: std::cell::RefCell<Option<Tstrata_types_Action>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_cd8553772cad69445: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_cd8553772cad69445() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cd8553772cad69445, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) })) }

