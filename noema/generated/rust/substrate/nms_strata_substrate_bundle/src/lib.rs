#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_strata_types_1::*;

#[derive(Clone)]
pub enum __nm_Tstrata_substrate_bundle_PermissionSpec {
C0(Arc<String>),
C1(Tstrata_types_ObjectTypeId, Tstd_Set_ce3f58bf),
}
#[derive(Clone)]
pub struct Tstrata_substrate_bundle_PermissionSpec { pub v: Arc<__nm_Tstrata_substrate_bundle_PermissionSpec> }

impl Tstrata_substrate_bundle_PermissionSpec {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_bundle_PermissionSpec { v: Arc::new(__nm_Tstrata_substrate_bundle_PermissionSpec::C0(Arc::new(String::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_318929c7 {
C0(Tstrata_substrate_bundle_PermissionSpec),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_318929c7 { pub v: Arc<__nm_Tstrata_types_Result_318929c7> }

impl Tstrata_types_Result_318929c7 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C0(Tstrata_substrate_bundle_PermissionSpec { v: Arc::new(__nm_Tstrata_substrate_bundle_PermissionSpec::C0(Arc::new(String::new()))) })) } }
}

pub fn k_strata_substrate_bundle_PermissionSpec_p_f5501be8(mut a0: Tstrata_substrate_bundle_PermissionSpec) -> Tstrata_types_Permission {
let mut r_3: Tstrata_types_Permission;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_bundle_PermissionSpec::C0(__f0) => {
let mut v_0: Arc<String>;
v_0 = __f0;
r_3 = Tstrata_types_Permission { v: Arc::new(__nm_Tstrata_types_Permission::C0(v_0)) };
}
__nm_Tstrata_substrate_bundle_PermissionSpec::C1(__f0, __f1) => {
let mut v_1: Tstrata_types_ObjectTypeId;
let mut v_2: Tstd_Set_ce3f58bf;
v_1 = __f0;
v_2 = __f1;
r_3 = Tstrata_types_Permission { v: Arc::new(__nm_Tstrata_types_Permission::C1(v_1, v_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

