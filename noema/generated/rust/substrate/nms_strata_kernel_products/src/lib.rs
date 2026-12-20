#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_types_1::*;

pub fn k_strata_kernel_products_BUNDLE_INSTALL_83de7545(mut a0: u8) -> Arc<String> {
return k_strata_kernel_products_BUNDLE_INSTALL_83de7545_kd51613bf();
}

fn k_strata_kernel_products_BUNDLE_INSTALL_83de7545_kd51613bf__nm_init() -> Arc<String> {
return Arc::new(String::from("bundle-install"));
}

pub fn k_strata_kernel_products_BUNDLE_INSTALL_83de7545_kd51613bf() -> Arc<String> { __nm_konst(2184738167330157802u64, "k_strata_kernel_products_BUNDLE_INSTALL_83de7545_kd51613bf", k_strata_kernel_products_BUNDLE_INSTALL_83de7545_kd51613bf__nm_init) }

pub fn k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307(mut a0: u8) -> Arc<String> {
return k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307_ke4df9c17();
}

fn k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307_ke4df9c17__nm_init() -> Arc<String> {
return Arc::new(String::from("__staging"));
}

pub fn k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307_ke4df9c17() -> Arc<String> { __nm_konst(1580754678275034233u64, "k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307_ke4df9c17", k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307_ke4df9c17__nm_init) }

pub fn k_strata_kernel_products_get_a404526c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ProductId) -> Tstd_Option_a250239d {
let mut v_0: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>);
let mut r_2: Tstd_Option_a250239d = Tstd_Option_a250239d::__nm_zero();
{ let __nm_s = a0.f_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_2 = k_strata_kernel_products_get_a404526c_u_kfb69b474();
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
r_2 = k_std_map_get_a13c5efa_u(t_1, v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_kernel_products_get_a404526c_u_kfb69b474__nm_init() -> Tstd_Option_a250239d {
return Tstd_Option_a250239d { v: Arc::new(__nm_Tstd_Option_a250239d::C0) };
}

pub fn k_strata_kernel_products_get_a404526c_u_kfb69b474() -> Tstd_Option_a250239d { __nm_konst(4232776768312652931u64, "k_strata_kernel_products_get_a404526c_u_kfb69b474", k_strata_kernel_products_get_a404526c_u_kfb69b474__nm_init) }

pub fn k_strata_kernel_products_list_1dc62269(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_InstalledProduct>> {
let mut v_0: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_InstalledProduct>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_1 = k_strata_kernel_products_list_1dc62269_k54eb41b3();
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_values_9b75d126(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_products_list_1dc62269_k54eb41b3__nm_init() -> Arc<Vec<Tstrata_types_InstalledProduct>> {
return Arc::new(Vec::<Tstrata_types_InstalledProduct>::new());
}

pub fn k_strata_kernel_products_list_1dc62269_k54eb41b3() -> Arc<Vec<Tstrata_types_InstalledProduct>> { __nm_konst(13059118177223208226u64, "k_strata_kernel_products_list_1dc62269_k54eb41b3", k_strata_kernel_products_list_1dc62269_k54eb41b3__nm_init) }

