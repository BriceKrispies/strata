#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_strata_types_1::*;

pub fn k_strata_kernel_products_BUNDLE_INSTALL_83de7545(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("bundle-install");
}

pub fn k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("__staging");
}

pub fn k_strata_kernel_products_get_a404526c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ProductId) -> Tstd_Option_a250239d {
let mut t_0: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut v_1: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_a250239d = Tstd_Option_a250239d::__nm_zero();
t_0 = a0.f_19.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_3 = Tstd_Option_a250239d { v: Arc::new(__nm_Tstd_Option_a250239d::C0) };
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_a13c5efa_u(t_2, v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_products_list_1dc62269(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_InstalledProduct>> {
let mut t_0: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut v_1: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_InstalledProduct>> = Arc::new(Vec::new());
t_0 = a0.f_19.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_InstalledProduct>::new());
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_9b75d126(v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

