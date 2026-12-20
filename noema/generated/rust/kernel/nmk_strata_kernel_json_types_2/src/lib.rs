#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_json_types_LedgerAccount_bf28ea76(mut a0: Tstrata_types_LedgerAccount) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_5: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<dyn Fn(Tstrata_types_LedgerPeriodTotal) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerPeriodTotal| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPeriodTotal) -> Tstrata_types_Json>);
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_36: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<dyn Fn(Tstrata_types_LedgerBucket) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerBucket| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerBucket) -> Tstrata_types_Json>);
let mut t_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_47: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_LedgerAccount_bf28ea76_kaf1b5047();
t_3 = k_strata_kernel_json_types_LedgerAccountId_d0f590bd(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_json_types_LedgerAccount_bf28ea76_kf127b548();
t_8 = k_strata_kernel_json_types_LedgerOwner_9fcaea3f(v_5);
r_9 = k_std_map_insert_a965dc39_u(t_6, x_4, t_7, t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_LedgerAccount_bf28ea76_k19200c56();
t_13 = k_strata_kernel_json_types_LedgerUnit_249374ef(a0.f_2);
x_14 = k_std_map_insert_a965dc39_u(t_11, x_10, t_12, t_13);
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_LedgerAccount_bf28ea76_kbd243afa();
t_17 = k_strata_kernel_json_types_LedgerScope_03c7b463(a0.f_3);
x_18 = k_std_map_insert_a965dc39_u(t_15, x_14, t_16, t_17);
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_strata_kernel_json_types_LedgerAccount_bf28ea76_ke790ec2a();
t_21 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(a0.f_4);
x_22 = k_std_map_insert_a965dc39_u(t_19, x_18, t_20, t_21);
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_24 = k_strata_kernel_json_types_LedgerAccount_bf28ea76_kc157b7f1();
t_25 = k_strata_kernel_json_u64_08c95e84(a0.f_5);
x_26 = k_std_map_insert_a965dc39_u(t_23, x_22, t_24, t_25);
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_types_LedgerAccount_bf28ea76_k4fa1a4d4();
t_29 = k_strata_kernel_json_types_Timestamp_85bf3549(a0.f_6);
x_30 = k_std_map_insert_a965dc39_u(t_27, x_26, t_28, t_29);
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_json_types_LedgerAccount_bf28ea76_kdd225852();
t_33 = { (Arc::new(move |_a0: Tstrata_types_LedgerPeriodTotal| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPeriodTotal) -> Tstrata_types_Json>) };
t_34 = k_strata_kernel_json_array_d5c5f0b0_u(t_33, a0.f_7);
x_35 = k_std_map_insert_a965dc39_u(t_31, x_30, t_32, t_34);
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3b775134::C0 => {
r_41 = x_35;
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
v_36 = __f0;
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_LedgerAccount_bf28ea76_k448da9e0();
t_39 = { (Arc::new(move |_a0: Tstrata_types_LedgerBucket| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerBucket_8697a800(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerBucket) -> Tstrata_types_Json>) };
t_40 = k_strata_kernel_json_array_1b77d195_u(t_39, v_36);
r_41 = k_std_map_insert_a965dc39_u(t_37, x_35, t_38, t_40);
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_47 = x_42;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_43 = __f0;
t_44 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_45 = k_strata_kernel_json_types_LedgerAccount_bf28ea76_k9a8c330e();
t_46 = k_strata_kernel_json_str_a5e0b490(v_43);
r_47 = k_std_map_insert_a965dc39_u(t_44, x_42, t_45, t_46);
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_48)) };
}

fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_k19200c56__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_k19200c56() -> Arc<String> { __nm_konst(18099470752701751449u64, "k_strata_kernel_json_types_LedgerAccount_bf28ea76_k19200c56", k_strata_kernel_json_types_LedgerAccount_bf28ea76_k19200c56__nm_init) }

fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_k448da9e0__nm_init() -> Arc<String> {
return Arc::new(String::from("buckets"));
}

pub fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_k448da9e0() -> Arc<String> { __nm_konst(406689681631867264u64, "k_strata_kernel_json_types_LedgerAccount_bf28ea76_k448da9e0", k_strata_kernel_json_types_LedgerAccount_bf28ea76_k448da9e0__nm_init) }

fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_k4fa1a4d4__nm_init() -> Arc<String> {
return Arc::new(String::from("opened_at"));
}

pub fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_k4fa1a4d4() -> Arc<String> { __nm_konst(5142509463808913560u64, "k_strata_kernel_json_types_LedgerAccount_bf28ea76_k4fa1a4d4", k_strata_kernel_json_types_LedgerAccount_bf28ea76_k4fa1a4d4__nm_init) }

fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_k9a8c330e__nm_init() -> Arc<String> {
return Arc::new(String::from("head_hash"));
}

pub fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_k9a8c330e() -> Arc<String> { __nm_konst(17840253481411267058u64, "k_strata_kernel_json_types_LedgerAccount_bf28ea76_k9a8c330e", k_strata_kernel_json_types_LedgerAccount_bf28ea76_k9a8c330e__nm_init) }

fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_kaf1b5047__nm_init() -> Arc<String> {
return Arc::new(String::from("account"));
}

pub fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_kaf1b5047() -> Arc<String> { __nm_konst(16097806098746733725u64, "k_strata_kernel_json_types_LedgerAccount_bf28ea76_kaf1b5047", k_strata_kernel_json_types_LedgerAccount_bf28ea76_kaf1b5047__nm_init) }

fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_kbd243afa__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_kbd243afa() -> Arc<String> { __nm_konst(10289838500323991222u64, "k_strata_kernel_json_types_LedgerAccount_bf28ea76_kbd243afa", k_strata_kernel_json_types_LedgerAccount_bf28ea76_kbd243afa__nm_init) }

fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_kc157b7f1__nm_init() -> Arc<String> {
return Arc::new(String::from("last_sequence"));
}

pub fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_kc157b7f1() -> Arc<String> { __nm_konst(5504062588845216891u64, "k_strata_kernel_json_types_LedgerAccount_bf28ea76_kc157b7f1", k_strata_kernel_json_types_LedgerAccount_bf28ea76_kc157b7f1__nm_init) }

fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_kdd225852__nm_init() -> Arc<String> {
return Arc::new(String::from("periods"));
}

pub fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_kdd225852() -> Arc<String> { __nm_konst(360006663601818590u64, "k_strata_kernel_json_types_LedgerAccount_bf28ea76_kdd225852", k_strata_kernel_json_types_LedgerAccount_bf28ea76_kdd225852__nm_init) }

fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_ke790ec2a__nm_init() -> Arc<String> {
return Arc::new(String::from("balance"));
}

pub fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_ke790ec2a() -> Arc<String> { __nm_konst(4704642089162318138u64, "k_strata_kernel_json_types_LedgerAccount_bf28ea76_ke790ec2a", k_strata_kernel_json_types_LedgerAccount_bf28ea76_ke790ec2a__nm_init) }

fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_kf127b548__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_json_types_LedgerAccount_bf28ea76_kf127b548() -> Arc<String> { __nm_konst(3380812750729924531u64, "k_strata_kernel_json_types_LedgerAccount_bf28ea76_kf127b548", k_strata_kernel_json_types_LedgerAccount_bf28ea76_kf127b548__nm_init) }

pub fn k_strata_kernel_json_types_LedgerBucket_8697a800(mut a0: Tstrata_types_LedgerBucket) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_LedgerBucket_8697a800_k42620ed9();
t_3 = k_strata_kernel_json_types_Timestamp_85bf3549(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_LedgerBucket_8697a800_k2fc7fa77();
t_7 = k_strata_kernel_json_u64_08c95e84(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

fn k_strata_kernel_json_types_LedgerBucket_8697a800_k2fc7fa77__nm_init() -> Arc<String> {
return Arc::new(String::from("remaining"));
}

pub fn k_strata_kernel_json_types_LedgerBucket_8697a800_k2fc7fa77() -> Arc<String> { __nm_konst(13883968704607648657u64, "k_strata_kernel_json_types_LedgerBucket_8697a800_k2fc7fa77", k_strata_kernel_json_types_LedgerBucket_8697a800_k2fc7fa77__nm_init) }

fn k_strata_kernel_json_types_LedgerBucket_8697a800_k42620ed9__nm_init() -> Arc<String> {
return Arc::new(String::from("period_start"));
}

pub fn k_strata_kernel_json_types_LedgerBucket_8697a800_k42620ed9() -> Arc<String> { __nm_konst(6926381227868592895u64, "k_strata_kernel_json_types_LedgerBucket_8697a800_k42620ed9", k_strata_kernel_json_types_LedgerBucket_8697a800_k42620ed9__nm_init) }

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675(mut a0: Tstrata_types_LedgerEntry) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_31: u64 = 0u64;
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_47: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_54: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_LedgerEntry_31f45675_k5ab0167d();
t_3 = k_strata_kernel_json_types_LedgerAccountId_d0f590bd(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_LedgerEntry_31f45675_kb15c4e50();
t_7 = k_strata_kernel_json_u64_08c95e84(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_LedgerEntry_31f45675_k82510336();
t_11 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_LedgerEntry_31f45675_k5905f80f();
t_15 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, t_14, t_15);
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_json_types_LedgerEntry_31f45675_k78a2ffb5();
t_19 = k_strata_kernel_json_str_a5e0b490(a0.f_4);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, t_18, t_19);
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_25 = x_20;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_json_types_LedgerEntry_31f45675_k7ae02f3b();
t_24 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_21);
r_25 = k_std_map_insert_a965dc39_u(t_22, x_20, t_23, t_24);
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_types_LedgerEntry_31f45675_k24799c70();
t_29 = k_strata_kernel_json_types_Timestamp_85bf3549(a0.f_6);
x_30 = k_std_map_insert_a965dc39_u(t_27, x_26, t_28, t_29);
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_35 = x_30;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_31 = __f0;
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = k_strata_kernel_json_types_LedgerEntry_31f45675_k701df1c5();
t_34 = k_strata_kernel_json_u64_08c95e84(v_31);
r_35 = k_std_map_insert_a965dc39_u(t_32, x_30, t_33, t_34);
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_41 = x_36;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_37 = __f0;
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = k_strata_kernel_json_types_LedgerEntry_31f45675_k180fd014();
t_40 = k_strata_kernel_json_str_a5e0b490(v_37);
r_41 = k_std_map_insert_a965dc39_u(t_38, x_36, t_39, t_40);
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_47 = x_42;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_43 = __f0;
t_44 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_45 = k_strata_kernel_json_types_LedgerEntry_31f45675_kaf90ec6d();
t_46 = k_strata_kernel_json_str_a5e0b490(v_43);
r_47 = k_std_map_insert_a965dc39_u(t_44, x_42, t_45, t_46);
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
{ let __nm_s = a0.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_53 = x_48;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_49 = __f0;
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = k_strata_kernel_json_types_LedgerEntry_31f45675_k31ed9072();
t_52 = k_strata_kernel_json_str_a5e0b490(v_49);
r_53 = k_std_map_insert_a965dc39_u(t_50, x_48, t_51, t_52);
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_54)) };
}

fn k_strata_kernel_json_types_LedgerEntry_31f45675_k180fd014__nm_init() -> Arc<String> {
return Arc::new(String::from("transaction"));
}

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675_k180fd014() -> Arc<String> { __nm_konst(10729464252784911451u64, "k_strata_kernel_json_types_LedgerEntry_31f45675_k180fd014", k_strata_kernel_json_types_LedgerEntry_31f45675_k180fd014__nm_init) }

fn k_strata_kernel_json_types_LedgerEntry_31f45675_k24799c70__nm_init() -> Arc<String> {
return Arc::new(String::from("at"));
}

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675_k24799c70() -> Arc<String> { __nm_konst(11739979316252637785u64, "k_strata_kernel_json_types_LedgerEntry_31f45675_k24799c70", k_strata_kernel_json_types_LedgerEntry_31f45675_k24799c70__nm_init) }

fn k_strata_kernel_json_types_LedgerEntry_31f45675_k31ed9072__nm_init() -> Arc<String> {
return Arc::new(String::from("hash"));
}

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675_k31ed9072() -> Arc<String> { __nm_konst(18294897958116965545u64, "k_strata_kernel_json_types_LedgerEntry_31f45675_k31ed9072", k_strata_kernel_json_types_LedgerEntry_31f45675_k31ed9072__nm_init) }

fn k_strata_kernel_json_types_LedgerEntry_31f45675_k5905f80f__nm_init() -> Arc<String> {
return Arc::new(String::from("idempotency_key"));
}

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675_k5905f80f() -> Arc<String> { __nm_konst(11410374267547754820u64, "k_strata_kernel_json_types_LedgerEntry_31f45675_k5905f80f", k_strata_kernel_json_types_LedgerEntry_31f45675_k5905f80f__nm_init) }

fn k_strata_kernel_json_types_LedgerEntry_31f45675_k5ab0167d__nm_init() -> Arc<String> {
return Arc::new(String::from("account"));
}

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675_k5ab0167d() -> Arc<String> { __nm_konst(11576092661290380917u64, "k_strata_kernel_json_types_LedgerEntry_31f45675_k5ab0167d", k_strata_kernel_json_types_LedgerEntry_31f45675_k5ab0167d__nm_init) }

fn k_strata_kernel_json_types_LedgerEntry_31f45675_k701df1c5__nm_init() -> Arc<String> {
return Arc::new(String::from("corrects"));
}

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675_k701df1c5() -> Arc<String> { __nm_konst(14296697841077967666u64, "k_strata_kernel_json_types_LedgerEntry_31f45675_k701df1c5", k_strata_kernel_json_types_LedgerEntry_31f45675_k701df1c5__nm_init) }

fn k_strata_kernel_json_types_LedgerEntry_31f45675_k78a2ffb5__nm_init() -> Arc<String> {
return Arc::new(String::from("reason"));
}

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675_k78a2ffb5() -> Arc<String> { __nm_konst(12835965079863573917u64, "k_strata_kernel_json_types_LedgerEntry_31f45675_k78a2ffb5", k_strata_kernel_json_types_LedgerEntry_31f45675_k78a2ffb5__nm_init) }

fn k_strata_kernel_json_types_LedgerEntry_31f45675_k7ae02f3b__nm_init() -> Arc<String> {
return Arc::new(String::from("caused_by"));
}

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675_k7ae02f3b() -> Arc<String> { __nm_konst(10719887372301234414u64, "k_strata_kernel_json_types_LedgerEntry_31f45675_k7ae02f3b", k_strata_kernel_json_types_LedgerEntry_31f45675_k7ae02f3b__nm_init) }

fn k_strata_kernel_json_types_LedgerEntry_31f45675_k82510336__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675_k82510336() -> Arc<String> { __nm_konst(8214322390415107225u64, "k_strata_kernel_json_types_LedgerEntry_31f45675_k82510336", k_strata_kernel_json_types_LedgerEntry_31f45675_k82510336__nm_init) }

fn k_strata_kernel_json_types_LedgerEntry_31f45675_kaf90ec6d__nm_init() -> Arc<String> {
return Arc::new(String::from("previous_hash"));
}

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675_kaf90ec6d() -> Arc<String> { __nm_konst(668544697311104829u64, "k_strata_kernel_json_types_LedgerEntry_31f45675_kaf90ec6d", k_strata_kernel_json_types_LedgerEntry_31f45675_kaf90ec6d__nm_init) }

fn k_strata_kernel_json_types_LedgerEntry_31f45675_kb15c4e50__nm_init() -> Arc<String> {
return Arc::new(String::from("sequence"));
}

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675_kb15c4e50() -> Arc<String> { __nm_konst(10585997156734471117u64, "k_strata_kernel_json_types_LedgerEntry_31f45675_kb15c4e50", k_strata_kernel_json_types_LedgerEntry_31f45675_kb15c4e50__nm_init) }

pub fn k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a(mut a0: Tstrata_types_LedgerPeriodTotal) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k1930de37();
t_3 = k_strata_kernel_json_types_LedgerPeriod_d7e465da(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k200c31c4();
t_7 = k_strata_kernel_json_types_Timestamp_85bf3549(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k1872a1a9();
t_11 = k_strata_kernel_json_u64_08c95e84(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

fn k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k1872a1a9__nm_init() -> Arc<String> {
return Arc::new(String::from("credits"));
}

pub fn k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k1872a1a9() -> Arc<String> { __nm_konst(13761002527519350234u64, "k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k1872a1a9", k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k1872a1a9__nm_init) }

fn k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k1930de37__nm_init() -> Arc<String> {
return Arc::new(String::from("period"));
}

pub fn k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k1930de37() -> Arc<String> { __nm_konst(5282159185162059554u64, "k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k1930de37", k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k1930de37__nm_init) }

fn k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k200c31c4__nm_init() -> Arc<String> {
return Arc::new(String::from("start"));
}

pub fn k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k200c31c4() -> Arc<String> { __nm_konst(16958227209413594008u64, "k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k200c31c4", k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a_k200c31c4__nm_init) }

pub fn k_strata_kernel_json_types_LedgerState_01c146f8(mut a0: Tstrata_types_LedgerState) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_4: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstrata_types_Json>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json>);
let mut t_11: Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_LedgerEntry>>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Json>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json>);
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_LedgerState_01c146f8_kb083ba0d();
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_4 = { (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerAccount_bf28ea76(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstrata_types_Json>) };
t_5 = k_strata_kernel_json_map_dd8c1396_u(t_3, t_4, a0.f_0);
x_6 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_LedgerState_01c146f8_kc634a1cc();
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerEntry_31f45675(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json>) };
t_11 = k_strata_kernel_json_array_65029e43(t_10);
t_12 = k_strata_kernel_json_map_8b013ffe_u(t_9, t_11, a0.f_1);
x_13 = k_std_map_insert_a965dc39_u(t_7, x_6, t_8, t_12);
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_19 = x_13;
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_14 = __f0;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_LedgerState_01c146f8_kf4391d64();
t_17 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerLimit_529a8119(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json>) };
t_18 = k_strata_kernel_json_array_2469ccc9_u(t_17, v_14);
r_19 = k_std_map_insert_a965dc39_u(t_15, x_13, t_16, t_18);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
}

fn k_strata_kernel_json_types_LedgerState_01c146f8_kb083ba0d__nm_init() -> Arc<String> {
return Arc::new(String::from("accounts"));
}

pub fn k_strata_kernel_json_types_LedgerState_01c146f8_kb083ba0d() -> Arc<String> { __nm_konst(3578006256936108378u64, "k_strata_kernel_json_types_LedgerState_01c146f8_kb083ba0d", k_strata_kernel_json_types_LedgerState_01c146f8_kb083ba0d__nm_init) }

fn k_strata_kernel_json_types_LedgerState_01c146f8_kc634a1cc__nm_init() -> Arc<String> {
return Arc::new(String::from("entries"));
}

pub fn k_strata_kernel_json_types_LedgerState_01c146f8_kc634a1cc() -> Arc<String> { __nm_konst(6269951505874232749u64, "k_strata_kernel_json_types_LedgerState_01c146f8_kc634a1cc", k_strata_kernel_json_types_LedgerState_01c146f8_kc634a1cc__nm_init) }

fn k_strata_kernel_json_types_LedgerState_01c146f8_kf4391d64__nm_init() -> Arc<String> {
return Arc::new(String::from("limits"));
}

pub fn k_strata_kernel_json_types_LedgerState_01c146f8_kf4391d64() -> Arc<String> { __nm_konst(9512358085615084576u64, "k_strata_kernel_json_types_LedgerState_01c146f8_kf4391d64", k_strata_kernel_json_types_LedgerState_01c146f8_kf4391d64__nm_init) }

pub fn k_strata_kernel_json_types_SettingOverride_baaa2e05(mut a0: Tstrata_types_SettingOverride) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_SettingOverride_baaa2e05_k2db8aaa5();
t_3 = k_strata_kernel_json_types_SettingId_1233f38a(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_SettingOverride_baaa2e05_k1dd97c90();
t_7 = k_strata_kernel_json_types_SettingLevel_3fd15606(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_SettingOverride_baaa2e05_ka61b02dc();
t_11 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_SettingOverride_baaa2e05_kb89ef32e();
t_15 = k_strata_kernel_json_types_Value_9f8198f0(a0.f_3);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, t_14, t_15);
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_json_types_SettingOverride_baaa2e05_kab2b488c();
t_19 = k_strata_kernel_json_u64_08c95e84(a0.f_4);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, t_18, t_19);
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_types_SettingOverride_baaa2e05_kd16d17c8();
t_23 = k_strata_kernel_json_types_PrincipalId_5e3136ca(a0.f_5);
x_24 = k_std_map_insert_a965dc39_u(t_21, x_20, t_22, t_23);
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_types_SettingOverride_baaa2e05_k98ccdc73();
t_27 = k_strata_kernel_json_types_Timestamp_85bf3549(a0.f_6);
x_28 = k_std_map_insert_a965dc39_u(t_25, x_24, t_26, t_27);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_28)) };
}

fn k_strata_kernel_json_types_SettingOverride_baaa2e05_k98ccdc73__nm_init() -> Arc<String> {
return Arc::new(String::from("set_at"));
}

pub fn k_strata_kernel_json_types_SettingOverride_baaa2e05_k98ccdc73() -> Arc<String> { __nm_konst(12947577117719579034u64, "k_strata_kernel_json_types_SettingOverride_baaa2e05_k98ccdc73", k_strata_kernel_json_types_SettingOverride_baaa2e05_k98ccdc73__nm_init) }

fn k_strata_kernel_json_types_SettingOverride_baaa2e05_kab2b488c__nm_init() -> Arc<String> {
return Arc::new(String::from("revision"));
}

pub fn k_strata_kernel_json_types_SettingOverride_baaa2e05_kab2b488c() -> Arc<String> { __nm_konst(4711291328422845170u64, "k_strata_kernel_json_types_SettingOverride_baaa2e05_kab2b488c", k_strata_kernel_json_types_SettingOverride_baaa2e05_kab2b488c__nm_init) }

fn k_strata_kernel_json_types_SettingOverride_baaa2e05_kd16d17c8__nm_init() -> Arc<String> {
return Arc::new(String::from("set_by"));
}

pub fn k_strata_kernel_json_types_SettingOverride_baaa2e05_kd16d17c8() -> Arc<String> { __nm_konst(1303234274943440254u64, "k_strata_kernel_json_types_SettingOverride_baaa2e05_kd16d17c8", k_strata_kernel_json_types_SettingOverride_baaa2e05_kd16d17c8__nm_init) }

pub fn k_strata_kernel_json_types_SettingValues_84d3cfc5(mut a0: Tstrata_types_SettingValues) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_4: Arc<dyn Fn(Tstrata_types_SettingOverride) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SettingOverride| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingOverride) -> Tstrata_types_Json>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Json>);
let mut t_10: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_SettingValues_84d3cfc5_k594bbade();
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_4 = { (Arc::new(move |_a0: Tstrata_types_SettingOverride| -> Tstrata_types_Json { k_strata_kernel_json_types_SettingOverride_baaa2e05(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingOverride) -> Tstrata_types_Json>) };
t_5 = k_strata_kernel_json_map_b6153c7a_u(t_3, t_4, a0.f_0);
x_6 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_SettingValues_84d3cfc5_kd56e105f();
t_9 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Tstrata_types_Json { k_strata_kernel_json_types_SettingId_1233f38a(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Json>) };
t_10 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_11 = k_strata_kernel_json_map_6fc1ca34_u(t_9, t_10, a0.f_1);
x_12 = k_std_map_insert_a965dc39_u(t_7, x_6, t_8, t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_SummaryCount_7b88332b(mut a0: Tstrata_types_SummaryCount) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_SummaryCount_7b88332b_k0992b1ad();
t_3 = k_strata_kernel_json_types_Value_9f8198f0(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_SummaryCount_7b88332b_k73bd0e6e();
t_7 = k_strata_kernel_json_i64_7274323c(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

fn k_strata_kernel_json_types_SummaryCount_7b88332b_k0992b1ad__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_json_types_SummaryCount_7b88332b_k0992b1ad() -> Arc<String> { __nm_konst(14578781336644093795u64, "k_strata_kernel_json_types_SummaryCount_7b88332b_k0992b1ad", k_strata_kernel_json_types_SummaryCount_7b88332b_k0992b1ad__nm_init) }

fn k_strata_kernel_json_types_SummaryCount_7b88332b_k73bd0e6e__nm_init() -> Arc<String> {
return Arc::new(String::from("count"));
}

pub fn k_strata_kernel_json_types_SummaryCount_7b88332b_k73bd0e6e() -> Arc<String> { __nm_konst(15937995440247911284u64, "k_strata_kernel_json_types_SummaryCount_7b88332b_k73bd0e6e", k_strata_kernel_json_types_SummaryCount_7b88332b_k73bd0e6e__nm_init) }

pub fn k_strata_kernel_json_types_SummaryGroup_b3b28b43(mut a0: Tstrata_types_SummaryGroup) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<dyn Fn(Tstrata_types_SummaryCount) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SummaryCount| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryCount) -> Tstrata_types_Json>);
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_SummaryGroup_b3b28b43_kcd662f01();
t_3 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_4 = k_strata_kernel_json_array_36516a42_u(t_3, a0.f_0);
x_5 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_4);
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_json_types_SummaryGroup_b3b28b43_ke9082fe2();
t_8 = k_strata_kernel_json_i64_7274323c(a0.f_1);
x_9 = k_std_map_insert_a965dc39_u(t_6, x_5, t_7, t_8);
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_types_SummaryGroup_b3b28b43_k4e3c053a();
t_12 = k_strata_kernel_json_i64_7274323c(a0.f_2);
x_13 = k_std_map_insert_a965dc39_u(t_10, x_9, t_11, t_12);
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_SummaryGroup_b3b28b43_kdd771b30();
t_16 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, t_15, t_16);
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_json_types_SummaryGroup_b3b28b43_ka20785eb();
t_20 = { (Arc::new(move |_a0: Tstrata_types_SummaryCount| -> Tstrata_types_Json { k_strata_kernel_json_types_SummaryCount_7b88332b(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryCount) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_array_3bc20e29_u(t_20, a0.f_4);
x_22 = k_std_map_insert_a965dc39_u(t_18, x_17, t_19, t_21);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_22)) };
}

fn k_strata_kernel_json_types_SummaryGroup_b3b28b43_k4e3c053a__nm_init() -> Arc<String> {
return Arc::new(String::from("valued"));
}

pub fn k_strata_kernel_json_types_SummaryGroup_b3b28b43_k4e3c053a() -> Arc<String> { __nm_konst(11810120615704420734u64, "k_strata_kernel_json_types_SummaryGroup_b3b28b43_k4e3c053a", k_strata_kernel_json_types_SummaryGroup_b3b28b43_k4e3c053a__nm_init) }

fn k_strata_kernel_json_types_SummaryGroup_b3b28b43_ka20785eb__nm_init() -> Arc<String> {
return Arc::new(String::from("values"));
}

pub fn k_strata_kernel_json_types_SummaryGroup_b3b28b43_ka20785eb() -> Arc<String> { __nm_konst(1566258375814098820u64, "k_strata_kernel_json_types_SummaryGroup_b3b28b43_ka20785eb", k_strata_kernel_json_types_SummaryGroup_b3b28b43_ka20785eb__nm_init) }

fn k_strata_kernel_json_types_SummaryGroup_b3b28b43_kcd662f01__nm_init() -> Arc<String> {
return Arc::new(String::from("key"));
}

pub fn k_strata_kernel_json_types_SummaryGroup_b3b28b43_kcd662f01() -> Arc<String> { __nm_konst(9612143994299485145u64, "k_strata_kernel_json_types_SummaryGroup_b3b28b43_kcd662f01", k_strata_kernel_json_types_SummaryGroup_b3b28b43_kcd662f01__nm_init) }

fn k_strata_kernel_json_types_SummaryGroup_b3b28b43_kdd771b30__nm_init() -> Arc<String> {
return Arc::new(String::from("sum"));
}

pub fn k_strata_kernel_json_types_SummaryGroup_b3b28b43_kdd771b30() -> Arc<String> { __nm_konst(10968307776533821819u64, "k_strata_kernel_json_types_SummaryGroup_b3b28b43_kdd771b30", k_strata_kernel_json_types_SummaryGroup_b3b28b43_kdd771b30__nm_init) }

fn k_strata_kernel_json_types_SummaryGroup_b3b28b43_ke9082fe2__nm_init() -> Arc<String> {
return Arc::new(String::from("count"));
}

pub fn k_strata_kernel_json_types_SummaryGroup_b3b28b43_ke9082fe2() -> Arc<String> { __nm_konst(5479140550555804600u64, "k_strata_kernel_json_types_SummaryGroup_b3b28b43_ke9082fe2", k_strata_kernel_json_types_SummaryGroup_b3b28b43_ke9082fe2__nm_init) }

pub fn k_strata_kernel_json_types_SummaryState_ce10c7fe(mut a0: Tstrata_types_SummaryState) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_12: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstrata_types_Json>);
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_SummaryState_ce10c7fe_k0347ba5d();
t_3 = k_strata_kernel_json_types_SchemaVersion_8fb9bf5b(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_SummaryState_ce10c7fe_kdc458651();
t_7 = k_strata_kernel_json_bool_34b91b0e(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_SummaryState_ce10c7fe_k8597d3e0();
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_12 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstrata_types_Json { k_strata_kernel_json_types_SummaryGroup_b3b28b43(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstrata_types_Json>) };
t_13 = k_strata_kernel_json_map_8c8a3c50_u(t_11, t_12, a0.f_2);
x_14 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_13);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_14)) };
}

fn k_strata_kernel_json_types_SummaryState_ce10c7fe_k0347ba5d__nm_init() -> Arc<String> {
return Arc::new(String::from("version"));
}

pub fn k_strata_kernel_json_types_SummaryState_ce10c7fe_k0347ba5d() -> Arc<String> { __nm_konst(8331052562517984268u64, "k_strata_kernel_json_types_SummaryState_ce10c7fe_k0347ba5d", k_strata_kernel_json_types_SummaryState_ce10c7fe_k0347ba5d__nm_init) }

fn k_strata_kernel_json_types_SummaryState_ce10c7fe_k8597d3e0__nm_init() -> Arc<String> {
return Arc::new(String::from("groups"));
}

pub fn k_strata_kernel_json_types_SummaryState_ce10c7fe_k8597d3e0() -> Arc<String> { __nm_konst(3307624389551601311u64, "k_strata_kernel_json_types_SummaryState_ce10c7fe_k8597d3e0", k_strata_kernel_json_types_SummaryState_ce10c7fe_k8597d3e0__nm_init) }

fn k_strata_kernel_json_types_SummaryState_ce10c7fe_kdc458651__nm_init() -> Arc<String> {
return Arc::new(String::from("ready"));
}

pub fn k_strata_kernel_json_types_SummaryState_ce10c7fe_kdc458651() -> Arc<String> { __nm_konst(15138170249427318216u64, "k_strata_kernel_json_types_SummaryState_ce10c7fe_kdc458651", k_strata_kernel_json_types_SummaryState_ce10c7fe_kdc458651__nm_init) }

pub fn k_strata_kernel_json_types_TenantState_92d187fb(mut a0: Tstrata_types_TenantState) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>);
let mut t_28: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_29: Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Set_a4e5261e| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json>);
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>);
let mut t_35: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Json>);
let mut t_36: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>| -> Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json>>);
let mut t_37: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Record| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>);
let mut t_38: Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Map_b6bfd7da| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json>);
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_41: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_47: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_48: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_51: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_53: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_57: Arc<dyn Fn(Tstrata_types_SummaryState) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SummaryState| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> Tstrata_types_Json>);
let mut t_58: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_60: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantState_92d187fb_kc92e9c9e();
t_3 = k_strata_kernel_json_types_TenantId_1c4d85bb(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantState_92d187fb_k5cf44dba();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_TenantState_92d187fb_k82a78e4c();
t_11 = k_strata_kernel_json_types_StateRevision_b16367cb(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_TenantState_92d187fb_k63df9610();
t_15 = k_strata_kernel_json_u64_08c95e84(a0.f_3);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, t_14, t_15);
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_json_types_TenantState_92d187fb_k892446f6();
t_19 = k_strata_kernel_json_u64_08c95e84(a0.f_4);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, t_18, t_19);
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_types_TenantState_92d187fb_k8764b1fc();
t_23 = k_strata_kernel_json_types_TenantSchema_3b2bf19f(a0.f_5);
x_24 = k_std_map_insert_a965dc39_u(t_21, x_20, t_22, t_23);
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_types_TenantState_92d187fb_ka4dab0f8();
t_27 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { k_strata_kernel_json_types_PrincipalId_5e3136ca(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>) };
t_28 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_29 = k_strata_kernel_json_set_31bb4736(t_28);
t_30 = k_strata_kernel_json_map_189afe0a_u(t_27, t_29, a0.f_6);
x_31 = k_std_map_insert_a965dc39_u(t_25, x_24, t_26, t_30);
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = k_strata_kernel_json_types_TenantState_92d187fb_kf395f7ec();
t_34 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>) };
t_35 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Json { k_strata_kernel_json_types_RecordId_5bd2d2d8(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Json>) };
t_36 = k_strata_kernel_json_map_de3851fc(t_35);
t_37 = { (Arc::new(move |_a0: Tstrata_types_Record| -> Tstrata_types_Json { k_strata_kernel_json_types_Record_092b550b(_a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>) };
t_38 = (&*(t_36))(t_37);
t_39 = k_strata_kernel_json_map_64dee312_u(t_34, t_38, a0.f_7);
x_40 = k_std_map_insert_a965dc39_u(t_32, x_31, t_33, t_39);
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_45 = x_40;
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_41 = __f0;
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_json_types_TenantState_92d187fb_kd4eee4d6();
t_44 = k_strata_kernel_json_types_SettingValues_84d3cfc5(v_41);
r_45 = k_std_map_insert_a965dc39_u(t_42, x_40, t_43, t_44);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_51 = x_46;
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_47 = __f0;
t_48 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_49 = k_strata_kernel_json_types_TenantState_92d187fb_kbb713a5e();
t_50 = k_strata_kernel_json_types_LedgerState_01c146f8(v_47);
r_51 = k_std_map_insert_a965dc39_u(t_48, x_46, t_49, t_50);
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
{ let __nm_s = a0.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac97cff9::C0 => {
r_59 = x_52;
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_53 = __f0;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_strata_kernel_json_types_TenantState_92d187fb_kcb3fd93a();
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_57 = { (Arc::new(move |_a0: Tstrata_types_SummaryState| -> Tstrata_types_Json { k_strata_kernel_json_types_SummaryState_ce10c7fe(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> Tstrata_types_Json>) };
t_58 = k_strata_kernel_json_map_5c74390c_u(t_56, t_57, v_53);
r_59 = k_std_map_insert_a965dc39_u(t_54, x_52, t_55, t_58);
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_60)) };
}

