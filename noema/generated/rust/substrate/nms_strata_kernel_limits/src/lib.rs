#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_strata_types_1::*;

pub fn k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(mut a0: u8) -> u32 {
return 32u32;
}

pub fn k_strata_kernel_limits_MAX_LIST_LEN_6cffaf8e(mut a0: u8) -> Big {
return Big::S(1000i64);
}

pub fn k_strata_kernel_limits_MAX_SCHEMA_CHANGES_7b96acc7(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(mut a0: u8) -> Big {
return Big::S(65536i64);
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

