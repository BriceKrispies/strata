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
let mut r_2: Tstd_Option_a250239d;
{ let __nm_s = a0.f_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_2 = k_strata_kernel_products_get_a404526c_u_kfb69b474();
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

fn k_strata_kernel_products_get_a404526c_u_kfb69b474__nm_init() -> Tstd_Option_a250239d {
return Tstd_Option_a250239d { v: Arc::new(__nm_Tstd_Option_a250239d::C0) };
}

pub fn k_strata_kernel_products_get_a404526c_u_kfb69b474() -> Tstd_Option_a250239d { __nm_konst(4232776768312652931u64, "k_strata_kernel_products_get_a404526c_u_kfb69b474", k_strata_kernel_products_get_a404526c_u_kfb69b474__nm_init) }

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Tstd_Option_fa0a2375, mut a2: Tstd_Option_19a690c6) -> Arc<String> {
let mut r_6: Arc<String>;
let mut x_7: Arc<String>;
let mut r_9: Arc<String>;
let mut x_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_6 = k_strata_kernel_products_ledger_limit_id_935b7f60_u_k9f55f19e();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerOwner;
let mut r_5: Arc<String>;
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_1: Tstrata_types_PrincipalId;
let mut t_2: Arc<String>;
v_1 = __f0;
t_2 = k_strata_kernel_products_ledger_limit_id_935b7f60_u_k727b5b26();
r_5 = __nm_cat(t_2, &*{v_1.f_0});
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
let mut v_3: Tstrata_types_LedgerPoolName;
let mut t_4: Arc<String>;
v_3 = __f0;
t_4 = k_strata_kernel_products_ledger_limit_id_935b7f60_u_kf0dffef3();
r_5 = __nm_cat(t_4, &*{v_3.f_0});
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_9 = k_strata_kernel_products_ledger_limit_id_935b7f60_u_k9f55f19e();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
let mut v_8: Tstrata_types_LedgerScope;
v_8 = __f0;
r_9 = v_8.f_0;
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = k_strata_kernel_products_ledger_limit_id_935b7f60_u_kdc1c6548();
t_12 = __nm_cat(a0.f_0, &*{t_11});
t_13 = __nm_cat(t_12, &*{x_7});
t_14 = k_strata_kernel_products_ledger_limit_id_935b7f60_u_kdc1c6548();
t_15 = __nm_cat(t_13, &*{t_14});
return __nm_cat(t_15, &*{x_10});
}

fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_k727b5b26__nm_init() -> Arc<String> {
return Arc::new(String::from("principal:"));
}

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_k727b5b26() -> Arc<String> { __nm_konst(2128555973222982792u64, "k_strata_kernel_products_ledger_limit_id_935b7f60_u_k727b5b26", k_strata_kernel_products_ledger_limit_id_935b7f60_u_k727b5b26__nm_init) }

fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_k9f55f19e__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_k9f55f19e() -> Arc<String> { __nm_konst(13926339840005340688u64, "k_strata_kernel_products_ledger_limit_id_935b7f60_u_k9f55f19e", k_strata_kernel_products_ledger_limit_id_935b7f60_u_k9f55f19e__nm_init) }

fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_kdc1c6548__nm_init() -> Arc<String> {
return Arc::new(String::from("#"));
}

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_kdc1c6548() -> Arc<String> { __nm_konst(4369504359704178859u64, "k_strata_kernel_products_ledger_limit_id_935b7f60_u_kdc1c6548", k_strata_kernel_products_ledger_limit_id_935b7f60_u_kdc1c6548__nm_init) }

fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_kf0dffef3__nm_init() -> Arc<String> {
return Arc::new(String::from("pool:"));
}

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u_kf0dffef3() -> Arc<String> { __nm_konst(17000850405823207549u64, "k_strata_kernel_products_ledger_limit_id_935b7f60_u_kf0dffef3", k_strata_kernel_products_ledger_limit_id_935b7f60_u_kf0dffef3__nm_init) }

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

pub fn k_strata_kernel_products_list_1dc62269_k54eb41b3() -> Arc<Vec<Tstrata_types_InstalledProduct>> { __nm_konst(13059118177223208226u64, "k_strata_kernel_products_list_1dc62269_k54eb41b3", k_strata_kernel_products_list_1dc62269_k54eb41b3__nm_init) }

