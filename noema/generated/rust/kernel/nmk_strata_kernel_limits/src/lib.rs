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
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_limits_DEFAULT_PAGE_SIZE_d3ee833c(mut a0: u8) -> u32 {
return 50u32;
}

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

pub fn k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(mut a0: u8) -> u32 {
return 10000u32;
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

pub fn k_strata_kernel_limits_MAX_READ_IDS_77935527(mut a0: u8) -> Big {
return Big::S(200i64);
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
let mut t_0: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_json_str_types_Value_7f808bc4(a0);
return __nm_bofu(((__nm_sblen(&*{t_0})) as u128));
}

pub fn k_strata_kernel_limits_value_problem_5fb13762(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_15: i64 = 0i64;
let mut v_16: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_17: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Big = Big::default();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut v_35: Arc<String> = Arc::new(String::new());
let mut r_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_37: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_38: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_38 = k_strata_kernel_limits_value_problem_5fb13762_k4d542e99();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_38 = k_strata_kernel_limits_value_problem_5fb13762_k4d542e99();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_38 = k_strata_kernel_limits_value_problem_5fb13762_k4d542e99();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
x_3 = __nm_bofu(((__nm_sblen(&*{v_2})) as u128));
t_4 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_5 = __nm_blt(t_4, x_3.clone());
if (t_5) != 0 {
t_6 = k_strata_kernel_limits_value_problem_5fb13762_kafd63dcd();
t_7 = __nm_bdec(x_3);
t_8 = k_strata_kernel_limits_value_problem_5fb13762_k1375d8bf();
t_9 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = __nm_cat(t_7, &*{t_11});
t_13 = __nm_cat(t_6, &*{t_12});
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_13)) };
} else {
r_14 = k_strata_kernel_limits_value_problem_5fb13762_k4d542e99();
}
r_38 = r_14;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_15 = __f0;
r_38 = k_strata_kernel_limits_value_problem_5fb13762_k4d542e99();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_16 = __f0;
r_38 = k_strata_kernel_limits_value_problem_5fb13762_k4d542e99();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_17 = __f0;
x_18 = __nm_bofu((((v_17.len() as u64)) as u128));
t_19 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_20 = __nm_blt(t_19, x_18.clone());
if (t_20) != 0 {
t_21 = k_strata_kernel_limits_value_problem_5fb13762_k7df9a1e1();
t_22 = __nm_bdec(x_18);
t_23 = k_strata_kernel_limits_value_problem_5fb13762_ke25b6a3c();
t_24 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_25 = __nm_bdec(t_24);
t_26 = __nm_cat(t_23, &*{t_25});
t_27 = __nm_cat(t_22, &*{t_26});
t_28 = __nm_cat(t_21, &*{t_27});
r_37 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_28)) };
} else {
t_29 = k_strata_kernel_limits_value_problem_5fb13762_k4d542e99();
t_30 = t_29;
t_32 = 0u64;
t_33 = (v_17.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.limits.value_problem");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = v_17[__nm_ix(t_32)].clone();
{ let __nm_s = t_30.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_36 = k_strata_kernel_limits_value_problem_5fb13762(t_31);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_35 = __f0.clone();
r_36 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_30 = r_36;
t_32 = (t_32).wrapping_add(1u64);
}
r_37 = t_30;
}
r_38 = r_37;
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

fn k_strata_kernel_limits_value_problem_5fb13762_k1375d8bf__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes is longer than the maximum of "));
}

pub fn k_strata_kernel_limits_value_problem_5fb13762_k1375d8bf() -> Arc<String> { __nm_konst(11575566605509584819u64, "k_strata_kernel_limits_value_problem_5fb13762_k1375d8bf", k_strata_kernel_limits_value_problem_5fb13762_k1375d8bf__nm_init) }

fn k_strata_kernel_limits_value_problem_5fb13762_k4d542e99__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_limits_value_problem_5fb13762_k4d542e99() -> Tstd_Option_ac72a09a { __nm_konst(6877422709470167533u64, "k_strata_kernel_limits_value_problem_5fb13762_k4d542e99", k_strata_kernel_limits_value_problem_5fb13762_k4d542e99__nm_init) }

fn k_strata_kernel_limits_value_problem_5fb13762_k7df9a1e1__nm_init() -> Arc<String> {
return Arc::new(String::from("a list of "));
}

pub fn k_strata_kernel_limits_value_problem_5fb13762_k7df9a1e1() -> Arc<String> { __nm_konst(11645508903138843390u64, "k_strata_kernel_limits_value_problem_5fb13762_k7df9a1e1", k_strata_kernel_limits_value_problem_5fb13762_k7df9a1e1__nm_init) }

fn k_strata_kernel_limits_value_problem_5fb13762_kafd63dcd__nm_init() -> Arc<String> {
return Arc::new(String::from("a string of "));
}

pub fn k_strata_kernel_limits_value_problem_5fb13762_kafd63dcd() -> Arc<String> { __nm_konst(12458740116355258797u64, "k_strata_kernel_limits_value_problem_5fb13762_kafd63dcd", k_strata_kernel_limits_value_problem_5fb13762_kafd63dcd__nm_init) }

fn k_strata_kernel_limits_value_problem_5fb13762_ke25b6a3c__nm_init() -> Arc<String> {
return Arc::new(String::from(" items is longer than the maximum of "));
}

pub fn k_strata_kernel_limits_value_problem_5fb13762_ke25b6a3c() -> Arc<String> { __nm_konst(4917367067360410283u64, "k_strata_kernel_limits_value_problem_5fb13762_ke25b6a3c", k_strata_kernel_limits_value_problem_5fb13762_ke25b6a3c__nm_init) }

