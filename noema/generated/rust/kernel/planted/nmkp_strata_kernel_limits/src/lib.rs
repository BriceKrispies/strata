#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

pub fn k_strata_kernel_limits_MAX_AGGREGATES_PER__65799278(mut a0: u8) -> Big {
return Big::S(20i64);
}

pub fn k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(mut a0: u8) -> Big {
return Big::S(1000i64);
}

pub fn k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(mut a0: u8) -> u32 {
return 32u32;
}

pub fn k_strata_kernel_limits_MAX_AUTOMATION_STEP_6aa34591(mut a0: u8) -> Big {
return Big::S(50i64);
}

pub fn k_strata_kernel_limits_MAX_CAPABILITIES_0b0ce2a3(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_COMPUTED_FANOUT_73bb1daa(mut a0: u8) -> Big {
return Big::S(1000i64);
}

pub fn k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_FAN_OUT_BATCH_5533b45b(mut a0: u8) -> u32 {
return 100u32;
}

pub fn k_strata_kernel_limits_MAX_FIELDS_PER_OBJE_ff14ced2(mut a0: u8) -> Big {
return Big::S(100i64);
}

pub fn k_strata_kernel_limits_MAX_HOLD_RULES_12f9d6d0(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(mut a0: u8) -> Big {
return Big::S(10000i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(mut a0: u8) -> i64 {
return (9007199254740991u64 as i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_KEY_BYTE_4c59122c(mut a0: u8) -> Big {
return Big::S(128i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_POOLS_d699db06(mut a0: u8) -> Big {
return Big::S(64i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_POSTINGS_8a61abba(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(mut a0: u8) -> Big {
return Big::S(256i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(mut a0: u8) -> Big {
return Big::S(128i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_TRANSACT_14652963(mut a0: u8) -> Big {
return Big::S(64i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_UNITS_15bb57fc(mut a0: u8) -> Big {
return Big::S(64i64);
}

pub fn k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(mut a0: u8) -> Big {
return Big::S(1000i64);
}

pub fn k_strata_kernel_limits_MAX_OBJECTS_47f36b38(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_OPERATION_POSTI_9cef5e1b(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_limits_MAX_OPERATION_STEPS_e9265882(mut a0: u8) -> Big {
return Big::S(16i64);
}

pub fn k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(mut a0: u8) -> u32 {
return 200u32;
}

pub fn k_strata_kernel_limits_MAX_POLICIES_c54c2726(mut a0: u8) -> Big {
return Big::S(500i64);
}

pub fn k_strata_kernel_limits_MAX_QUERIES_7fcfd84e(mut a0: u8) -> Big {
return Big::S(500i64);
}

pub fn k_strata_kernel_limits_MAX_RECORD_BYTES_71423516(mut a0: u8) -> Big {
return Big::S(262144i64);
}

pub fn k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(mut a0: u8) -> u32 {
return 10000u32;
}

pub fn k_strata_kernel_limits_MAX_SCHEMA_CHANGES_7b96acc7(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_SETTINGS_2869536e(mut a0: u8) -> Big {
return Big::S(500i64);
}

pub fn k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(mut a0: u8) -> Big {
return Big::S(100000i64);
}

pub fn k_strata_kernel_limits_MAX_STEP_ATTEMPTS_43a21dcc(mut a0: u8) -> u32 {
return 10u32;
}

pub fn k_strata_kernel_limits_MAX_STEP_DELAY_MS_5296e9fc(mut a0: u8) -> u64 {
return 86400000u64;
}

pub fn k_strata_kernel_limits_MAX_STEP_TIMEOUT_MS_011e3d9e(mut a0: u8) -> u64 {
return 900000u64;
}

pub fn k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(mut a0: u8) -> Big {
return Big::S(65536i64);
}

pub fn k_strata_kernel_limits_MAX_SUMMARY_FAN_OUT_392c7181(mut a0: u8) -> u32 {
return 64u32;
}

pub fn k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(mut a0: u8) -> u32 {
return 100u32;
}

pub fn k_strata_kernel_limits_MAX_TREE_DEPTH_dd22196b(mut a0: u8) -> u32 {
return 32u32;
}

pub fn k_strata_kernel_limits_MAX_TRIGGERS_2a438558(mut a0: u8) -> Big {
return Big::S(100i64);
}

pub fn k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_UNIQUE_FIELDS_52abc6d1(mut a0: u8) -> Big {
return Big::S(4i64);
}

pub fn k_strata_kernel_limits_MAX_WAIT_MS_426370d3(mut a0: u8) -> u64 {
return 31622400000u64;
}

pub fn k_strata_kernel_limits_MIN_UNIQUE_FIELDS_6545d3e7(mut a0: u8) -> Big {
return Big::S(2i64);
}

pub fn k_strata_kernel_limits_encoded_len_e589fe17(mut a0: Tstrata_types_Value) -> Big {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_str_types_Value_7f808bc4(a0);
return __nm_bofu(((__nm_sblen(&*{t_0})) as u128));
}

pub fn k_strata_kernel_limits_value_problem_5fb13762(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut r_34: Tstd_Option_ac72a09a;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_2: Arc<String>;
let mut x_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_12: Tstd_Option_ac72a09a;
v_2 = __f0;
x_3 = __nm_bofu(((__nm_sblen(&*{v_2})) as u128));
t_4 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_5 = __nm_blt(t_4, x_3.clone());
if (t_5) != 0 {
let mut t_6: Arc<String>;
let mut t_7: Big;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_6 = __nm_bdec(x_3);
t_7 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(__nm_te72eff524c87f621(), &*{t_8});
t_10 = __nm_cat(t_6, &*{t_9});
t_11 = __nm_cat(__nm_tc5080b8f05de2aa8(), &*{t_10});
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
} else {
r_12 = __nm_ce976b50b3a22bcf2();
}
r_34 = r_12;
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_15: Arc<Vec<Tstrata_types_Value>>;
let mut x_16: Big;
let mut t_17: Big;
let mut t_18: u8;
let mut r_33: Tstd_Option_ac72a09a;
v_15 = __f0;
x_16 = __nm_bofu((((v_15.len() as u64)) as u128));
t_17 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_18 = __nm_blt(t_17, x_16.clone());
if (t_18) != 0 {
let mut t_19: Arc<String>;
let mut t_20: Big;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
t_19 = __nm_bdec(x_16);
t_20 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_21 = __nm_bdec(t_20);
t_22 = __nm_cat(__nm_t06d70578d13ca82f(), &*{t_21});
t_23 = __nm_cat(t_19, &*{t_22});
t_24 = __nm_cat(__nm_te5885329ddff5814(), &*{t_23});
r_33 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
} else {
let mut t_25: Tstd_Option_ac72a09a;
let mut t_26: Tstd_Option_ac72a09a;
let mut t_28: u64;
let mut t_29: u64;
t_25 = __nm_ce976b50b3a22bcf2();
t_26 = t_25;
t_28 = 0u64;
t_29 = (v_15.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.limits.value_problem");
let mut t_27: Tstrata_types_Value;
let mut r_32: Tstd_Option_ac72a09a;
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = v_15[__nm_ix(t_28)].clone();
{ let __nm_s = t_26.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_32 = k_strata_kernel_limits_value_problem_5fb13762(t_27);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_32 = t_26;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_32;
t_28 = (t_28).wrapping_add(1u64);
}
r_33 = t_26;
}
r_34 = r_33;
}
_ => {
r_34 = __nm_ce976b50b3a22bcf2();
}
}
}
return r_34;
}

struct __nm_Ks {
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t06d70578d13ca82f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc5080b8f05de2aa8: std::cell::RefCell<Option<Arc<String>>>,
__nm_te5885329ddff5814: std::cell::RefCell<Option<Arc<String>>>,
__nm_te72eff524c87f621: std::cell::RefCell<Option<Arc<String>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t06d70578d13ca82f: std::cell::RefCell::new(None), __nm_tc5080b8f05de2aa8: std::cell::RefCell::new(None), __nm_te5885329ddff5814: std::cell::RefCell::new(None), __nm_te72eff524c87f621: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t06d70578d13ca82f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t06d70578d13ca82f, || Arc::new(String::from(" items is longer than the maximum of ")))) }
#[inline]
fn __nm_tc5080b8f05de2aa8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc5080b8f05de2aa8, || Arc::new(String::from("a string of ")))) }
#[inline]
fn __nm_te5885329ddff5814() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te5885329ddff5814, || Arc::new(String::from("a list of ")))) }
#[inline]
fn __nm_te72eff524c87f621() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te72eff524c87f621, || Arc::new(String::from(" bytes is longer than the maximum of ")))) }

