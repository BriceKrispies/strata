#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_strata_types_1::*;

pub fn k_strata_kernel_products_BUNDLE_INSTALL_83de7545(mut a0: u8) -> Arc<String> {
return __nm_t0fb710b07809f247();
}

pub fn k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307(mut a0: u8) -> Arc<String> {
return __nm_tab74ddec6d4a4bfe();
}

pub fn k_strata_kernel_products_get_a404526c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ProductId) -> Tstd_Option_a250239d {
let mut r_2: Tstd_Option_a250239d;
{ let __nm_s = a0.f_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_2 = __nm_c42125d62ed727c68();
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
let mut v_0: Tstd_Map_876041ad;
let mut t_1: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>;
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

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Tstd_Option_fa0a2375, mut a2: Tstd_Option_19a690c6) -> Arc<String> {
let mut r_4: Arc<String>;
let mut x_5: Arc<String>;
let mut r_7: Arc<String>;
let mut x_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_4 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerOwner;
let mut r_3: Arc<String>;
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_1: Tstrata_types_PrincipalId;
v_1 = __f0;
r_3 = __nm_cat(__nm_t8fdd342d9ccd7e56(), &*{v_1.f_0});
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
let mut v_2: Tstrata_types_LedgerPoolName;
v_2 = __f0;
r_3 = __nm_cat(__nm_t8032d2daa86a44df(), &*{v_2.f_0});
}
_ => {
__nm_trap();
}
}
}
r_4 = r_3;
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_7 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
let mut v_6: Tstrata_types_LedgerScope;
v_6 = __f0;
r_7 = v_6.f_0;
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
t_9 = __nm_cat(a0.f_0, &*{"#"});
t_10 = __nm_cat(t_9, &*{x_5});
t_11 = __nm_cat(t_10, &*{"#"});
return __nm_cat(t_11, &*{x_8});
}

pub fn k_strata_kernel_products_list_1dc62269(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_InstalledProduct>> {
let mut r_1: Arc<Vec<Tstrata_types_InstalledProduct>>;
{ let __nm_s = a0.f_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_1 = k_strata_kernel_products_list_1dc62269_k54eb41b3();
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
let mut v_0: Tstd_Map_876041ad;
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

pub fn k_strata_kernel_products_list_1dc62269_k54eb41b3() -> Arc<Vec<Tstrata_types_InstalledProduct>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_products_list_1dc62269_k54eb41b3, k_strata_kernel_products_list_1dc62269_k54eb41b3__nm_init)) }

struct __nm_Ks {
__nm_c42125d62ed727c68: std::cell::RefCell<Option<Tstd_Option_a250239d>>,
__nm_t0fb710b07809f247: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8032d2daa86a44df: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8fdd342d9ccd7e56: std::cell::RefCell<Option<Arc<String>>>,
__nm_tab74ddec6d4a4bfe: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_products_list_1dc62269_k54eb41b3: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_InstalledProduct>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c42125d62ed727c68: std::cell::RefCell::new(None), __nm_t0fb710b07809f247: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t8032d2daa86a44df: std::cell::RefCell::new(None), __nm_t8fdd342d9ccd7e56: std::cell::RefCell::new(None), __nm_tab74ddec6d4a4bfe: std::cell::RefCell::new(None), k_strata_kernel_products_list_1dc62269_k54eb41b3: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c42125d62ed727c68() -> Tstd_Option_a250239d { __NM_KS.with(|k| __nm_kget(&k.__nm_c42125d62ed727c68, || Tstd_Option_a250239d { v: Arc::new(__nm_Tstd_Option_a250239d::C0) })) }
#[inline]
fn __nm_t0fb710b07809f247() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0fb710b07809f247, || Arc::new(String::from("bundle-install")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t8032d2daa86a44df() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8032d2daa86a44df, || Arc::new(String::from("pool:")))) }
#[inline]
fn __nm_t8fdd342d9ccd7e56() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8fdd342d9ccd7e56, || Arc::new(String::from("principal:")))) }
#[inline]
fn __nm_tab74ddec6d4a4bfe() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tab74ddec6d4a4bfe, || Arc::new(String::from("__staging")))) }

