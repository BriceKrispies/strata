#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_strata_types_1::*;

pub fn k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(mut a0: u8) -> u32 {
return 32u32;
}

pub fn k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(mut a0: u8) -> i64 {
return (9007199254740991u64 as i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_KEY_BYTE_4c59122c(mut a0: u8) -> Big {
return Big::S(128i64);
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

pub fn k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(mut a0: u8) -> Big {
return Big::S(1000i64);
}

pub fn k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(mut a0: u8) -> Big {
return Big::S(65536i64);
}

pub fn k_strata_kernel_limits_value_problem_5fb13762(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Big = Big::default();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: i64 = 0i64;
let mut v_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Big = Big::default();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut r_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_33: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_34: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
x_3 = __nm_bofu(((__nm_sblen(&*(v_2))) as u128));
t_4 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_5 = __nm_blt(t_4, x_3.clone());
if (t_5) != 0 {
t_6 = __nm_bdec(x_3);
t_7 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(&*(Arc::<str>::from(" bytes is longer than the maximum of ")), &*(t_8));
t_10 = __nm_cat(&*(t_6), &*(t_9));
t_11 = __nm_cat(&*(Arc::<str>::from("a string of ")), &*(t_10));
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
} else {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_34 = r_12;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_13 = __f0.clone();
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_14 = __f0.clone();
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_15 = __f0.clone();
x_16 = __nm_bofu((((v_15.len() as u64)) as u128));
t_17 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_18 = __nm_blt(t_17, x_16.clone());
if (t_18) != 0 {
t_19 = __nm_bdec(x_16);
t_20 = k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(0u8);
t_21 = __nm_bdec(t_20);
t_22 = __nm_cat(&*(Arc::<str>::from(" items is longer than the maximum of ")), &*(t_21));
t_23 = __nm_cat(&*(t_19), &*(t_22));
t_24 = __nm_cat(&*(Arc::<str>::from("a list of ")), &*(t_23));
r_33 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
} else {
t_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_26 = t_25;
t_28 = 0u64;
t_29 = (v_15.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.limits.value_problem");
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
v_31 = __f0.clone();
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
__nm_trap();
}
}
}
return r_34;
}

