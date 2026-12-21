#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_strata_types_1::*;

pub fn k_strata_kernel_scoped_of_8d431571_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_types_ScopedRole>> {
let mut r_4: Arc<Vec<Tstrata_types_ScopedRole>>;
{ let __nm_s = a0.f_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_4 = k_strata_kernel_scoped_of_8d431571_u_k507a52e5();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
v_0 = __f0;
t_3 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_scoped_of_8d431571_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
r_4 = k_std_array_filter_718768e5_u(t_3, v_0);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

fn k_strata_kernel_scoped_of_8d431571_u_k507a52e5__nm_init() -> Arc<Vec<Tstrata_types_ScopedRole>> {
return Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}

pub fn k_strata_kernel_scoped_of_8d431571_u_k507a52e5() -> Arc<Vec<Tstrata_types_ScopedRole>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_scoped_of_8d431571_u_k507a52e5, k_strata_kernel_scoped_of_8d431571_u_k507a52e5__nm_init)) }

pub fn k_strata_kernel_scoped_of_8d431571_u_l_1(mut cp_2: Tstrata_types_PrincipalId, mut a0: Tstrata_types_ScopedRole) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_0, cp_2);
}

struct __nm_Ks {
k_strata_kernel_scoped_of_8d431571_u_k507a52e5: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_ScopedRole>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { k_strata_kernel_scoped_of_8d431571_u_k507a52e5: std::cell::RefCell::new(None), } }; }

