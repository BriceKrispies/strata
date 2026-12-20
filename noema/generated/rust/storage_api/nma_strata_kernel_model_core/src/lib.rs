#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_std_array::*;
use nma_std_char::*;
use nma_std_cmp::*;
use nma_std_eq::*;
use nma_std_set::*;
use nma_std_str_cyc_1::*;
use nma_std_str_cyc_2::*;
use nma_std_str_cyc_3::*;
use nma_std_str_cyc_4::*;
use nma_std_utf8::*;
use nma_strata_types::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_59b01493 {
C0,
C1(Tstrata_kernel_model_core_tenant_rule_language_Record),
}
#[derive(Clone)]
pub struct Tstd_Option_59b01493 { pub v: Arc<__nm_Tstd_Option_59b01493> }

impl Tstd_Option_59b01493 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_model_core_tenant_rule_language_Env {
pub f_0: Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>,
pub f_1: Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>,
pub f_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>,
pub f_3: Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5>,
pub f_4: Arc<dyn Fn(u8) -> i64>,
pub f_5: Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>,
pub f_6: Arc<dyn Fn(Arc<str>) -> u8>,
}

impl Tstrata_kernel_model_core_tenant_rule_language_Env {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_Env { f_0: (Arc::new(|_p0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>), f_1: (Arc::new(|_p0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>), f_2: (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>), f_3: (Arc::new(|_p0: Arc<str>| -> Tstd_Option_c822ccc5 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5>), f_4: (Arc::new(|_p0: u8| -> i64 { __nm_trap() }) as Arc<dyn Fn(u8) -> i64>), f_5: (Arc::new(|_p0: u8| -> Tstd_Option_ac72a09a { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>), f_6: (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_model_core_tenant_rule_language_Record {
pub f_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>,
pub f_1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f>,
}

impl Tstrata_kernel_model_core_tenant_rule_language_Record {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_Record { f_0: (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>), f_1: (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_fb6d630f { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f>) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_7ece02a5 {
C0(Tstd_Option_59b01493),
C1(Tstrata_types_EvalError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_7ece02a5 { pub v: Arc<__nm_Tstrata_types_Result_7ece02a5> }

impl Tstrata_types_Result_7ece02a5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) })) } }
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(mut a0: Arc<Vec<Tstrata_types_Expr>>, mut a1: Arc<str>, mut a2: Arc<str>, mut a3: Arc<str>) -> Arc<str> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Big = Big::default();
let mut t_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut r_20: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_20 = __nm_cat(&*(a3), &*(a2));
} else {
t_3 = Big::S(0i64);
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = k_std_array_range_b5e8a0dd_u(t_3, t_4);
t_6 = __nm_cat(&*(a3), &*(Arc::<str>::from("(")));
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.write_joined");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_12 = Big::S(0i64);
t_13 = __nm_beq(t_8.clone(), t_12);
if (t_13) != 0 {
r_15 = Arc::<str>::from("");
} else {
t_14 = __nm_cat(&*(Arc::<str>::from(" ")), &*(a1.clone()));
r_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(" ")));
}
t_16 = __nm_cat(&*(t_7), &*(r_15));
t_17 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.write_joined", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_18 = a0[__nm_ix(((__nm_btos(t_8)) as u64))].clone();
t_19 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_18);
t_7 = __nm_cat(&*(t_16), &*(t_19));
t_9 = (t_9).wrapping_add(1u64);
}
r_20 = __nm_cat(&*(t_7), &*(Arc::<str>::from(")")));
}
return r_20;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_138d018c(mut a0: Arc<str>) -> u8 {
let mut t_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u32 = 0u32;
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut r_25: Big = Big::default();
let mut r_26: Big = Big::default();
let mut r_27: Big = Big::default();
let mut r_28: Big = Big::default();
let mut t_29: Big = Big::default();
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = Big::S(3i64);
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.is_slug");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = k_std_char_code_b1b749bb(t_3);
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_2.clone(), t_8);
if (t_9) != 0 {
r_28 = Big::S(0i64);
} else {
t_10 = Big::S(97i64);
t_11 = __nm_ble(t_10, x_7.clone());
t_12 = Big::S(122i64);
t_13 = __nm_ble(x_7.clone(), t_12);
t_14 = ((t_11) & (t_13));
t_15 = Big::S(48i64);
t_16 = __nm_ble(t_15, x_7.clone());
t_17 = Big::S(57i64);
t_18 = __nm_ble(x_7.clone(), t_17);
t_19 = ((t_16) & (t_18));
t_20 = ((t_14) | (t_19));
if (t_20) != 0 {
r_27 = Big::S(1i64);
} else {
t_21 = Big::S(45i64);
t_22 = __nm_beq(x_7, t_21);
if (t_22) != 0 {
t_23 = Big::S(1i64);
t_24 = __nm_beq(t_2, t_23);
if (t_24) != 0 {
r_25 = Big::S(2i64);
} else {
r_25 = Big::S(0i64);
}
r_26 = r_25;
} else {
r_26 = Big::S(0i64);
}
r_27 = r_26;
}
r_28 = r_27;
}
t_2 = r_28;
t_4 = (t_4).wrapping_add(1u64);
}
t_29 = Big::S(1i64);
return __nm_beq(t_2, t_29);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value, mut a2: u8) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_6: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_7: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_8: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_1 = __f0.clone();
if (v_1) != 0 {
t_2 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
t_3 = (((t_2) == (a2)) as u8);
t_4 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_3)) };
r_6 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_4)) };
} else {
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_6 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_5)) };
}
r_8 = r_6;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_7 = __f0.clone();
r_8 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_26aca3c2(mut a0: Arc<str>) -> u8 {
let mut x_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut r_7: u8 = 0u8;
x_0 = k_std_str_graphemes_7bbe3377(a0);
t_1 = __nm_bofu((((x_0.len() as u64)) as u128));
t_2 = Big::S(1i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
t_4 = Big::S(0i64);
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_ble(t_5, t_4.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_6 = x_0[__nm_ix(((__nm_btos(t_4)) as u64))].clone();
r_7 = k_strata_kernel_model_core_tenant_rule_lan_3550992f(t_6);
} else {
r_7 = 0u8;
}
return r_7;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3338f249_u(mut a0: Arc<Vec<Tstrata_types_Result_862bda5f>>, mut a1: u8, mut a2: Arc<str>) -> Tstrata_types_Result_862bda5f {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_3: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_4: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_14: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_15: i64 = 0i64;
let mut t_16: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_19: i64 = 0i64;
let mut t_20: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_21: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_22: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_25: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_26: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_27: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut v_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_35: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_36: i64 = 0i64;
let mut t_37: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_40: i64 = 0i64;
let mut t_41: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_42: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_43: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_44: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_45: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_46: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_47: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_48: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_49: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_50: i64 = 0i64;
let mut v_51: Arc<str> = Arc::<str>::from("");
let mut v_52: i64 = 0i64;
let mut v_53: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_54: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_55: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_56: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_57: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
t_0 = ((a1) ^ (1u8));
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_0)) };
t_2 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1)) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.kleene");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a0[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = v_8;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = v_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_25 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_10)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_11 = __f0.clone();
t_12 = (((v_11) == (a1)) as u8);
if (t_12) != 0 {
t_13 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(a1)) };
r_14 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_13)) };
} else {
r_14 = t_3;
}
r_25 = r_14;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_9);
r_25 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_16)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_9);
r_25 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_18)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_19 = __f0.clone();
t_20 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_9);
r_25 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_20)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_21 = __f0.clone();
t_22 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_9);
r_25 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_22)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_23 = __f0.clone();
t_24 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_9);
r_25 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_24)) };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_26 = __f0.clone();
r_27 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_27;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_28 = __f0.clone();
t_29 = (((v_28) == (a1)) as u8);
if (t_29) != 0 {
r_49 = t_3;
} else {
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_30 = __f0.clone();
{ let __nm_s = v_30.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_31 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_46 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_31)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_32 = __f0.clone();
t_33 = (((v_32) == (a1)) as u8);
if (t_33) != 0 {
t_34 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(a1)) };
r_35 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_34)) };
} else {
r_35 = t_3;
}
r_46 = r_35;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_36 = __f0.clone();
t_37 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_30);
r_46 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_37)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_38 = __f0.clone();
t_39 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_30);
r_46 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_39)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_40 = __f0.clone();
t_41 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_30);
r_46 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_41)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_42 = __f0.clone();
t_43 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_30);
r_46 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_43)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_44 = __f0.clone();
t_45 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_30);
r_46 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_45)) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_46;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_47 = __f0.clone();
r_48 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_47)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
}
r_55 = r_49;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_50 = __f0.clone();
r_55 = t_3;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_51 = __f0.clone();
r_55 = t_3;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_52 = __f0.clone();
r_55 = t_3;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_53 = __f0.clone();
r_55 = t_3;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_54 = __f0.clone();
r_55 = t_3;
}
_ => {
__nm_trap();
}
}
}
r_57 = r_55;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_56 = __f0.clone();
r_57 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_57;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f(mut a0: Arc<str>) -> u8 {
let mut x_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_3: Arc<dyn Fn(u32) -> Big> = (Arc::new(|_p0: u32| -> Big { __nm_trap() }) as Arc<dyn Fn(u32) -> Big>);
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut x_8: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u8 = 0u8;
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: u8 = 0u8;
let mut t_50: u8 = 0u8;
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: u8 = 0u8;
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: Big = Big::default();
let mut t_64: u8 = 0u8;
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: u8 = 0u8;
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: u8 = 0u8;
let mut t_75: u8 = 0u8;
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: u8 = 0u8;
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
let mut t_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: u8 = 0u8;
let mut t_92: u8 = 0u8;
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut t_97: u8 = 0u8;
let mut t_98: u8 = 0u8;
let mut r_99: u8 = 0u8;
let mut r_100: u8 = 0u8;
let mut t_101: Big = Big::default();
let mut t_102: u8 = 0u8;
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut t_106: Big = Big::default();
let mut t_107: u8 = 0u8;
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut t_110: Big = Big::default();
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: u8 = 0u8;
let mut t_114: u8 = 0u8;
let mut t_120: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut t_121: Big = Big::default();
let mut t_122: Big = Big::default();
let mut t_123: Big = Big::default();
let mut t_124: Big = Big::default();
let mut t_125: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_126: u8 = 0u8;
let mut r_127: u8 = 0u8;
let mut t_128: Arc<Vec<Arc<Vec<u32>>>> = Arc::new(Vec::new());
let mut t_129: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_130: Tstd_Tuple2_ae8f356c = Tstd_Tuple2_ae8f356c::__nm_zero();
let mut t_131: Tstd_Tuple2_ae8f356c = Tstd_Tuple2_ae8f356c::__nm_zero();
let mut t_132: u32 = 0u32;
let mut t_133: u64 = 0u64;
let mut t_134: u64 = 0u64;
let mut t_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: u8 = 0u8;
let mut t_139: Arc<Vec<Arc<Vec<u32>>>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<Arc<Vec<u32>>>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Arc<Vec<u32>>>> = Arc::new(Vec::new());
let mut t_144: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_145: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut r_146: Tstd_Tuple2_ae8f356c = Tstd_Tuple2_ae8f356c::__nm_zero();
let mut x_147: Tstd_Tuple2_ae8f356c = Tstd_Tuple2_ae8f356c::__nm_zero();
let mut t_148: Arc<Vec<Arc<Vec<u32>>>> = Arc::new(Vec::new());
let mut t_149: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut x_150: Arc<Vec<Arc<Vec<u32>>>> = Arc::new(Vec::new());
let mut t_223: Arc<dyn Fn(Arc<Vec<u32>>) -> u8> = (Arc::new(|_p0: Arc<Vec<u32>>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<u32>>) -> u8>);
let mut r_224: u8 = 0u8;
let mut r_225: u8 = 0u8;
x_0 = k_std_str_chars_34ebed42(a0);
x_1 = __nm_bofu((((x_0.len() as u64)) as u128));
t_3 = { (Arc::new(move |_a0: u32| -> Big { k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_2(_a0) }) as Arc<dyn Fn(u32) -> Big>) };
t_4 = Arc::new(Vec::<Big>::new());
t_5 = 0u64;
t_6 = (x_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
{ let __v = (&*(t_3.clone()))(x_0[__nm_ix(t_5)].clone()); __nm_push("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &mut t_4, __v); }
t_5 = (t_5).wrapping_add(1u64);
}
x_8 = t_4;
t_9 = Big::S(2i64);
t_10 = __nm_beq(x_1.clone(), t_9);
if (t_10) != 0 {
t_11 = Big::S(48i64);
t_12 = Big::S(0i64);
t_13 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = x_8[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
t_15 = __nm_ble(t_11, t_14);
t_16 = Big::S(0i64);
t_17 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_18 = x_8[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
t_19 = Big::S(57i64);
t_20 = __nm_ble(t_18, t_19);
t_21 = ((t_15) & (t_20));
t_22 = Big::S(0i64);
t_23 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_ble(t_23, t_22.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_24 = x_8[__nm_ix(((__nm_btos(t_22)) as u64))].clone();
t_25 = Big::S(35i64);
t_26 = __nm_beq(t_24, t_25);
t_27 = ((t_21) | (t_26));
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_30 = x_8[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
t_31 = Big::S(42i64);
t_32 = __nm_beq(t_30, t_31);
t_33 = ((t_27) | (t_32));
t_34 = Big::S(1i64);
t_35 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_ble(t_35, t_34.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_36 = x_8[__nm_ix(((__nm_btos(t_34)) as u64))].clone();
t_37 = Big::S(8419i64);
t_38 = __nm_beq(t_36, t_37);
t_39 = ((t_33) & (t_38));
t_40 = Big::S(127462i64);
t_41 = Big::S(0i64);
t_42 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_41.clone(), Big::S(0i64))) | (__nm_ble(t_42, t_41.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_43 = x_8[__nm_ix(((__nm_btos(t_41)) as u64))].clone();
t_44 = __nm_ble(t_40, t_43);
t_45 = Big::S(0i64);
t_46 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (__nm_ble(t_46, t_45.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_47 = x_8[__nm_ix(((__nm_btos(t_45)) as u64))].clone();
t_48 = Big::S(127487i64);
t_49 = __nm_ble(t_47, t_48);
t_50 = ((t_44) & (t_49));
t_51 = Big::S(127462i64);
t_52 = Big::S(1i64);
t_53 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (__nm_ble(t_53, t_52.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_54 = x_8[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
t_55 = __nm_ble(t_51, t_54);
t_56 = Big::S(1i64);
t_57 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_ble(t_57, t_56.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_58 = x_8[__nm_ix(((__nm_btos(t_56)) as u64))].clone();
t_59 = Big::S(127487i64);
t_60 = __nm_ble(t_58, t_59);
t_61 = ((t_55) & (t_60));
t_62 = ((t_50) & (t_61));
r_100 = ((t_39) | (t_62));
} else {
t_63 = Big::S(3i64);
t_64 = __nm_beq(x_1.clone(), t_63);
if (t_64) != 0 {
t_65 = Big::S(1i64);
t_66 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (__nm_ble(t_66, t_65.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_67 = x_8[__nm_ix(((__nm_btos(t_65)) as u64))].clone();
t_68 = Big::S(65039i64);
t_69 = __nm_beq(t_67, t_68);
t_70 = Big::S(2i64);
t_71 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (__nm_ble(t_71, t_70.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_72 = x_8[__nm_ix(((__nm_btos(t_70)) as u64))].clone();
t_73 = Big::S(8419i64);
t_74 = __nm_beq(t_72, t_73);
t_75 = ((t_69) & (t_74));
t_76 = Big::S(48i64);
t_77 = Big::S(0i64);
t_78 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_77.clone(), Big::S(0i64))) | (__nm_ble(t_78, t_77.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_79 = x_8[__nm_ix(((__nm_btos(t_77)) as u64))].clone();
t_80 = __nm_ble(t_76, t_79);
t_81 = Big::S(0i64);
t_82 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_ble(t_82, t_81.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_83 = x_8[__nm_ix(((__nm_btos(t_81)) as u64))].clone();
t_84 = Big::S(57i64);
t_85 = __nm_ble(t_83, t_84);
t_86 = ((t_80) & (t_85));
t_87 = Big::S(0i64);
t_88 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_87.clone(), Big::S(0i64))) | (__nm_ble(t_88, t_87.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_89 = x_8[__nm_ix(((__nm_btos(t_87)) as u64))].clone();
t_90 = Big::S(35i64);
t_91 = __nm_beq(t_89, t_90);
t_92 = ((t_86) | (t_91));
t_93 = Big::S(0i64);
t_94 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_93.clone(), Big::S(0i64))) | (__nm_ble(t_94, t_93.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_95 = x_8[__nm_ix(((__nm_btos(t_93)) as u64))].clone();
t_96 = Big::S(42i64);
t_97 = __nm_beq(t_95, t_96);
t_98 = ((t_92) | (t_97));
r_99 = ((t_75) & (t_98));
} else {
r_99 = 0u8;
}
r_100 = r_99;
}
if (r_100) != 0 {
r_225 = 1u8;
} else {
t_101 = Big::S(3i64);
t_102 = __nm_ble(t_101, x_1.clone());
if (t_102) != 0 {
t_103 = Big::S(0i64);
t_104 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_103.clone(), Big::S(0i64))) | (__nm_ble(t_104, t_103.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_105 = x_8[__nm_ix(((__nm_btos(t_103)) as u64))].clone();
t_106 = Big::S(127988i64);
t_107 = __nm_beq(t_105, t_106);
t_108 = Big::S(1i64);
t_109 = __nm_bsub(x_1.clone(), t_108);
t_110 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_109.clone(), Big::S(0i64))) | (__nm_ble(t_110, t_109.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_111 = x_8[__nm_ix(((__nm_btos(t_109)) as u64))].clone();
t_112 = Big::S(917631i64);
t_113 = __nm_beq(t_111, t_112);
t_114 = ((t_107) & (t_113));
t_120 = { (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_115(_a0) }) as Arc<dyn Fn(Big) -> u8>) };
t_121 = Big::S(1i64);
t_122 = Big::S(2i64);
t_123 = __nm_bsub(x_1, t_122);
t_124 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_121.clone(), Big::S(0i64))) | (((__nm_blt(t_123.clone(), Big::S(0i64))) | (((__nm_blt(t_124.clone(), t_121.clone())) | (__nm_blt(__nm_bsub(t_124.clone(), t_121.clone()), t_123.clone())))))))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_125 = __nm_arr_slice("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", x_8, ((__nm_btos(t_121)) as u64), ((__nm_btos(t_123)) as u64));
t_126 = k_std_array_all_12daa9cd_u(t_120, t_125);
r_127 = ((t_114) & (t_126));
} else {
r_127 = 0u8;
}
if (r_127) != 0 {
r_224 = 1u8;
} else {
t_128 = Arc::new(Vec::<Arc<Vec<u32>>>::new());
t_129 = Arc::new(Vec::<u32>::new());
t_130 = Tstd_Tuple2_ae8f356c { f_0: t_128, f_1: t_129 };
t_131 = t_130;
t_133 = 0u64;
t_134 = (x_0.len() as u64);
'l_L_135: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme");
if ((((t_133) >= (t_134)) as u8)) != 0 {
break 'l_L_135;
} else {
}
t_132 = x_0[__nm_ix(t_133)].clone();
t_136 = k_std_char_code_b1b749bb(t_132);
t_137 = Big::S(8205i64);
t_138 = __nm_beq(t_136, t_137);
if (t_138) != 0 {
t_139 = t_131.f_0.clone();
t_140 = t_131.f_1.clone();
t_141 = { let mut __t = t_139; let __v = t_140; __nm_push("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &mut __t, __v); __t };
t_142 = Arc::new(Vec::<u32>::new());
r_146 = Tstd_Tuple2_ae8f356c { f_0: t_141, f_1: t_142 };
} else {
t_143 = t_131.f_0.clone();
t_144 = t_131.f_1.clone();
t_145 = { let mut __t = t_144; let __v = t_132; __nm_push("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &mut __t, __v); __t };
r_146 = Tstd_Tuple2_ae8f356c { f_0: t_143, f_1: t_145 };
}
t_131 = r_146;
t_133 = (t_133).wrapping_add(1u64);
}
x_147 = t_131;
t_148 = x_147.f_0.clone();
t_149 = x_147.f_1.clone();
x_150 = { let mut __t = t_148; let __v = t_149; __nm_push("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &mut __t, __v); __t };
t_223 = { (Arc::new(move |_a0: Arc<Vec<u32>>| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_151(_a0) }) as Arc<dyn Fn(Arc<Vec<u32>>) -> u8>) };
r_224 = k_std_array_all_819d2fdd_u(t_223, x_150);
}
r_225 = r_224;
}
return r_225;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_115(mut a0: Big) -> u8 {
let mut t_116: Big = Big::default();
let mut t_117: u8 = 0u8;
let mut t_118: Big = Big::default();
let mut t_119: u8 = 0u8;
t_116 = Big::S(917536i64);
t_117 = __nm_ble(t_116, a0.clone());
t_118 = Big::S(917630i64);
t_119 = __nm_ble(a0, t_118);
return ((t_117) & (t_119));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_151(mut a0: Arc<Vec<u32>>) -> u8 {
let mut x_152: Big = Big::default();
let mut t_153: Big = Big::default();
let mut t_154: u8 = 0u8;
let mut t_155: Big = Big::default();
let mut t_156: Big = Big::default();
let mut x_157: u32 = 0u32;
let mut t_158: Big = Big::default();
let mut x_159: Big = Big::default();
let mut t_160: Big = Big::default();
let mut t_161: Big = Big::default();
let mut x_162: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_163: u8 = 0u8;
let mut t_164: Big = Big::default();
let mut t_165: Big = Big::default();
let mut t_166: u8 = 0u8;
let mut t_167: Big = Big::default();
let mut t_168: Big = Big::default();
let mut t_169: u8 = 0u8;
let mut t_170: u8 = 0u8;
let mut t_171: u8 = 0u8;
let mut t_172: u8 = 0u8;
let mut t_173: Big = Big::default();
let mut t_174: Big = Big::default();
let mut t_175: u8 = 0u8;
let mut t_176: Big = Big::default();
let mut t_177: Big = Big::default();
let mut t_178: u8 = 0u8;
let mut t_179: u8 = 0u8;
let mut t_180: Big = Big::default();
let mut t_181: Big = Big::default();
let mut t_182: u8 = 0u8;
let mut t_183: u8 = 0u8;
let mut t_184: Big = Big::default();
let mut t_185: Big = Big::default();
let mut t_186: u8 = 0u8;
let mut t_187: u8 = 0u8;
let mut t_188: u8 = 0u8;
let mut t_189: u8 = 0u8;
let mut t_190: Big = Big::default();
let mut t_191: u8 = 0u8;
let mut t_192: Big = Big::default();
let mut t_193: Big = Big::default();
let mut t_194: u32 = 0u32;
let mut t_195: u8 = 0u8;
let mut t_196: u8 = 0u8;
let mut r_197: u8 = 0u8;
let mut x_198: u8 = 0u8;
let mut t_199: Big = Big::default();
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: Big = Big::default();
let mut r_203: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut x_204: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut x_205: Big = Big::default();
let mut t_206: Big = Big::default();
let mut t_207: u8 = 0u8;
let mut t_208: Big = Big::default();
let mut t_209: Big = Big::default();
let mut t_210: u32 = 0u32;
let mut t_211: Big = Big::default();
let mut t_212: Big = Big::default();
let mut r_213: u8 = 0u8;
let mut x_214: u8 = 0u8;
let mut t_215: Big = Big::default();
let mut t_216: u8 = 0u8;
let mut t_217: u8 = 0u8;
let mut t_218: u8 = 0u8;
let mut t_219: u8 = 0u8;
let mut t_220: u8 = 0u8;
let mut r_221: u8 = 0u8;
let mut r_222: u8 = 0u8;
x_152 = __nm_bofu((((a0.len() as u64)) as u128));
t_153 = Big::S(0i64);
t_154 = __nm_beq(x_152.clone(), t_153);
if (t_154) != 0 {
r_222 = 0u8;
} else {
t_155 = Big::S(0i64);
t_156 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_155.clone(), Big::S(0i64))) | (__nm_ble(t_156, t_155.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_157 = a0[__nm_ix(((__nm_btos(t_155)) as u64))].clone();
t_158 = Big::S(1i64);
x_159 = __nm_bsub(x_152, t_158);
t_160 = Big::S(1i64);
t_161 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_160.clone(), Big::S(0i64))) | (((__nm_blt(x_159.clone(), Big::S(0i64))) | (((__nm_blt(t_161.clone(), t_160.clone())) | (__nm_blt(__nm_bsub(t_161.clone(), t_160.clone()), x_159.clone())))))))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_162 = __nm_arr_slice("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", a0, ((__nm_btos(t_160)) as u64), ((__nm_btos(x_159.clone())) as u64));
t_163 = k_strata_kernel_model_core_tenant_rule_lan_8b60def1(x_157);
t_164 = Big::S(127462i64);
t_165 = k_std_char_code_b1b749bb(x_157);
t_166 = __nm_ble(t_164, t_165);
t_167 = k_std_char_code_b1b749bb(x_157);
t_168 = Big::S(127487i64);
t_169 = __nm_ble(t_167, t_168);
t_170 = ((t_166) & (t_169));
t_171 = ((t_170) ^ (1u8));
t_172 = ((t_163) & (t_171));
t_173 = Big::S(48i64);
t_174 = k_std_char_code_b1b749bb(x_157);
t_175 = __nm_ble(t_173, t_174);
t_176 = k_std_char_code_b1b749bb(x_157);
t_177 = Big::S(57i64);
t_178 = __nm_ble(t_176, t_177);
t_179 = ((t_175) & (t_178));
t_180 = k_std_char_code_b1b749bb(x_157);
t_181 = Big::S(35i64);
t_182 = __nm_beq(t_180, t_181);
t_183 = ((t_179) | (t_182));
t_184 = k_std_char_code_b1b749bb(x_157);
t_185 = Big::S(42i64);
t_186 = __nm_beq(t_184, t_185);
t_187 = ((t_183) | (t_186));
t_188 = ((t_187) ^ (1u8));
t_189 = ((t_172) & (t_188));
if (t_189) != 0 {
t_190 = Big::S(0i64);
t_191 = __nm_blt(t_190, x_159.clone());
if (t_191) != 0 {
t_192 = Big::S(0i64);
t_193 = __nm_bofu((((x_162.len() as u64)) as u128));
if (((__nm_blt(t_192.clone(), Big::S(0i64))) | (__nm_ble(t_193, t_192.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_194 = x_162[__nm_ix(((__nm_btos(t_192)) as u64))].clone();
t_195 = k_strata_kernel_model_core_tenant_rule_lan_f44d439f(t_194);
t_196 = k_strata_kernel_model_core_tenant_rule_lan_b643c33d(x_157);
r_197 = ((t_195) & (t_196));
} else {
r_197 = 0u8;
}
x_198 = r_197;
if (x_198) != 0 {
t_199 = Big::S(1i64);
t_200 = Big::S(1i64);
t_201 = __nm_bsub(x_159, t_200);
t_202 = __nm_bofu((((x_162.len() as u64)) as u128));
if (((__nm_blt(t_199.clone(), Big::S(0i64))) | (((__nm_blt(t_201.clone(), Big::S(0i64))) | (((__nm_blt(t_202.clone(), t_199.clone())) | (__nm_blt(__nm_bsub(t_202.clone(), t_199.clone()), t_201.clone())))))))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_203 = __nm_arr_slice("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", x_162, ((__nm_btos(t_199)) as u64), ((__nm_btos(t_201)) as u64));
} else {
r_203 = x_162;
}
x_204 = r_203;
x_205 = __nm_bofu((((x_204.len() as u64)) as u128));
t_206 = Big::S(1i64);
t_207 = __nm_beq(x_205.clone(), t_206);
if (t_207) != 0 {
t_208 = Big::S(0i64);
t_209 = __nm_bofu((((x_204.len() as u64)) as u128));
if (((__nm_blt(t_208.clone(), Big::S(0i64))) | (__nm_ble(t_209, t_208.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_210 = x_204[__nm_ix(((__nm_btos(t_208)) as u64))].clone();
t_211 = k_std_char_code_b1b749bb(t_210);
t_212 = Big::S(65039i64);
r_213 = __nm_beq(t_211, t_212);
} else {
r_213 = 0u8;
}
x_214 = r_213;
t_215 = Big::S(0i64);
t_216 = __nm_beq(x_205, t_215);
t_217 = ((t_216) | (x_214));
t_218 = k_strata_kernel_model_core_tenant_rule_lan_61f41e30(x_157);
t_219 = ((t_218) | (x_198));
t_220 = ((t_219) | (x_214));
r_221 = ((t_217) & (t_220));
} else {
r_221 = 0u8;
}
r_222 = r_221;
}
return r_222;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_2(mut a0: u32) -> Big {
return k_std_char_code_b1b749bb(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: u8 = 0u8;
let mut v_4: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_5: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_1 = __f0.clone();
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_3 = k_strata_types_Value_eq_f48447d0_u(v_1, t_2);
r_5 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(t_3)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_4 = __f0.clone();
r_5 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(mut a0: Arc<str>, mut a1: Tstrata_types_Value) -> Tstrata_types_EvalError {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(a0), &*(Arc::<str>::from(" does not apply to a ")));
t_1 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a1);
t_2 = __nm_cat(&*(t_0), &*(t_1));
return Tstrata_types_EvalError { f_0: t_2 };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(mut a0: Tstd_Option_59b01493, mut a1: Tstrata_types_Scope, mut a2: Arc<str>) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_kernel_model_core_tenant_rule_language_Record = Tstrata_kernel_model_core_tenant_rule_language_Record::__nm_zero();
let mut t_2: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_fb6d630f { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f>);
let mut x_4: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_9: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_10: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>);
let mut t_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_13: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_14: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_59b01493::C0 => {
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_14 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(a1, a2.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_4876a7a4::C0 => {
t_3 = v_1.f_1.clone();
x_4 = (&*(t_3))(a2.clone());
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_5 = __f0.clone();
r_9 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_5)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_6 = __f0.clone();
t_7 = __nm_cat(&*(Arc::<str>::from("unknown attribute ")), &*(a2));
t_8 = Tstrata_types_EvalError { f_0: t_7 };
r_9 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_8)) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_9;
}
__nm_Tstd_Option_4876a7a4::C1(__f0) => {
v_10 = __f0.clone();
t_11 = v_1.f_0.clone();
t_12 = (&*(t_11))(a2);
r_13 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_61f41e30(mut a0: u32) -> u8 {
return k_std_char_is_emoji_presentation_6175cdbc(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493> = (Arc::new(|_p0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>);
let mut t_4: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493> = (Arc::new(|_p0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>);
let mut t_9: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_11: Tstrata_kernel_model_core_tenant_rule_language_Record = Tstrata_kernel_model_core_tenant_rule_language_Record::__nm_zero();
let mut t_12: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_fb6d630f { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f>);
let mut t_13: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_16: u8 = 0u8;
let mut t_17: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_18: i64 = 0i64;
let mut t_19: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_22: i64 = 0i64;
let mut t_23: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_24: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>> = (Arc::new(|_p0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>);
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>);
let mut t_27: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Tstrata_types_Result_7ece02a5 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>);
let mut t_28: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut v_29: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut t_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_31: Tstrata_kernel_model_core_tenant_rule_language_Record = Tstrata_kernel_model_core_tenant_rule_language_Record::__nm_zero();
let mut t_32: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut r_33: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_34: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_35: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_36: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_37: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_38: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_41: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_42: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5> = (Arc::new(|_p0: Arc<str>| -> Tstd_Option_c822ccc5 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5>);
let mut t_45: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_46: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_47: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_48: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_49: Arc<dyn Fn(u8) -> i64> = (Arc::new(|_p0: u8| -> i64 { __nm_trap() }) as Arc<dyn Fn(u8) -> i64>);
let mut t_50: i64 = 0i64;
let mut t_51: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_52: Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a> = (Arc::new(|_p0: u8| -> Tstd_Option_ac72a09a { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>);
let mut t_53: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_54: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_57: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_58: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_59: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: u8 = 0u8;
let mut t_62: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_64: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_65: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_66: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_67: u8 = 0u8;
let mut t_68: u8 = 0u8;
let mut t_69: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_70: i64 = 0i64;
let mut t_71: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_74: i64 = 0i64;
let mut t_75: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_76: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_77: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_78: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_80: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_81: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_82: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_83: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_86: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Result_862bda5f { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>);
let mut t_87: Arc<Vec<Tstrata_types_Result_862bda5f>> = Arc::new(Vec::new());
let mut t_88: u64 = 0u64;
let mut t_89: u64 = 0u64;
let mut v_91: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_94: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Result_862bda5f { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>);
let mut t_95: Arc<Vec<Tstrata_types_Result_862bda5f>> = Arc::new(Vec::new());
let mut t_96: u64 = 0u64;
let mut t_97: u64 = 0u64;
let mut v_99: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_102: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_103: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_104: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_105: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_106: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_107: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_108: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_109: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_110: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_111: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_112: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_113: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_114: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_115: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_116: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_117: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_118: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_119: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_120: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_121: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_124: Arc<dyn Fn(Tstd_Ordering) -> u8> = (Arc::new(|_p0: Tstd_Ordering| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Ordering) -> u8>);
let mut v_125: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_126: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_127: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_128: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_129: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_130: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_131: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_132: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_135: Arc<dyn Fn(Tstd_Ordering) -> u8> = (Arc::new(|_p0: Tstd_Ordering| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Ordering) -> u8>);
let mut v_136: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_137: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_138: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_139: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_140: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_141: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_142: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_143: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_146: Arc<dyn Fn(Tstd_Ordering) -> u8> = (Arc::new(|_p0: Tstd_Ordering| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Ordering) -> u8>);
let mut v_147: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_148: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_149: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_150: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_151: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_152: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_153: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_154: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_157: Arc<dyn Fn(Tstd_Ordering) -> u8> = (Arc::new(|_p0: Tstd_Ordering| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Ordering) -> u8>);
let mut v_158: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_159: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_160: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_161: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_162: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_163: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_164: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_165: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_166: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_167: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_168: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_169: u8 = 0u8;
let mut v_170: i64 = 0i64;
let mut v_171: Arc<str> = Arc::<str>::from("");
let mut v_172: i64 = 0i64;
let mut v_173: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_174: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_175: u8 = 0u8;
let mut v_176: u8 = 0u8;
let mut v_177: i64 = 0i64;
let mut v_178: Arc<str> = Arc::<str>::from("");
let mut v_179: i64 = 0i64;
let mut v_180: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_181: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_182: u8 = 0u8;
let mut t_183: u8 = 0u8;
let mut t_184: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_185: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_186: u8 = 0u8;
let mut t_187: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_188: i64 = 0i64;
let mut t_189: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_192: i64 = 0i64;
let mut t_193: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_194: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_195: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_196: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_197: u8 = 0u8;
let mut t_198: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_199: u64 = 0u64;
let mut t_200: u64 = 0u64;
let mut t_202: u8 = 0u8;
let mut t_203: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_204: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_205: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_206: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_207: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_208: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_209: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_210: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_211: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_212: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_213: u8 = 0u8;
let mut v_214: i64 = 0i64;
let mut v_215: Arc<str> = Arc::<str>::from("");
let mut v_216: i64 = 0i64;
let mut v_217: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_218: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_219: u8 = 0u8;
let mut t_220: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_221: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_222: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_223: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_224: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_225: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_226: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_227: u8 = 0u8;
let mut t_228: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_229: i64 = 0i64;
let mut t_230: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_233: Big = Big::default();
let mut t_234: i64 = 0i64;
let mut t_235: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_236: i64 = 0i64;
let mut t_237: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_238: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_239: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_240: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_241: Big = Big::default();
let mut t_242: i64 = 0i64;
let mut t_243: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_244: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_245: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_246: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_247: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_248: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_249: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_250: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_251: u8 = 0u8;
let mut t_252: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_253: i64 = 0i64;
let mut t_254: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_258: i64 = 0i64;
let mut t_259: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_260: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_261: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_262: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_263: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_264: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_265: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_266: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_267: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_268: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_269: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_270: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_271: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_272: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_273: u8 = 0u8;
let mut v_274: i64 = 0i64;
let mut v_275: Arc<str> = Arc::<str>::from("");
let mut v_276: i64 = 0i64;
let mut v_277: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_278: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_279: u8 = 0u8;
let mut v_280: u8 = 0u8;
let mut v_281: i64 = 0i64;
let mut v_282: Arc<str> = Arc::<str>::from("");
let mut v_283: i64 = 0i64;
let mut v_284: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_285: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_286: u8 = 0u8;
let mut t_287: u8 = 0u8;
let mut t_288: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_289: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_290: u8 = 0u8;
let mut t_291: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_292: i64 = 0i64;
let mut t_293: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_296: u8 = 0u8;
let mut t_297: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_298: i64 = 0i64;
let mut t_299: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_300: Arc<str> = Arc::<str>::from("");
let mut t_301: u8 = 0u8;
let mut t_302: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_303: i64 = 0i64;
let mut t_304: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_305: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_306: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_307: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_308: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_309: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_310: i64 = 0i64;
let mut t_311: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_312: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_313: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_314: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_315: u8 = 0u8;
let mut t_316: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_317: u64 = 0u64;
let mut t_318: u64 = 0u64;
let mut t_320: u8 = 0u8;
let mut t_321: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_322: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_323: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_324: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_325: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_326: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_327: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_328: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_329: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_330: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_331: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_332: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_333: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_334: u8 = 0u8;
let mut v_335: i64 = 0i64;
let mut v_336: Arc<str> = Arc::<str>::from("");
let mut v_337: i64 = 0i64;
let mut v_338: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_339: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_340: u8 = 0u8;
let mut v_341: u8 = 0u8;
let mut v_342: i64 = 0i64;
let mut v_343: Arc<str> = Arc::<str>::from("");
let mut v_344: i64 = 0i64;
let mut v_345: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_346: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_347: u8 = 0u8;
let mut t_348: u8 = 0u8;
let mut t_349: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_350: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_351: u8 = 0u8;
let mut t_352: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_353: i64 = 0i64;
let mut t_354: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_355: Arc<str> = Arc::<str>::from("");
let mut t_356: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_357: u8 = 0u8;
let mut t_358: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_359: i64 = 0i64;
let mut t_360: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_361: Arc<str> = Arc::<str>::from("");
let mut t_362: u8 = 0u8;
let mut t_363: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_364: i64 = 0i64;
let mut t_365: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_366: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_367: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_368: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_369: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_370: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_371: i64 = 0i64;
let mut t_372: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_373: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_374: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_375: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_376: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_377: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_378: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_379: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_380: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_381: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_382: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_383: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_384: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_385: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_386: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_387: u8 = 0u8;
let mut t_388: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_389: i64 = 0i64;
let mut t_390: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_391: Arc<str> = Arc::<str>::from("");
let mut t_392: u8 = 0u8;
let mut t_393: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_394: i64 = 0i64;
let mut t_395: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_396: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_397: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_398: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_399: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_400: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_401: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_402: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_403: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_404: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_405: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_406: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_407: u8 = 0u8;
let mut t_408: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_409: i64 = 0i64;
let mut t_410: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_411: Arc<str> = Arc::<str>::from("");
let mut t_412: i64 = 0i64;
let mut t_413: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_414: i64 = 0i64;
let mut t_415: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_416: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_417: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_418: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_419: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_420: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_421: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_422: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_423: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_424: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_425: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_426: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_427: u8 = 0u8;
let mut t_428: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_429: i64 = 0i64;
let mut t_430: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_431: Arc<str> = Arc::<str>::from("");
let mut t_432: u8 = 0u8;
let mut t_433: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_434: i64 = 0i64;
let mut t_435: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_436: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_437: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_438: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_439: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_440: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_441: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_442: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_443: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_444: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_445: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_446: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_447: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_448: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_449: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_450: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_451: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_452: Arc<str> = Arc::<str>::from("");
let mut t_453: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_454: Arc<str> = Arc::<str>::from("");
let mut v_455: u8 = 0u8;
let mut v_456: i64 = 0i64;
let mut v_457: Arc<str> = Arc::<str>::from("");
let mut v_458: i64 = 0i64;
let mut v_459: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_460: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_461: u8 = 0u8;
let mut v_462: u8 = 0u8;
let mut v_463: i64 = 0i64;
let mut v_464: Arc<str> = Arc::<str>::from("");
let mut v_465: i64 = 0i64;
let mut v_466: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_467: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_468: u8 = 0u8;
let mut t_469: u8 = 0u8;
let mut t_470: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_471: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_472: u8 = 0u8;
let mut t_473: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_474: i64 = 0i64;
let mut t_475: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_476: Arc<str> = Arc::<str>::from("");
let mut t_477: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_478: i64 = 0i64;
let mut t_479: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_480: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_481: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_482: u8 = 0u8;
let mut t_483: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_484: i64 = 0i64;
let mut t_485: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_486: Arc<str> = Arc::<str>::from("");
let mut t_487: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_488: i64 = 0i64;
let mut t_489: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_490: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_491: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>);
let mut t_492: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>);
let mut t_493: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>);
let mut t_494: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Tstrata_types_Result_f9bc265d { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>);
let mut t_495: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_496: u8 = 0u8;
let mut t_497: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_498: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_499: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_500: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_501: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_502: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_503: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_504: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_505: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_506: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_507: Arc<str> = Arc::<str>::from("");
let mut t_508: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_509: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_510: Arc<str> = Arc::<str>::from("");
let mut t_511: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_512: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_513: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_514: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_515: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_516: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_517: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_518: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_519: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_520: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_521: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_522: u8 = 0u8;
let mut r_523: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_524: i64 = 0i64;
let mut t_525: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_526: Arc<str> = Arc::<str>::from("");
let mut t_527: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_528: i64 = 0i64;
let mut t_529: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_530: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_531: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_532: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_533: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_534: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_535: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_536: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_537: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_538: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_539: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_540: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_541: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_542: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_543: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_544: u8 = 0u8;
let mut v_545: i64 = 0i64;
let mut v_546: Arc<str> = Arc::<str>::from("");
let mut v_547: i64 = 0i64;
let mut v_548: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_549: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_550: u8 = 0u8;
let mut v_551: u8 = 0u8;
let mut v_552: i64 = 0i64;
let mut v_553: Arc<str> = Arc::<str>::from("");
let mut v_554: i64 = 0i64;
let mut v_555: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_556: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_557: u8 = 0u8;
let mut t_558: u8 = 0u8;
let mut t_559: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_560: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_561: u8 = 0u8;
let mut t_562: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_563: i64 = 0i64;
let mut t_564: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_565: u8 = 0u8;
let mut t_566: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_567: i64 = 0i64;
let mut t_568: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_569: i64 = 0i64;
let mut t_570: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_571: i64 = 0i64;
let mut t_572: Big = Big::default();
let mut t_573: Big = Big::default();
let mut t_574: Big = Big::default();
let mut t_575: Big = Big::default();
let mut t_576: Big = Big::default();
let mut t_577: u8 = 0u8;
let mut t_578: Big = Big::default();
let mut t_579: Big = Big::default();
let mut t_580: Big = Big::default();
let mut t_581: Big = Big::default();
let mut t_582: u8 = 0u8;
let mut t_583: u8 = 0u8;
let mut t_584: Big = Big::default();
let mut t_585: Big = Big::default();
let mut t_586: Big = Big::default();
let mut t_587: i64 = 0i64;
let mut r_588: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_589: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_590: i64 = 0i64;
let mut t_591: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_592: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_593: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_594: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_595: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_596: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_597: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_598: Arc<str> = Arc::<str>::from("");
let mut t_599: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_600: i64 = 0i64;
let mut t_601: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_602: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_603: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_604: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_605: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_606: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_607: Arc<str> = Arc::<str>::from("");
let mut t_608: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_609: i64 = 0i64;
let mut t_610: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_611: u8 = 0u8;
let mut t_612: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_613: i64 = 0i64;
let mut t_614: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_615: i64 = 0i64;
let mut t_616: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_617: i64 = 0i64;
let mut t_618: Big = Big::default();
let mut t_619: Big = Big::default();
let mut t_620: Big = Big::default();
let mut t_621: Big = Big::default();
let mut t_622: Big = Big::default();
let mut t_623: u8 = 0u8;
let mut t_624: Big = Big::default();
let mut t_625: Big = Big::default();
let mut t_626: Big = Big::default();
let mut t_627: Big = Big::default();
let mut t_628: u8 = 0u8;
let mut t_629: u8 = 0u8;
let mut t_630: Big = Big::default();
let mut t_631: Big = Big::default();
let mut t_632: Big = Big::default();
let mut t_633: i64 = 0i64;
let mut r_634: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_635: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_636: i64 = 0i64;
let mut t_637: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_638: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_639: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_640: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_641: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_642: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_643: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_644: Arc<str> = Arc::<str>::from("");
let mut t_645: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_646: i64 = 0i64;
let mut t_647: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_648: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_649: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_650: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_651: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_652: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_653: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_654: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_655: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_656: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_657: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_658: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_659: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_660: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_661: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_662: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_663: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_664: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_665: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_666: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_667: u8 = 0u8;
let mut v_668: i64 = 0i64;
let mut v_669: Arc<str> = Arc::<str>::from("");
let mut v_670: i64 = 0i64;
let mut v_671: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_672: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_673: u8 = 0u8;
let mut v_674: u8 = 0u8;
let mut v_675: i64 = 0i64;
let mut v_676: Arc<str> = Arc::<str>::from("");
let mut v_677: i64 = 0i64;
let mut v_678: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_679: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_680: u8 = 0u8;
let mut t_681: u8 = 0u8;
let mut t_682: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_683: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_684: u8 = 0u8;
let mut t_685: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_686: i64 = 0i64;
let mut t_687: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_688: u8 = 0u8;
let mut t_689: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_690: i64 = 0i64;
let mut t_691: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_692: i64 = 0i64;
let mut t_693: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_694: i64 = 0i64;
let mut t_695: Big = Big::default();
let mut t_696: Big = Big::default();
let mut t_697: Big = Big::default();
let mut t_698: Big = Big::default();
let mut t_699: Big = Big::default();
let mut t_700: u8 = 0u8;
let mut t_701: Big = Big::default();
let mut t_702: Big = Big::default();
let mut t_703: Big = Big::default();
let mut t_704: Big = Big::default();
let mut t_705: u8 = 0u8;
let mut t_706: u8 = 0u8;
let mut t_707: Big = Big::default();
let mut t_708: Big = Big::default();
let mut t_709: Big = Big::default();
let mut t_710: i64 = 0i64;
let mut r_711: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_712: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_713: i64 = 0i64;
let mut t_714: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_715: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_716: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_717: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_718: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_719: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_720: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_721: Arc<str> = Arc::<str>::from("");
let mut t_722: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_723: i64 = 0i64;
let mut t_724: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_725: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_726: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_727: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_728: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_729: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_730: Arc<str> = Arc::<str>::from("");
let mut t_731: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_732: i64 = 0i64;
let mut t_733: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_734: u8 = 0u8;
let mut t_735: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_736: i64 = 0i64;
let mut t_737: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_738: i64 = 0i64;
let mut t_739: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_740: i64 = 0i64;
let mut t_741: Big = Big::default();
let mut t_742: Big = Big::default();
let mut t_743: Big = Big::default();
let mut t_744: Big = Big::default();
let mut t_745: Big = Big::default();
let mut t_746: u8 = 0u8;
let mut t_747: Big = Big::default();
let mut t_748: Big = Big::default();
let mut t_749: Big = Big::default();
let mut t_750: Big = Big::default();
let mut t_751: u8 = 0u8;
let mut t_752: u8 = 0u8;
let mut t_753: Big = Big::default();
let mut t_754: Big = Big::default();
let mut t_755: Big = Big::default();
let mut t_756: i64 = 0i64;
let mut r_757: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_758: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_759: i64 = 0i64;
let mut t_760: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_761: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_762: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_763: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_764: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_765: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_766: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_767: Arc<str> = Arc::<str>::from("");
let mut t_768: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_769: i64 = 0i64;
let mut t_770: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_771: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_772: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_773: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_774: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_775: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_776: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_777: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_778: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_779: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_780: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_781: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_782: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_783: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_784: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_785: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_786: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_787: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_788: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_789: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_790: u8 = 0u8;
let mut v_791: i64 = 0i64;
let mut v_792: Arc<str> = Arc::<str>::from("");
let mut v_793: i64 = 0i64;
let mut v_794: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_795: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_796: u8 = 0u8;
let mut v_797: u8 = 0u8;
let mut v_798: i64 = 0i64;
let mut v_799: Arc<str> = Arc::<str>::from("");
let mut v_800: i64 = 0i64;
let mut v_801: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_802: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_803: u8 = 0u8;
let mut t_804: u8 = 0u8;
let mut t_805: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_806: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_807: u8 = 0u8;
let mut t_808: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_809: i64 = 0i64;
let mut t_810: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_811: u8 = 0u8;
let mut t_812: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_813: i64 = 0i64;
let mut t_814: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_815: i64 = 0i64;
let mut t_816: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_817: i64 = 0i64;
let mut t_818: Big = Big::default();
let mut t_819: Big = Big::default();
let mut t_820: Big = Big::default();
let mut t_821: Big = Big::default();
let mut t_822: Big = Big::default();
let mut t_823: u8 = 0u8;
let mut t_824: Big = Big::default();
let mut t_825: Big = Big::default();
let mut t_826: Big = Big::default();
let mut t_827: Big = Big::default();
let mut t_828: u8 = 0u8;
let mut t_829: u8 = 0u8;
let mut t_830: Big = Big::default();
let mut t_831: Big = Big::default();
let mut t_832: Big = Big::default();
let mut t_833: i64 = 0i64;
let mut r_834: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_835: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_836: i64 = 0i64;
let mut t_837: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_838: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_839: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_840: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_841: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_842: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_843: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_844: Arc<str> = Arc::<str>::from("");
let mut t_845: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_846: i64 = 0i64;
let mut t_847: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_848: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_849: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_850: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_851: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_852: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_853: Arc<str> = Arc::<str>::from("");
let mut t_854: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_855: i64 = 0i64;
let mut t_856: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_857: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_858: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_859: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_860: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_861: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_862: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_863: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_864: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_865: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_866: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_867: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_868: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_869: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_870: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_871: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_872: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_873: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_874: u8 = 0u8;
let mut v_875: i64 = 0i64;
let mut v_876: Arc<str> = Arc::<str>::from("");
let mut v_877: i64 = 0i64;
let mut v_878: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_879: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_880: u8 = 0u8;
let mut v_881: u8 = 0u8;
let mut v_882: i64 = 0i64;
let mut v_883: Arc<str> = Arc::<str>::from("");
let mut v_884: i64 = 0i64;
let mut v_885: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_886: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_887: u8 = 0u8;
let mut t_888: u8 = 0u8;
let mut t_889: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_890: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_891: u8 = 0u8;
let mut t_892: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_893: i64 = 0i64;
let mut t_894: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_895: Arc<str> = Arc::<str>::from("");
let mut t_896: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_897: i64 = 0i64;
let mut t_898: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_899: u8 = 0u8;
let mut t_900: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_901: i64 = 0i64;
let mut t_902: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_903: Arc<str> = Arc::<str>::from("");
let mut t_904: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_905: i64 = 0i64;
let mut t_906: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_907: i64 = 0i64;
let mut t_908: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_909: i64 = 0i64;
let mut t_910: Big = Big::default();
let mut t_911: Big = Big::default();
let mut t_912: Big = Big::default();
let mut t_913: Big = Big::default();
let mut t_914: Big = Big::default();
let mut t_915: u8 = 0u8;
let mut t_916: Big = Big::default();
let mut t_917: Big = Big::default();
let mut t_918: Big = Big::default();
let mut t_919: Big = Big::default();
let mut t_920: u8 = 0u8;
let mut t_921: u8 = 0u8;
let mut t_922: Big = Big::default();
let mut t_923: Big = Big::default();
let mut t_924: Big = Big::default();
let mut t_925: i64 = 0i64;
let mut r_926: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_927: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_928: i64 = 0i64;
let mut t_929: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_930: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_931: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_932: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_933: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_934: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_935: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_936: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_937: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_938: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_939: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_940: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_941: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_942: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_943: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_944: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_945: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_946: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_947: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_948: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_949: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_950: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_951: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_952: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_953: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_954: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_955: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_956: u8 = 0u8;
let mut t_957: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_958: i64 = 0i64;
let mut t_959: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_960: i64 = 0i64;
let mut t_961: Big = Big::default();
let mut t_962: Big = Big::default();
let mut t_963: Big = Big::default();
let mut t_964: Big = Big::default();
let mut t_965: Big = Big::default();
let mut t_966: u8 = 0u8;
let mut t_967: Big = Big::default();
let mut t_968: Big = Big::default();
let mut t_969: Big = Big::default();
let mut t_970: Big = Big::default();
let mut t_971: u8 = 0u8;
let mut t_972: u8 = 0u8;
let mut t_973: Big = Big::default();
let mut t_974: Big = Big::default();
let mut t_975: Big = Big::default();
let mut t_976: i64 = 0i64;
let mut r_977: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_978: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_979: i64 = 0i64;
let mut t_980: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_981: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_982: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_983: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_984: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_985: Arc<str> = Arc::<str>::from("");
let mut t_986: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_987: i64 = 0i64;
let mut t_988: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_989: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_990: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_991: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_992: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_993: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_994: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_995: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_996: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_997: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_998: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_999: u8 = 0u8;
let mut t_1000: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1001: i64 = 0i64;
let mut t_1002: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_1003: i64 = 0i64;
let mut t_1004: Big = Big::default();
let mut t_1005: Big = Big::default();
let mut t_1006: Big = Big::default();
let mut t_1007: Big = Big::default();
let mut t_1008: Big = Big::default();
let mut t_1009: u8 = 0u8;
let mut t_1010: Big = Big::default();
let mut t_1011: Big = Big::default();
let mut t_1012: Big = Big::default();
let mut t_1013: Big = Big::default();
let mut t_1014: u8 = 0u8;
let mut t_1015: u8 = 0u8;
let mut t_1016: Big = Big::default();
let mut t_1017: Big = Big::default();
let mut t_1018: Big = Big::default();
let mut t_1019: i64 = 0i64;
let mut r_1020: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_1021: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_1022: i64 = 0i64;
let mut t_1023: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1024: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1025: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1026: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1027: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1028: Arc<str> = Arc::<str>::from("");
let mut t_1029: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1030: i64 = 0i64;
let mut t_1031: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1032: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1033: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1034: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1035: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1036: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1037: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1038: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_1039: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1040: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1041: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1042: u8 = 0u8;
let mut t_1043: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1044: i64 = 0i64;
let mut t_1045: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_1046: i64 = 0i64;
let mut t_1047: Big = Big::default();
let mut t_1048: Big = Big::default();
let mut t_1049: Big = Big::default();
let mut t_1050: Big = Big::default();
let mut t_1051: Big = Big::default();
let mut t_1052: u8 = 0u8;
let mut t_1053: Big = Big::default();
let mut t_1054: Big = Big::default();
let mut t_1055: Big = Big::default();
let mut t_1056: Big = Big::default();
let mut t_1057: u8 = 0u8;
let mut t_1058: u8 = 0u8;
let mut t_1059: Big = Big::default();
let mut t_1060: Big = Big::default();
let mut t_1061: Big = Big::default();
let mut t_1062: i64 = 0i64;
let mut r_1063: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_1064: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
let mut v_1065: i64 = 0i64;
let mut t_1066: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1067: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1068: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1069: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1070: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1071: Arc<str> = Arc::<str>::from("");
let mut t_1072: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1073: i64 = 0i64;
let mut t_1074: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1075: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1076: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1077: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1078: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1079: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1080: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1081: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_1082: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1083: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_1084: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1085: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1086: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1087: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1088: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1089: u8 = 0u8;
let mut v_1090: i64 = 0i64;
let mut v_1091: Arc<str> = Arc::<str>::from("");
let mut v_1092: i64 = 0i64;
let mut v_1093: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_1094: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_1095: u8 = 0u8;
let mut v_1096: u8 = 0u8;
let mut v_1097: i64 = 0i64;
let mut v_1098: Arc<str> = Arc::<str>::from("");
let mut v_1099: i64 = 0i64;
let mut v_1100: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_1101: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_1102: u8 = 0u8;
let mut t_1103: u8 = 0u8;
let mut t_1104: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1105: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1106: u8 = 0u8;
let mut t_1107: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1108: i64 = 0i64;
let mut t_1109: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1110: Arc<str> = Arc::<str>::from("");
let mut t_1111: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1112: u8 = 0u8;
let mut t_1113: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1114: i64 = 0i64;
let mut t_1115: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1116: Arc<str> = Arc::<str>::from("");
let mut t_1117: Big = Big::default();
let mut t_1118: Arc<str> = Arc::<str>::from("");
let mut t_1119: Big = Big::default();
let mut t_1120: u8 = 0u8;
let mut t_1121: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_1122: Arc<str> = Arc::<str>::from("");
let mut t_1123: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_1124: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1125: i64 = 0i64;
let mut t_1126: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1127: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1128: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1129: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1130: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1131: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1132: i64 = 0i64;
let mut t_1133: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1134: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1135: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1136: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1137: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1138: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_1139: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1140: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1141: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1142: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1143: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1144: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1145: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1146: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1147: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1148: u8 = 0u8;
let mut r_1149: Arc<str> = Arc::<str>::from("");
let mut t_1150: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1151: i64 = 0i64;
let mut t_1152: Big = Big::default();
let mut t_1153: Arc<str> = Arc::<str>::from("");
let mut t_1154: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1155: Arc<str> = Arc::<str>::from("");
let mut t_1156: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1157: i64 = 0i64;
let mut t_1158: Big = Big::default();
let mut t_1159: Arc<str> = Arc::<str>::from("");
let mut t_1160: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1161: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1162: u64 = 0u64;
let mut t_1163: Big = Big::default();
let mut t_1164: Arc<str> = Arc::<str>::from("");
let mut t_1165: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1166: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1167: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1168: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1169: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_1170: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_1171: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Env = Tstrata_kernel_model_core_tenant_rule_language_Env::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_1171 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_0)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
t_3 = a1.f_0.clone();
t_4 = (&*(t_3))(v_1.clone());
r_1171 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(t_4, v_1, v_2);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
t_8 = a1.f_0.clone();
t_9 = (&*(t_8))(v_5.clone());
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_59b01493::C0 => {
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_42 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_10)) };
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
v_11 = __f0.clone();
t_12 = v_11.f_1.clone();
t_13 = (&*(t_12))(v_6.clone());
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_14 = __f0.clone();
{ let __nm_s = v_14.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_15 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_38 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_15)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_16 = __f0.clone();
t_17 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("following a reference"), v_14);
r_38 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_17)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_18 = __f0.clone();
t_19 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("following a reference"), v_14);
r_38 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_19)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("following a reference"), v_14);
r_38 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_21)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_22 = __f0.clone();
t_23 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("following a reference"), v_14);
r_38 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_23)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_24 = __f0.clone();
t_25 = a1.f_1.clone();
t_26 = (&*(t_25))(v_5.clone());
t_27 = (&*(t_26))(v_6);
t_28 = (&*(t_27))(v_24);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7ece02a5::C0(__f0) => {
v_29 = __f0.clone();
{ let __nm_s = v_29;
match &*__nm_s.v {
__nm_Tstd_Option_59b01493::C0 => {
t_30 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_33 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_30)) };
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
v_31 = __f0.clone();
t_32 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(v_31)) };
r_33 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(t_32, v_5, v_7);
}
_ => {
__nm_trap();
}
}
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_7ece02a5::C1(__f0) => {
v_34 = __f0.clone();
r_35 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
r_38 = r_35;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_36 = __f0.clone();
t_37 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("following a reference"), v_14);
r_38 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_37)) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_38;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_39 = __f0.clone();
t_40 = Tstrata_types_EvalError { f_0: v_39 };
r_41 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_40)) };
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_42;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_43 = __f0.clone();
t_44 = a1.f_3.clone();
t_45 = (&*(t_44))(v_43);
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_46 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_48 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_46)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_47 = __f0.clone();
r_48 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_47)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_48;
}
__nm_Tstrata_types_Expr::C4 => {
t_49 = a1.f_4.clone();
t_50 = (&*(t_49))(0u8);
t_51 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_50)) };
r_1171 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_51)) };
}
__nm_Tstrata_types_Expr::C5 => {
t_52 = a1.f_5.clone();
t_53 = (&*(t_52))(0u8);
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_54 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_57 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_54)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_55 = __f0.clone();
t_56 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_55)) };
r_57 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_56)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_57;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_58 = __f0.clone();
t_59 = a1.f_6.clone();
t_60 = v_58.f_0.clone();
t_61 = (&*(t_59))(t_60);
t_62 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_61)) };
r_1171 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_62)) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_63 = __f0.clone();
t_64 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_63, a1);
{ let __nm_s = t_64;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_65 = __f0.clone();
{ let __nm_s = v_65.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_66 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_80 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_66)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_67 = __f0.clone();
t_68 = ((v_67) ^ (1u8));
t_69 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_68)) };
r_80 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_69)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_70 = __f0.clone();
t_71 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("not"), v_65);
r_80 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_71)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_72 = __f0.clone();
t_73 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("not"), v_65);
r_80 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_73)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_74 = __f0.clone();
t_75 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("not"), v_65);
r_80 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_75)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_76 = __f0.clone();
t_77 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("not"), v_65);
r_80 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_77)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_78 = __f0.clone();
t_79 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("not"), v_65);
r_80 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_80;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_81 = __f0.clone();
r_82 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_81)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_82;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_83 = __f0.clone();
t_86 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_862bda5f { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_84(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>) };
t_87 = Arc::new(Vec::<Tstrata_types_Result_862bda5f>::new());
t_88 = 0u64;
t_89 = (v_83.len() as u64);
'l_L_90: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
if ((((t_88) >= (t_89)) as u8)) != 0 {
break 'l_L_90;
} else {
}
{ let __v = (&*(t_86.clone()))(v_83[__nm_ix(t_88)].clone()); __nm_push("strata.kernel.model_core.tenant_rule_language.eval", &mut t_87, __v); }
t_88 = (t_88).wrapping_add(1u64);
}
r_1171 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u(t_87, 0u8, Arc::<str>::from("and"));
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_91 = __f0.clone();
t_94 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_862bda5f { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_92(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>) };
t_95 = Arc::new(Vec::<Tstrata_types_Result_862bda5f>::new());
t_96 = 0u64;
t_97 = (v_91.len() as u64);
'l_L_98: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
if ((((t_96) >= (t_97)) as u8)) != 0 {
break 'l_L_98;
} else {
}
{ let __v = (&*(t_94.clone()))(v_91[__nm_ix(t_96)].clone()); __nm_push("strata.kernel.model_core.tenant_rule_language.eval", &mut t_95, __v); }
t_96 = (t_96).wrapping_add(1u64);
}
r_1171 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u(t_95, 1u8, Arc::<str>::from("or"));
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
{ let __nm_s = v_99;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_102 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_100, a1.clone());
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_103 = __f0.clone();
t_104 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_101, a1);
{ let __nm_s = t_104;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_105 = __f0.clone();
r_107 = k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u(v_103, v_105, 1u8);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_106 = __f0.clone();
r_107 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_106)) };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_107;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_108 = __f0.clone();
r_109 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_108)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_109;
}
__nm_Tstrata_types_CmpOp::C1 => {
t_110 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_100, a1.clone());
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_111 = __f0.clone();
t_112 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_101, a1);
{ let __nm_s = t_112;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_113 = __f0.clone();
r_115 = k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u(v_111, v_113, 0u8);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_114 = __f0.clone();
r_115 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_114)) };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_115;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_116 = __f0.clone();
r_117 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_116)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_117;
}
__nm_Tstrata_types_CmpOp::C2 => {
t_118 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_100, a1.clone());
{ let __nm_s = t_118;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_119 = __f0.clone();
t_120 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_101, a1);
{ let __nm_s = t_120;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_121 = __f0.clone();
t_124 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_122(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_126 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_119, v_121, t_124);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_125 = __f0.clone();
r_126 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_125)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_126;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_127 = __f0.clone();
r_128 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_127)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_128;
}
__nm_Tstrata_types_CmpOp::C3 => {
t_129 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_100, a1.clone());
{ let __nm_s = t_129;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_130 = __f0.clone();
t_131 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_101, a1);
{ let __nm_s = t_131;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_132 = __f0.clone();
t_135 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_133(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_137 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_130, v_132, t_135);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_136 = __f0.clone();
r_137 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_136)) };
}
_ => {
__nm_trap();
}
}
}
r_139 = r_137;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_138 = __f0.clone();
r_139 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_138)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_139;
}
__nm_Tstrata_types_CmpOp::C4 => {
t_140 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_100, a1.clone());
{ let __nm_s = t_140;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_141 = __f0.clone();
t_142 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_101, a1);
{ let __nm_s = t_142;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_143 = __f0.clone();
t_146 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_144(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_148 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_141, v_143, t_146);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_147 = __f0.clone();
r_148 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_147)) };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_148;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_149 = __f0.clone();
r_150 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_149)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_150;
}
__nm_Tstrata_types_CmpOp::C5 => {
t_151 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_100, a1.clone());
{ let __nm_s = t_151;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_152 = __f0.clone();
t_153 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_101, a1);
{ let __nm_s = t_153;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_154 = __f0.clone();
t_157 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_155(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_159 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_152, v_154, t_157);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_158 = __f0.clone();
r_159 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_158)) };
}
_ => {
__nm_trap();
}
}
}
r_161 = r_159;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_160 = __f0.clone();
r_161 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_160)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_161;
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_162;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_163 = __f0.clone();
v_164 = __f1.clone();
t_165 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_163, a1.clone());
{ let __nm_s = t_165;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_166 = __f0.clone();
t_167 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_164, a1);
{ let __nm_s = t_167;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_168 = __f0.clone();
{ let __nm_s = v_166.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_175 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_169 = __f0.clone();
r_175 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_170 = __f0.clone();
r_175 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_171 = __f0.clone();
r_175 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_172 = __f0.clone();
r_175 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_173 = __f0.clone();
r_175 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_174 = __f0.clone();
r_175 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_168.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_182 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_176 = __f0.clone();
r_182 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_177 = __f0.clone();
r_182 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_178 = __f0.clone();
r_182 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_179 = __f0.clone();
r_182 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_180 = __f0.clone();
r_182 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_181 = __f0.clone();
r_182 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_183 = ((r_175) | (r_182));
if (t_183) != 0 {
t_184 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_205 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_184)) };
} else {
{ let __nm_s = v_168.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_185 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_204 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_185)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_186 = __f0.clone();
t_187 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("in"), v_168);
r_204 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_187)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_188 = __f0.clone();
t_189 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("in"), v_168);
r_204 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_189)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_190 = __f0.clone();
t_191 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("in"), v_168);
r_204 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_191)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_192 = __f0.clone();
t_193 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("in"), v_168);
r_204 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_193)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_194 = __f0.clone();
t_195 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("in"), v_168);
r_204 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_195)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_196 = __f0.clone();
t_197 = 0u8;
t_199 = 0u64;
t_200 = (v_196.len() as u64);
'l_L_201: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
if ((((t_199) >= (t_200)) as u8)) != 0 {
break 'l_L_201;
} else {
}
t_198 = v_196[__nm_ix(t_199)].clone();
t_202 = k_strata_types_Value_eq_f48447d0_u(t_198, v_166.clone());
t_197 = ((t_197) | (t_202));
t_199 = (t_199).wrapping_add(1u64);
}
t_203 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_197)) };
r_204 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_203)) };
}
_ => {
__nm_trap();
}
}
}
r_205 = r_204;
}
r_207 = r_205;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_206 = __f0.clone();
r_207 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_206)) };
}
_ => {
__nm_trap();
}
}
}
r_209 = r_207;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_208 = __f0.clone();
r_209 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_208)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_209;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_210 = __f0.clone();
t_211 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_210, a1);
{ let __nm_s = t_211;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_212 = __f0.clone();
{ let __nm_s = v_212;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_219 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_213 = __f0.clone();
r_219 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_214 = __f0.clone();
r_219 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_215 = __f0.clone();
r_219 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_216 = __f0.clone();
r_219 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_217 = __f0.clone();
r_219 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_218 = __f0.clone();
r_219 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_220 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(r_219)) };
r_222 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_220)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_221 = __f0.clone();
r_222 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_221)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_222;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_223 = __f0.clone();
t_224 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_223, a1);
{ let __nm_s = t_224;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_225 = __f0.clone();
{ let __nm_s = v_225.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_226 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_244 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_226)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_227 = __f0.clone();
t_228 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("len"), v_225);
r_244 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_228)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_229 = __f0.clone();
t_230 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("len"), v_225);
r_244 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_230)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_231 = __f0.clone();
t_232 = k_std_str_chars_34ebed42(v_231);
t_233 = __nm_bofu((((t_232.len() as u64)) as u128));
if (((__nm_blt(t_233.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_233.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_234 = ((__nm_btos(t_233)) as i64);
t_235 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_234)) };
r_244 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_235)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_236 = __f0.clone();
t_237 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("len"), v_225);
r_244 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_237)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_238 = __f0.clone();
t_239 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("len"), v_225);
r_244 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_239)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_240 = __f0.clone();
t_241 = __nm_bofu((((v_240.len() as u64)) as u128));
if (((__nm_blt(t_241.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_241.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_242 = ((__nm_btos(t_241)) as i64);
t_243 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_242)) };
r_244 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_243)) };
}
_ => {
__nm_trap();
}
}
}
r_246 = r_244;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_245 = __f0.clone();
r_246 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_245)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_246;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_247 = __f0.clone();
t_248 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_247, a1);
{ let __nm_s = t_248;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_249 = __f0.clone();
{ let __nm_s = v_249.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_250 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_264 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_250)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_251 = __f0.clone();
t_252 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("lower"), v_249);
r_264 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_252)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_253 = __f0.clone();
t_254 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("lower"), v_249);
r_264 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_254)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_255 = __f0.clone();
t_256 = k_std_str_to_lowercase_dad1948f(v_255);
t_257 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_256)) };
r_264 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_257)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_258 = __f0.clone();
t_259 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("lower"), v_249);
r_264 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_259)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_260 = __f0.clone();
t_261 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("lower"), v_249);
r_264 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_261)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_262 = __f0.clone();
t_263 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("lower"), v_249);
r_264 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_263)) };
}
_ => {
__nm_trap();
}
}
}
r_266 = r_264;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_265 = __f0.clone();
r_266 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_265)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_266;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_267 = __f0.clone();
v_268 = __f1.clone();
t_269 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_267, a1.clone());
{ let __nm_s = t_269;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_270 = __f0.clone();
t_271 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_268, a1);
{ let __nm_s = t_271;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_272 = __f0.clone();
{ let __nm_s = v_270.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_279 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_273 = __f0.clone();
r_279 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_274 = __f0.clone();
r_279 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_275 = __f0.clone();
r_279 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_276 = __f0.clone();
r_279 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_277 = __f0.clone();
r_279 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_278 = __f0.clone();
r_279 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_272.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_286 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_280 = __f0.clone();
r_286 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_281 = __f0.clone();
r_286 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_282 = __f0.clone();
r_286 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_283 = __f0.clone();
r_286 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_284 = __f0.clone();
r_286 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_285 = __f0.clone();
r_286 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_287 = ((r_279) | (r_286));
if (t_287) != 0 {
t_288 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_323 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_288)) };
} else {
{ let __nm_s = v_270.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_289 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_322 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_289)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_290 = __f0.clone();
t_291 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("contains"), v_270);
r_322 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_291)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_292 = __f0.clone();
t_293 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("contains"), v_270);
r_322 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_293)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_294 = __f0.clone();
{ let __nm_s = v_272;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_295 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_309 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_295)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_296 = __f0.clone();
t_297 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("contains"), v_270);
r_309 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_297)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_298 = __f0.clone();
t_299 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("contains"), v_270);
r_309 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_299)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_300 = __f0.clone();
t_301 = k_std_str_contains_d3ca5232_u(v_294, v_300);
t_302 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_301)) };
r_309 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_302)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_303 = __f0.clone();
t_304 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("contains"), v_270);
r_309 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_304)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_305 = __f0.clone();
t_306 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("contains"), v_270);
r_309 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_306)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_307 = __f0.clone();
t_308 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("contains"), v_270);
r_309 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_308)) };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_309;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_310 = __f0.clone();
t_311 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("contains"), v_270);
r_322 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_311)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_312 = __f0.clone();
t_313 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("contains"), v_270);
r_322 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_313)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_314 = __f0.clone();
t_315 = 0u8;
t_317 = 0u64;
t_318 = (v_314.len() as u64);
'l_L_319: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
if ((((t_317) >= (t_318)) as u8)) != 0 {
break 'l_L_319;
} else {
}
t_316 = v_314[__nm_ix(t_317)].clone();
t_320 = k_strata_types_Value_eq_f48447d0_u(t_316, v_272.clone());
t_315 = ((t_315) | (t_320));
t_317 = (t_317).wrapping_add(1u64);
}
t_321 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_315)) };
r_322 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_321)) };
}
_ => {
__nm_trap();
}
}
}
r_323 = r_322;
}
r_325 = r_323;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_324 = __f0.clone();
r_325 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_324)) };
}
_ => {
__nm_trap();
}
}
}
r_327 = r_325;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_326 = __f0.clone();
r_327 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_326)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_327;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_328 = __f0.clone();
v_329 = __f1.clone();
t_330 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_328, a1.clone());
{ let __nm_s = t_330;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_331 = __f0.clone();
t_332 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_329, a1);
{ let __nm_s = t_332;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_333 = __f0.clone();
{ let __nm_s = v_331.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_340 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_334 = __f0.clone();
r_340 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_335 = __f0.clone();
r_340 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_336 = __f0.clone();
r_340 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_337 = __f0.clone();
r_340 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_338 = __f0.clone();
r_340 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_339 = __f0.clone();
r_340 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_333.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_347 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_341 = __f0.clone();
r_347 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_342 = __f0.clone();
r_347 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_343 = __f0.clone();
r_347 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_344 = __f0.clone();
r_347 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_345 = __f0.clone();
r_347 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_346 = __f0.clone();
r_347 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_348 = ((r_340) | (r_347));
if (t_348) != 0 {
t_349 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_378 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_349)) };
} else {
{ let __nm_s = v_331.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_350 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_377 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_350)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_351 = __f0.clone();
t_352 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("starts_with"), v_331);
r_377 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_352)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_353 = __f0.clone();
t_354 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("starts_with"), v_331);
r_377 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_354)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_355 = __f0.clone();
{ let __nm_s = v_333;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_356 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_370 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_356)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_357 = __f0.clone();
t_358 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("starts_with"), v_331);
r_370 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_358)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_359 = __f0.clone();
t_360 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("starts_with"), v_331);
r_370 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_360)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_361 = __f0.clone();
t_362 = k_std_str_starts_with_27c40306_u(v_355, v_361);
t_363 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_362)) };
r_370 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_363)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_364 = __f0.clone();
t_365 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("starts_with"), v_331);
r_370 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_365)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_366 = __f0.clone();
t_367 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("starts_with"), v_331);
r_370 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_367)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_368 = __f0.clone();
t_369 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("starts_with"), v_331);
r_370 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_369)) };
}
_ => {
__nm_trap();
}
}
}
r_377 = r_370;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_371 = __f0.clone();
t_372 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("starts_with"), v_331);
r_377 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_372)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_373 = __f0.clone();
t_374 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("starts_with"), v_331);
r_377 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_374)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_375 = __f0.clone();
t_376 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("starts_with"), v_331);
r_377 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_376)) };
}
_ => {
__nm_trap();
}
}
}
r_378 = r_377;
}
r_380 = r_378;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_379 = __f0.clone();
r_380 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_379)) };
}
_ => {
__nm_trap();
}
}
}
r_382 = r_380;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_381 = __f0.clone();
r_382 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_381)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_382;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_383 = __f0.clone();
t_384 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_383, a1);
{ let __nm_s = t_384;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_385 = __f0.clone();
{ let __nm_s = v_385.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_386 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_400 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_386)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_387 = __f0.clone();
t_388 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("is_slug"), v_385);
r_400 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_388)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_389 = __f0.clone();
t_390 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("is_slug"), v_385);
r_400 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_390)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_391 = __f0.clone();
t_392 = k_strata_kernel_model_core_tenant_rule_lan_138d018c(v_391);
t_393 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_392)) };
r_400 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_393)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_394 = __f0.clone();
t_395 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("is_slug"), v_385);
r_400 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_395)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_396 = __f0.clone();
t_397 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("is_slug"), v_385);
r_400 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_397)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_398 = __f0.clone();
t_399 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("is_slug"), v_385);
r_400 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_399)) };
}
_ => {
__nm_trap();
}
}
}
r_402 = r_400;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_401 = __f0.clone();
r_402 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_401)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_402;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_403 = __f0.clone();
t_404 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_403, a1);
{ let __nm_s = t_404;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_405 = __f0.clone();
{ let __nm_s = v_405.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_406 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_420 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_406)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_407 = __f0.clone();
t_408 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("graphemes"), v_405);
r_420 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_408)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_409 = __f0.clone();
t_410 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("graphemes"), v_405);
r_420 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_410)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_411 = __f0.clone();
t_412 = k_strata_kernel_model_core_tenant_rule_lan_f87ea597(v_411);
t_413 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_412)) };
r_420 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_413)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_414 = __f0.clone();
t_415 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("graphemes"), v_405);
r_420 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_415)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_416 = __f0.clone();
t_417 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("graphemes"), v_405);
r_420 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_417)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_418 = __f0.clone();
t_419 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("graphemes"), v_405);
r_420 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_419)) };
}
_ => {
__nm_trap();
}
}
}
r_422 = r_420;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_421 = __f0.clone();
r_422 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_421)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_422;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_423 = __f0.clone();
t_424 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_423, a1);
{ let __nm_s = t_424;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_425 = __f0.clone();
{ let __nm_s = v_425.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_426 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_440 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_426)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_427 = __f0.clone();
t_428 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("is_emoji"), v_425);
r_440 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_428)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_429 = __f0.clone();
t_430 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("is_emoji"), v_425);
r_440 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_430)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_431 = __f0.clone();
t_432 = k_strata_kernel_model_core_tenant_rule_lan_26aca3c2(v_431);
t_433 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_432)) };
r_440 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_433)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_434 = __f0.clone();
t_435 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("is_emoji"), v_425);
r_440 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_435)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_436 = __f0.clone();
t_437 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("is_emoji"), v_425);
r_440 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_437)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_438 = __f0.clone();
t_439 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("is_emoji"), v_425);
r_440 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_439)) };
}
_ => {
__nm_trap();
}
}
}
r_442 = r_440;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_441 = __f0.clone();
r_442 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_441)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_442;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_443 = __f0.clone();
v_444 = __f1.clone();
v_445 = __f2.clone();
v_446 = __f3.clone();
t_447 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_443, a1.clone());
{ let __nm_s = t_447;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_448 = __f0.clone();
t_449 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_444, a1.clone());
{ let __nm_s = t_449;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_450 = __f0.clone();
t_451 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_445);
{ let __nm_s = t_451;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_452 = __f0.clone();
t_453 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_446);
{ let __nm_s = t_453;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_454 = __f0.clone();
{ let __nm_s = v_448.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_461 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_455 = __f0.clone();
r_461 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_456 = __f0.clone();
r_461 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_457 = __f0.clone();
r_461 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_458 = __f0.clone();
r_461 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_459 = __f0.clone();
r_461 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_460 = __f0.clone();
r_461 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_450.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_468 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_462 = __f0.clone();
r_468 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_463 = __f0.clone();
r_468 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_464 = __f0.clone();
r_468 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_465 = __f0.clone();
r_468 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_466 = __f0.clone();
r_468 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_467 = __f0.clone();
r_468 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_469 = ((r_461) | (r_468));
if (t_469) != 0 {
t_470 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_506 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_470)) };
} else {
{ let __nm_s = v_448.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_471 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_505 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_471)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_472 = __f0.clone();
t_473 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ancestor_of"), v_448);
r_505 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_473)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_474 = __f0.clone();
t_475 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ancestor_of"), v_448);
r_505 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_475)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_476 = __f0.clone();
t_477 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ancestor_of"), v_448);
r_505 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_477)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_478 = __f0.clone();
t_479 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ancestor_of"), v_448);
r_505 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_479)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_480 = __f0.clone();
{ let __nm_s = v_450;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_481 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_502 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_481)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_482 = __f0.clone();
t_483 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ancestor_of"), v_448);
r_502 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_483)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_484 = __f0.clone();
t_485 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ancestor_of"), v_448);
r_502 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_485)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_486 = __f0.clone();
t_487 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ancestor_of"), v_448);
r_502 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_487)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_488 = __f0.clone();
t_489 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ancestor_of"), v_448);
r_502 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_489)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_490 = __f0.clone();
t_491 = a1.f_2.clone();
t_492 = (&*(t_491))(v_452);
t_493 = (&*(t_492))(v_454);
t_494 = (&*(t_493))(v_480);
t_495 = (&*(t_494))(v_490);
{ let __nm_s = t_495;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_496 = __f0.clone();
t_497 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(v_496)) };
r_499 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_497)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_498 = __f0.clone();
r_499 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_498)) };
}
_ => {
__nm_trap();
}
}
}
r_502 = r_499;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_500 = __f0.clone();
t_501 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ancestor_of"), v_448);
r_502 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_501)) };
}
_ => {
__nm_trap();
}
}
}
r_505 = r_502;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_503 = __f0.clone();
t_504 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ancestor_of"), v_448);
r_505 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_504)) };
}
_ => {
__nm_trap();
}
}
}
r_506 = r_505;
}
r_509 = r_506;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_507 = __f0.clone();
t_508 = Tstrata_types_EvalError { f_0: v_507 };
r_509 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_508)) };
}
_ => {
__nm_trap();
}
}
}
r_512 = r_509;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_510 = __f0.clone();
t_511 = Tstrata_types_EvalError { f_0: v_510 };
r_512 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_511)) };
}
_ => {
__nm_trap();
}
}
}
r_514 = r_512;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_513 = __f0.clone();
r_514 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_513)) };
}
_ => {
__nm_trap();
}
}
}
r_516 = r_514;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_515 = __f0.clone();
r_516 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_515)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_516;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_517 = __f0.clone();
v_518 = __f1.clone();
v_519 = __f2.clone();
t_520 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_517, a1.clone());
{ let __nm_s = t_520;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_521 = __f0.clone();
{ let __nm_s = v_521.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
tcp_a0 = v_519;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_522 = __f0.clone();
if (v_522) != 0 {
tcp_a0 = v_518;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
tcp_a0 = v_519;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
r_534 = r_523;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_524 = __f0.clone();
t_525 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("if"), v_521);
r_534 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_525)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_526 = __f0.clone();
t_527 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("if"), v_521);
r_534 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_527)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_528 = __f0.clone();
t_529 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("if"), v_521);
r_534 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_529)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_530 = __f0.clone();
t_531 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("if"), v_521);
r_534 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_531)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_532 = __f0.clone();
t_533 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("if"), v_521);
r_534 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_533)) };
}
_ => {
__nm_trap();
}
}
}
r_536 = r_534;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_535 = __f0.clone();
r_536 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_535)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_536;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_537 = __f0.clone();
v_538 = __f1.clone();
v_539 = __f2.clone();
{ let __nm_s = v_537;
match &*__nm_s.v {
__nm_Tstrata_types_ArithOp::C0 => {
t_540 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_538, a1.clone());
{ let __nm_s = t_540;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_541 = __f0.clone();
t_542 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_539, a1);
{ let __nm_s = t_542;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_543 = __f0.clone();
{ let __nm_s = v_541.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_550 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_544 = __f0.clone();
r_550 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_545 = __f0.clone();
r_550 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_546 = __f0.clone();
r_550 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_547 = __f0.clone();
r_550 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_548 = __f0.clone();
r_550 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_549 = __f0.clone();
r_550 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_543.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_557 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_551 = __f0.clone();
r_557 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_552 = __f0.clone();
r_557 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_553 = __f0.clone();
r_557 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_554 = __f0.clone();
r_557 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_555 = __f0.clone();
r_557 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_556 = __f0.clone();
r_557 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_558 = ((r_550) | (r_557));
if (t_558) != 0 {
t_559 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_658 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_559)) };
} else {
{ let __nm_s = v_541.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_560 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_657 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_560)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_561 = __f0.clone();
t_562 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_541);
r_657 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_562)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_563 = __f0.clone();
{ let __nm_s = v_543.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_564 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_606 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_564)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_565 = __f0.clone();
t_566 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_543);
r_606 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_566)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_567 = __f0.clone();
t_568 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_563);
{ let __nm_s = t_568;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_569 = __f0.clone();
t_570 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_567);
{ let __nm_s = t_570;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_571 = __f0.clone();
t_572 = __nm_blit("9223372036854775808");
t_573 = __nm_bneg(t_572);
t_574 = __nm_bofs(((v_569) as i128));
t_575 = __nm_bofs(((v_571) as i128));
t_576 = __nm_badd(t_574, t_575);
t_577 = __nm_ble(t_573, t_576);
t_578 = __nm_bofs(((v_569) as i128));
t_579 = __nm_bofs(((v_571) as i128));
t_580 = __nm_badd(t_578, t_579);
t_581 = Big::S(9223372036854775807i64);
t_582 = __nm_ble(t_580, t_581);
t_583 = ((t_577) & (t_582));
if (t_583) != 0 {
t_584 = __nm_bofs(((v_569) as i128));
t_585 = __nm_bofs(((v_571) as i128));
t_586 = __nm_badd(t_584, t_585);
if (((__nm_blt(t_586.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_586.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_587 = ((__nm_btos(t_586)) as i64);
r_588 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_587)) };
} else {
r_588 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
t_589 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_588);
{ let __nm_s = t_589;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_590 = __f0.clone();
t_591 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_590)) };
r_593 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_591)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_592 = __f0.clone();
r_593 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_592)) };
}
_ => {
__nm_trap();
}
}
}
r_595 = r_593;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_594 = __f0.clone();
r_595 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_594)) };
}
_ => {
__nm_trap();
}
}
}
r_597 = r_595;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_596 = __f0.clone();
r_597 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_596)) };
}
_ => {
__nm_trap();
}
}
}
r_606 = r_597;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_598 = __f0.clone();
t_599 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_543);
r_606 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_599)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_600 = __f0.clone();
t_601 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_543);
r_606 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_601)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_602 = __f0.clone();
t_603 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_543);
r_606 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_603)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_604 = __f0.clone();
t_605 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_543);
r_606 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_605)) };
}
_ => {
__nm_trap();
}
}
}
r_657 = r_606;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_607 = __f0.clone();
t_608 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_541);
r_657 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_608)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_609 = __f0.clone();
{ let __nm_s = v_543.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_610 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_543);
r_652 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_610)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_611 = __f0.clone();
t_612 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_543);
r_652 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_612)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_613 = __f0.clone();
t_614 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_609);
{ let __nm_s = t_614;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_615 = __f0.clone();
t_616 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_613);
{ let __nm_s = t_616;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_617 = __f0.clone();
t_618 = __nm_blit("9223372036854775808");
t_619 = __nm_bneg(t_618);
t_620 = __nm_bofs(((v_615) as i128));
t_621 = __nm_bofs(((v_617) as i128));
t_622 = __nm_badd(t_620, t_621);
t_623 = __nm_ble(t_619, t_622);
t_624 = __nm_bofs(((v_615) as i128));
t_625 = __nm_bofs(((v_617) as i128));
t_626 = __nm_badd(t_624, t_625);
t_627 = Big::S(9223372036854775807i64);
t_628 = __nm_ble(t_626, t_627);
t_629 = ((t_623) & (t_628));
if (t_629) != 0 {
t_630 = __nm_bofs(((v_615) as i128));
t_631 = __nm_bofs(((v_617) as i128));
t_632 = __nm_badd(t_630, t_631);
if (((__nm_blt(t_632.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_632.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_633 = ((__nm_btos(t_632)) as i64);
r_634 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_633)) };
} else {
r_634 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
t_635 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_634);
{ let __nm_s = t_635;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_636 = __f0.clone();
t_637 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_636)) };
r_639 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_637)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_638 = __f0.clone();
r_639 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_638)) };
}
_ => {
__nm_trap();
}
}
}
r_641 = r_639;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_640 = __f0.clone();
r_641 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_640)) };
}
_ => {
__nm_trap();
}
}
}
r_643 = r_641;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_642 = __f0.clone();
r_643 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_642)) };
}
_ => {
__nm_trap();
}
}
}
r_652 = r_643;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_644 = __f0.clone();
t_645 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_543);
r_652 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_645)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_646 = __f0.clone();
t_647 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_543);
r_652 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_647)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_648 = __f0.clone();
t_649 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_543);
r_652 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_649)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_650 = __f0.clone();
t_651 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_543);
r_652 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_651)) };
}
_ => {
__nm_trap();
}
}
}
r_657 = r_652;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_653 = __f0.clone();
t_654 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_541);
r_657 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_654)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_655 = __f0.clone();
t_656 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("+"), v_541);
r_657 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_656)) };
}
_ => {
__nm_trap();
}
}
}
r_658 = r_657;
}
r_660 = r_658;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_659 = __f0.clone();
r_660 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_659)) };
}
_ => {
__nm_trap();
}
}
}
r_662 = r_660;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_661 = __f0.clone();
r_662 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_661)) };
}
_ => {
__nm_trap();
}
}
}
r_867 = r_662;
}
__nm_Tstrata_types_ArithOp::C1 => {
t_663 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_538, a1.clone());
{ let __nm_s = t_663;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_664 = __f0.clone();
t_665 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_539, a1);
{ let __nm_s = t_665;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_666 = __f0.clone();
{ let __nm_s = v_664.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_673 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_667 = __f0.clone();
r_673 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_668 = __f0.clone();
r_673 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_669 = __f0.clone();
r_673 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_670 = __f0.clone();
r_673 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_671 = __f0.clone();
r_673 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_672 = __f0.clone();
r_673 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_666.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_680 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_674 = __f0.clone();
r_680 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_675 = __f0.clone();
r_680 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_676 = __f0.clone();
r_680 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_677 = __f0.clone();
r_680 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_678 = __f0.clone();
r_680 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_679 = __f0.clone();
r_680 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_681 = ((r_673) | (r_680));
if (t_681) != 0 {
t_682 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_781 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_682)) };
} else {
{ let __nm_s = v_664.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_683 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_780 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_683)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_684 = __f0.clone();
t_685 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_664);
r_780 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_685)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_686 = __f0.clone();
{ let __nm_s = v_666.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_687 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_729 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_687)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_688 = __f0.clone();
t_689 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_666);
r_729 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_689)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_690 = __f0.clone();
t_691 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_686);
{ let __nm_s = t_691;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_692 = __f0.clone();
t_693 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_690);
{ let __nm_s = t_693;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_694 = __f0.clone();
t_695 = __nm_blit("9223372036854775808");
t_696 = __nm_bneg(t_695);
t_697 = __nm_bofs(((v_692) as i128));
t_698 = __nm_bofs(((v_694) as i128));
t_699 = __nm_bsub(t_697, t_698);
t_700 = __nm_ble(t_696, t_699);
t_701 = __nm_bofs(((v_692) as i128));
t_702 = __nm_bofs(((v_694) as i128));
t_703 = __nm_bsub(t_701, t_702);
t_704 = Big::S(9223372036854775807i64);
t_705 = __nm_ble(t_703, t_704);
t_706 = ((t_700) & (t_705));
if (t_706) != 0 {
t_707 = __nm_bofs(((v_692) as i128));
t_708 = __nm_bofs(((v_694) as i128));
t_709 = __nm_bsub(t_707, t_708);
if (((__nm_blt(t_709.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_709.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_710 = ((__nm_btos(t_709)) as i64);
r_711 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_710)) };
} else {
r_711 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
t_712 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_711);
{ let __nm_s = t_712;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_713 = __f0.clone();
t_714 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_713)) };
r_716 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_714)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_715 = __f0.clone();
r_716 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_715)) };
}
_ => {
__nm_trap();
}
}
}
r_718 = r_716;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_717 = __f0.clone();
r_718 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_717)) };
}
_ => {
__nm_trap();
}
}
}
r_720 = r_718;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_719 = __f0.clone();
r_720 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_719)) };
}
_ => {
__nm_trap();
}
}
}
r_729 = r_720;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_721 = __f0.clone();
t_722 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_666);
r_729 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_722)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_723 = __f0.clone();
t_724 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_666);
r_729 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_724)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_725 = __f0.clone();
t_726 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_666);
r_729 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_726)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_727 = __f0.clone();
t_728 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_666);
r_729 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_728)) };
}
_ => {
__nm_trap();
}
}
}
r_780 = r_729;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_730 = __f0.clone();
t_731 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_664);
r_780 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_731)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_732 = __f0.clone();
{ let __nm_s = v_666.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_733 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_666);
r_775 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_733)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_734 = __f0.clone();
t_735 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_666);
r_775 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_735)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_736 = __f0.clone();
t_737 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_732);
{ let __nm_s = t_737;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_738 = __f0.clone();
t_739 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_736);
{ let __nm_s = t_739;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_740 = __f0.clone();
t_741 = __nm_blit("9223372036854775808");
t_742 = __nm_bneg(t_741);
t_743 = __nm_bofs(((v_738) as i128));
t_744 = __nm_bofs(((v_740) as i128));
t_745 = __nm_bsub(t_743, t_744);
t_746 = __nm_ble(t_742, t_745);
t_747 = __nm_bofs(((v_738) as i128));
t_748 = __nm_bofs(((v_740) as i128));
t_749 = __nm_bsub(t_747, t_748);
t_750 = Big::S(9223372036854775807i64);
t_751 = __nm_ble(t_749, t_750);
t_752 = ((t_746) & (t_751));
if (t_752) != 0 {
t_753 = __nm_bofs(((v_738) as i128));
t_754 = __nm_bofs(((v_740) as i128));
t_755 = __nm_bsub(t_753, t_754);
if (((__nm_blt(t_755.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_755.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_756 = ((__nm_btos(t_755)) as i64);
r_757 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_756)) };
} else {
r_757 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
t_758 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_757);
{ let __nm_s = t_758;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_759 = __f0.clone();
t_760 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_759)) };
r_762 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_760)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_761 = __f0.clone();
r_762 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_761)) };
}
_ => {
__nm_trap();
}
}
}
r_764 = r_762;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_763 = __f0.clone();
r_764 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_763)) };
}
_ => {
__nm_trap();
}
}
}
r_766 = r_764;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_765 = __f0.clone();
r_766 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_765)) };
}
_ => {
__nm_trap();
}
}
}
r_775 = r_766;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_767 = __f0.clone();
t_768 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_666);
r_775 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_768)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_769 = __f0.clone();
t_770 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_666);
r_775 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_770)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_771 = __f0.clone();
t_772 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_666);
r_775 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_772)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_773 = __f0.clone();
t_774 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_666);
r_775 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_774)) };
}
_ => {
__nm_trap();
}
}
}
r_780 = r_775;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_776 = __f0.clone();
t_777 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_664);
r_780 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_777)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_778 = __f0.clone();
t_779 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("-"), v_664);
r_780 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_779)) };
}
_ => {
__nm_trap();
}
}
}
r_781 = r_780;
}
r_783 = r_781;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_782 = __f0.clone();
r_783 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_782)) };
}
_ => {
__nm_trap();
}
}
}
r_785 = r_783;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_784 = __f0.clone();
r_785 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_784)) };
}
_ => {
__nm_trap();
}
}
}
r_867 = r_785;
}
__nm_Tstrata_types_ArithOp::C2 => {
t_786 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_538, a1.clone());
{ let __nm_s = t_786;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_787 = __f0.clone();
t_788 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_539, a1);
{ let __nm_s = t_788;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_789 = __f0.clone();
{ let __nm_s = v_787.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_796 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_790 = __f0.clone();
r_796 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_791 = __f0.clone();
r_796 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_792 = __f0.clone();
r_796 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_793 = __f0.clone();
r_796 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_794 = __f0.clone();
r_796 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_795 = __f0.clone();
r_796 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_789.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_803 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_797 = __f0.clone();
r_803 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_798 = __f0.clone();
r_803 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_799 = __f0.clone();
r_803 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_800 = __f0.clone();
r_803 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_801 = __f0.clone();
r_803 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_802 = __f0.clone();
r_803 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_804 = ((r_796) | (r_803));
if (t_804) != 0 {
t_805 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_862 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_805)) };
} else {
{ let __nm_s = v_787.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_806 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_861 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_806)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_807 = __f0.clone();
t_808 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("*"), v_787);
r_861 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_808)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_809 = __f0.clone();
{ let __nm_s = v_789.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_810 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_852 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_810)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_811 = __f0.clone();
t_812 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("*"), v_789);
r_852 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_812)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_813 = __f0.clone();
t_814 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_809);
{ let __nm_s = t_814;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_815 = __f0.clone();
t_816 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_813);
{ let __nm_s = t_816;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_817 = __f0.clone();
t_818 = __nm_blit("9223372036854775808");
t_819 = __nm_bneg(t_818);
t_820 = __nm_bofs(((v_815) as i128));
t_821 = __nm_bofs(((v_817) as i128));
t_822 = __nm_bmul(t_820, t_821);
t_823 = __nm_ble(t_819, t_822);
t_824 = __nm_bofs(((v_815) as i128));
t_825 = __nm_bofs(((v_817) as i128));
t_826 = __nm_bmul(t_824, t_825);
t_827 = Big::S(9223372036854775807i64);
t_828 = __nm_ble(t_826, t_827);
t_829 = ((t_823) & (t_828));
if (t_829) != 0 {
t_830 = __nm_bofs(((v_815) as i128));
t_831 = __nm_bofs(((v_817) as i128));
t_832 = __nm_bmul(t_830, t_831);
if (((__nm_blt(t_832.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_832.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_833 = ((__nm_btos(t_832)) as i64);
r_834 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_833)) };
} else {
r_834 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
t_835 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_834);
{ let __nm_s = t_835;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_836 = __f0.clone();
t_837 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_836)) };
r_839 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_837)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_838 = __f0.clone();
r_839 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_838)) };
}
_ => {
__nm_trap();
}
}
}
r_841 = r_839;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_840 = __f0.clone();
r_841 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_840)) };
}
_ => {
__nm_trap();
}
}
}
r_843 = r_841;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_842 = __f0.clone();
r_843 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_842)) };
}
_ => {
__nm_trap();
}
}
}
r_852 = r_843;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_844 = __f0.clone();
t_845 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("*"), v_789);
r_852 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_845)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_846 = __f0.clone();
t_847 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("*"), v_789);
r_852 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_847)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_848 = __f0.clone();
t_849 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("*"), v_789);
r_852 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_849)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_850 = __f0.clone();
t_851 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("*"), v_789);
r_852 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_851)) };
}
_ => {
__nm_trap();
}
}
}
r_861 = r_852;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_853 = __f0.clone();
t_854 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("*"), v_787);
r_861 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_854)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_855 = __f0.clone();
t_856 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("*"), v_787);
r_861 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_856)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_857 = __f0.clone();
t_858 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("*"), v_787);
r_861 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_858)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_859 = __f0.clone();
t_860 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("*"), v_787);
r_861 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_860)) };
}
_ => {
__nm_trap();
}
}
}
r_862 = r_861;
}
r_864 = r_862;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_863 = __f0.clone();
r_864 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_863)) };
}
_ => {
__nm_trap();
}
}
}
r_866 = r_864;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_865 = __f0.clone();
r_866 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_865)) };
}
_ => {
__nm_trap();
}
}
}
r_867 = r_866;
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_867;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_868 = __f0.clone();
v_869 = __f1.clone();
t_870 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_868, a1.clone());
{ let __nm_s = t_870;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_871 = __f0.clone();
t_872 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_869, a1);
{ let __nm_s = t_872;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_873 = __f0.clone();
{ let __nm_s = v_871.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_880 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_874 = __f0.clone();
r_880 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_875 = __f0.clone();
r_880 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_876 = __f0.clone();
r_880 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_877 = __f0.clone();
r_880 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_878 = __f0.clone();
r_880 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_879 = __f0.clone();
r_880 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_873.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_887 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_881 = __f0.clone();
r_887 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_882 = __f0.clone();
r_887 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_883 = __f0.clone();
r_887 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_884 = __f0.clone();
r_887 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_885 = __f0.clone();
r_887 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_886 = __f0.clone();
r_887 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_888 = ((r_880) | (r_887));
if (t_888) != 0 {
t_889 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_946 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_889)) };
} else {
{ let __nm_s = v_871.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_890 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_945 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_890)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_891 = __f0.clone();
t_892 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ms_between"), v_871);
r_945 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_892)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_893 = __f0.clone();
t_894 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ms_between"), v_871);
r_945 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_894)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_895 = __f0.clone();
t_896 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ms_between"), v_871);
r_945 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_896)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_897 = __f0.clone();
{ let __nm_s = v_873.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_898 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_940 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_898)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_899 = __f0.clone();
t_900 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ms_between"), v_873);
r_940 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_900)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_901 = __f0.clone();
t_902 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ms_between"), v_873);
r_940 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_902)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_903 = __f0.clone();
t_904 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ms_between"), v_873);
r_940 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_904)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_905 = __f0.clone();
t_906 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_905);
{ let __nm_s = t_906;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_907 = __f0.clone();
t_908 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_897);
{ let __nm_s = t_908;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_909 = __f0.clone();
t_910 = __nm_blit("9223372036854775808");
t_911 = __nm_bneg(t_910);
t_912 = __nm_bofs(((v_907) as i128));
t_913 = __nm_bofs(((v_909) as i128));
t_914 = __nm_bsub(t_912, t_913);
t_915 = __nm_ble(t_911, t_914);
t_916 = __nm_bofs(((v_907) as i128));
t_917 = __nm_bofs(((v_909) as i128));
t_918 = __nm_bsub(t_916, t_917);
t_919 = Big::S(9223372036854775807i64);
t_920 = __nm_ble(t_918, t_919);
t_921 = ((t_915) & (t_920));
if (t_921) != 0 {
t_922 = __nm_bofs(((v_907) as i128));
t_923 = __nm_bofs(((v_909) as i128));
t_924 = __nm_bsub(t_922, t_923);
if (((__nm_blt(t_924.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_924.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_925 = ((__nm_btos(t_924)) as i64);
r_926 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_925)) };
} else {
r_926 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
t_927 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_926);
{ let __nm_s = t_927;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_928 = __f0.clone();
t_929 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_928)) };
r_931 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_929)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_930 = __f0.clone();
r_931 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_930)) };
}
_ => {
__nm_trap();
}
}
}
r_933 = r_931;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_932 = __f0.clone();
r_933 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_932)) };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_933;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_934 = __f0.clone();
r_935 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_934)) };
}
_ => {
__nm_trap();
}
}
}
r_940 = r_935;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_936 = __f0.clone();
t_937 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ms_between"), v_873);
r_940 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_937)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_938 = __f0.clone();
t_939 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ms_between"), v_873);
r_940 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_939)) };
}
_ => {
__nm_trap();
}
}
}
r_945 = r_940;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_941 = __f0.clone();
t_942 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ms_between"), v_871);
r_945 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_942)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_943 = __f0.clone();
t_944 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ms_between"), v_871);
r_945 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_944)) };
}
_ => {
__nm_trap();
}
}
}
r_946 = r_945;
}
r_948 = r_946;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_947 = __f0.clone();
r_948 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_947)) };
}
_ => {
__nm_trap();
}
}
}
r_950 = r_948;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_949 = __f0.clone();
r_950 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_949)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_950;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_951 = __f0.clone();
v_952 = __f1.clone();
{ let __nm_s = v_951;
match &*__nm_s.v {
__nm_Tstrata_types_DurationUnit::C0 => {
t_953 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_952, a1);
{ let __nm_s = t_953;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_954 = __f0.clone();
{ let __nm_s = v_954.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_955 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_993 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_955)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_956 = __f0.clone();
t_957 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("days"), v_954);
r_993 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_957)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_958 = __f0.clone();
t_959 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_958);
{ let __nm_s = t_959;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_960 = __f0.clone();
t_961 = __nm_blit("9223372036854775808");
t_962 = __nm_bneg(t_961);
t_963 = __nm_bofs(((v_960) as i128));
t_964 = Big::S(86400000i64);
t_965 = __nm_bmul(t_963, t_964);
t_966 = __nm_ble(t_962, t_965);
t_967 = __nm_bofs(((v_960) as i128));
t_968 = Big::S(86400000i64);
t_969 = __nm_bmul(t_967, t_968);
t_970 = Big::S(9223372036854775807i64);
t_971 = __nm_ble(t_969, t_970);
t_972 = ((t_966) & (t_971));
if (t_972) != 0 {
t_973 = __nm_bofs(((v_960) as i128));
t_974 = Big::S(86400000i64);
t_975 = __nm_bmul(t_973, t_974);
if (((__nm_blt(t_975.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_975.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_976 = ((__nm_btos(t_975)) as i64);
r_977 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_976)) };
} else {
r_977 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
t_978 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_977);
{ let __nm_s = t_978;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_979 = __f0.clone();
t_980 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_979)) };
r_982 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_980)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_981 = __f0.clone();
r_982 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_981)) };
}
_ => {
__nm_trap();
}
}
}
r_984 = r_982;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_983 = __f0.clone();
r_984 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_983)) };
}
_ => {
__nm_trap();
}
}
}
r_993 = r_984;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_985 = __f0.clone();
t_986 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("days"), v_954);
r_993 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_986)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_987 = __f0.clone();
t_988 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("days"), v_954);
r_993 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_988)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_989 = __f0.clone();
t_990 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("days"), v_954);
r_993 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_990)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_991 = __f0.clone();
t_992 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("days"), v_954);
r_993 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_992)) };
}
_ => {
__nm_trap();
}
}
}
r_995 = r_993;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_994 = __f0.clone();
r_995 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_994)) };
}
_ => {
__nm_trap();
}
}
}
r_1082 = r_995;
}
__nm_Tstrata_types_DurationUnit::C1 => {
t_996 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_952, a1);
{ let __nm_s = t_996;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_997 = __f0.clone();
{ let __nm_s = v_997.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_998 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_1036 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_998)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_999 = __f0.clone();
t_1000 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("hours"), v_997);
r_1036 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1000)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1001 = __f0.clone();
t_1002 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_1001);
{ let __nm_s = t_1002;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_1003 = __f0.clone();
t_1004 = __nm_blit("9223372036854775808");
t_1005 = __nm_bneg(t_1004);
t_1006 = __nm_bofs(((v_1003) as i128));
t_1007 = Big::S(3600000i64);
t_1008 = __nm_bmul(t_1006, t_1007);
t_1009 = __nm_ble(t_1005, t_1008);
t_1010 = __nm_bofs(((v_1003) as i128));
t_1011 = Big::S(3600000i64);
t_1012 = __nm_bmul(t_1010, t_1011);
t_1013 = Big::S(9223372036854775807i64);
t_1014 = __nm_ble(t_1012, t_1013);
t_1015 = ((t_1009) & (t_1014));
if (t_1015) != 0 {
t_1016 = __nm_bofs(((v_1003) as i128));
t_1017 = Big::S(3600000i64);
t_1018 = __nm_bmul(t_1016, t_1017);
if (((__nm_blt(t_1018.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_1018.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_1019 = ((__nm_btos(t_1018)) as i64);
r_1020 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_1019)) };
} else {
r_1020 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
t_1021 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_1020);
{ let __nm_s = t_1021;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_1022 = __f0.clone();
t_1023 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_1022)) };
r_1025 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1023)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_1024 = __f0.clone();
r_1025 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1024)) };
}
_ => {
__nm_trap();
}
}
}
r_1027 = r_1025;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_1026 = __f0.clone();
r_1027 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1026)) };
}
_ => {
__nm_trap();
}
}
}
r_1036 = r_1027;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_1028 = __f0.clone();
t_1029 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("hours"), v_997);
r_1036 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1029)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_1030 = __f0.clone();
t_1031 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("hours"), v_997);
r_1036 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1031)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_1032 = __f0.clone();
t_1033 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("hours"), v_997);
r_1036 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1033)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_1034 = __f0.clone();
t_1035 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("hours"), v_997);
r_1036 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1035)) };
}
_ => {
__nm_trap();
}
}
}
r_1038 = r_1036;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_1037 = __f0.clone();
r_1038 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1037)) };
}
_ => {
__nm_trap();
}
}
}
r_1082 = r_1038;
}
__nm_Tstrata_types_DurationUnit::C2 => {
t_1039 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_952, a1);
{ let __nm_s = t_1039;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_1040 = __f0.clone();
{ let __nm_s = v_1040.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_1041 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_1079 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1041)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1042 = __f0.clone();
t_1043 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("minutes"), v_1040);
r_1079 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1043)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1044 = __f0.clone();
t_1045 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_1044);
{ let __nm_s = t_1045;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_1046 = __f0.clone();
t_1047 = __nm_blit("9223372036854775808");
t_1048 = __nm_bneg(t_1047);
t_1049 = __nm_bofs(((v_1046) as i128));
t_1050 = Big::S(60000i64);
t_1051 = __nm_bmul(t_1049, t_1050);
t_1052 = __nm_ble(t_1048, t_1051);
t_1053 = __nm_bofs(((v_1046) as i128));
t_1054 = Big::S(60000i64);
t_1055 = __nm_bmul(t_1053, t_1054);
t_1056 = Big::S(9223372036854775807i64);
t_1057 = __nm_ble(t_1055, t_1056);
t_1058 = ((t_1052) & (t_1057));
if (t_1058) != 0 {
t_1059 = __nm_bofs(((v_1046) as i128));
t_1060 = Big::S(60000i64);
t_1061 = __nm_bmul(t_1059, t_1060);
if (((__nm_blt(t_1061.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_1061.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_1062 = ((__nm_btos(t_1061)) as i64);
r_1063 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_1062)) };
} else {
r_1063 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
t_1064 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_1063);
{ let __nm_s = t_1064;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
v_1065 = __f0.clone();
t_1066 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_1065)) };
r_1068 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1066)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_1067 = __f0.clone();
r_1068 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1067)) };
}
_ => {
__nm_trap();
}
}
}
r_1070 = r_1068;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
v_1069 = __f0.clone();
r_1070 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1069)) };
}
_ => {
__nm_trap();
}
}
}
r_1079 = r_1070;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_1071 = __f0.clone();
t_1072 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("minutes"), v_1040);
r_1079 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1072)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_1073 = __f0.clone();
t_1074 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("minutes"), v_1040);
r_1079 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1074)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_1075 = __f0.clone();
t_1076 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("minutes"), v_1040);
r_1079 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1076)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_1077 = __f0.clone();
t_1078 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("minutes"), v_1040);
r_1079 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1078)) };
}
_ => {
__nm_trap();
}
}
}
r_1081 = r_1079;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_1080 = __f0.clone();
r_1081 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1080)) };
}
_ => {
__nm_trap();
}
}
}
r_1082 = r_1081;
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_1082;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_1083 = __f0.clone();
v_1084 = __f1.clone();
t_1085 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1083, a1.clone());
{ let __nm_s = t_1085;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_1086 = __f0.clone();
t_1087 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1084, a1);
{ let __nm_s = t_1087;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_1088 = __f0.clone();
{ let __nm_s = v_1086.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1095 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1089 = __f0.clone();
r_1095 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1090 = __f0.clone();
r_1095 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_1091 = __f0.clone();
r_1095 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_1092 = __f0.clone();
r_1095 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_1093 = __f0.clone();
r_1095 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_1094 = __f0.clone();
r_1095 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_1088.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1102 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1096 = __f0.clone();
r_1102 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1097 = __f0.clone();
r_1102 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_1098 = __f0.clone();
r_1102 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_1099 = __f0.clone();
r_1102 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_1100 = __f0.clone();
r_1102 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_1101 = __f0.clone();
r_1102 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_1103 = ((r_1095) | (r_1102));
if (t_1103) != 0 {
t_1104 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_1139 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1104)) };
} else {
{ let __nm_s = v_1086.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_1105 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_1138 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1105)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1106 = __f0.clone();
t_1107 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("concat"), v_1086);
r_1138 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1107)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1108 = __f0.clone();
t_1109 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("concat"), v_1086);
r_1138 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1109)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_1110 = __f0.clone();
{ let __nm_s = v_1088.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_1111 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_1131 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1111)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1112 = __f0.clone();
t_1113 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("concat"), v_1088);
r_1131 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1113)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1114 = __f0.clone();
t_1115 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("concat"), v_1088);
r_1131 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1115)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_1116 = __f0.clone();
t_1117 = k_strata_kernel_model_core_tenant_rule_lan_ecc8bafc(0u8);
t_1118 = __nm_cat(&*(v_1110.clone()), &*(v_1116.clone()));
t_1119 = __nm_bofu(((__nm_sblen(&*(t_1118))) as u128));
t_1120 = __nm_blt(t_1117, t_1119);
if (t_1120) != 0 {
t_1121 = Tstrata_types_EvalError { f_0: Arc::<str>::from("string-too-long") };
r_1124 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1121)) };
} else {
t_1122 = __nm_cat(&*(v_1110), &*(v_1116));
t_1123 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1122)) };
r_1124 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1123)) };
}
r_1131 = r_1124;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_1125 = __f0.clone();
t_1126 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("concat"), v_1088);
r_1131 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1126)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_1127 = __f0.clone();
t_1128 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("concat"), v_1088);
r_1131 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1128)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_1129 = __f0.clone();
t_1130 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("concat"), v_1088);
r_1131 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1130)) };
}
_ => {
__nm_trap();
}
}
}
r_1138 = r_1131;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_1132 = __f0.clone();
t_1133 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("concat"), v_1086);
r_1138 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1133)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_1134 = __f0.clone();
t_1135 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("concat"), v_1086);
r_1138 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1135)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_1136 = __f0.clone();
t_1137 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("concat"), v_1086);
r_1138 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1137)) };
}
_ => {
__nm_trap();
}
}
}
r_1139 = r_1138;
}
r_1141 = r_1139;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_1140 = __f0.clone();
r_1141 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1140)) };
}
_ => {
__nm_trap();
}
}
}
r_1143 = r_1141;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_1142 = __f0.clone();
r_1143 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1142)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_1143;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_1144 = __f0.clone();
t_1145 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1144, a1);
{ let __nm_s = t_1145;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_1146 = __f0.clone();
{ let __nm_s = v_1146.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_1147 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_1168 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1147)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1148 = __f0.clone();
if (v_1148) != 0 {
r_1149 = Arc::<str>::from("true");
} else {
r_1149 = Arc::<str>::from("false");
}
t_1150 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(r_1149)) };
r_1168 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1150)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1151 = __f0.clone();
t_1152 = __nm_bofs(((v_1151) as i128));
t_1153 = __nm_bdec(t_1152);
t_1154 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1153)) };
r_1168 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1154)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_1155 = __f0.clone();
t_1156 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_1155)) };
r_1168 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1156)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_1157 = __f0.clone();
t_1158 = __nm_bofs(((v_1157) as i128));
t_1159 = __nm_bdec(t_1158);
t_1160 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1159)) };
r_1168 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1160)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_1161 = __f0.clone();
t_1162 = v_1161.f_0.clone();
t_1163 = __nm_bofu(((t_1162) as u128));
t_1164 = __nm_bdec(t_1163);
t_1165 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1164)) };
r_1168 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1165)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_1166 = __f0.clone();
t_1167 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("text"), v_1146);
r_1168 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1167)) };
}
_ => {
__nm_trap();
}
}
}
r_1170 = r_1168;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_1169 = __f0.clone();
r_1170 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1169)) };
}
_ => {
__nm_trap();
}
}
}
r_1171 = r_1170;
}
_ => {
__nm_trap();
}
}
}
return r_1171;
}
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_122(mut a0: Tstd_Ordering) -> u8 {
let mut r_123: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_123 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_123 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_123 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_123;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_133(mut a0: Tstd_Ordering) -> u8 {
let mut r_134: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_134 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_134 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_134 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_134;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_144(mut a0: Tstd_Ordering) -> u8 {
let mut r_145: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_145 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_145 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_145 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_145;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_155(mut a0: Tstd_Ordering) -> u8 {
let mut r_156: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_156 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_156 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_156 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_156;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_84(mut cp_85: Tstrata_kernel_model_core_tenant_rule_language_Env, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, cp_85);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_92(mut cp_93: Tstrata_kernel_model_core_tenant_rule_language_Env, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, cp_93);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_8b60def1(mut a0: u32) -> u8 {
return k_std_char_is_emoji_b0a07d4f(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_99b29a62(mut a0: i64) -> Tstrata_types_Result_bbb79185 {
let mut x_0: Big = Big::default();
let mut t_1: i64 = 0i64;
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_8: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
x_0 = __nm_bofs(((a0) as i128));
t_1 = k_strata_kernel_model_core_tenant_rule_lan_a8ad84eb(0u8);
x_2 = __nm_bofs(((t_1) as i128));
t_3 = __nm_bneg(x_2.clone());
t_4 = __nm_ble(t_3, x_0.clone());
t_5 = __nm_ble(x_0, x_2);
t_6 = ((t_4) & (t_5));
if (t_6) != 0 {
r_8 = Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C0(a0)) };
} else {
t_7 = Tstrata_types_EvalError { f_0: Arc::<str>::from("integer-overflow") };
r_8 = Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C1(t_7)) };
}
return r_8;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_9b46794f(mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_bf59562b {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: u8 = 0u8;
let mut v_2: i64 = 0i64;
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut v_4: i64 = 0i64;
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_7: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_8: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut v_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_16: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_17: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_18: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = v_0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_7 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1 = __f0.clone();
r_7 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_2 = __f0.clone();
r_7 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_3 = __f0.clone();
r_7 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_3)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_4 = __f0.clone();
r_7 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_5 = __f0.clone();
r_7 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_6 = __f0.clone();
r_7 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_7;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_13 = __f0.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C4 => {
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C5 => {
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_14 = __f0.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_15 = __f0.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_16 = __f0.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_17 = __f0.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
v_20 = __f2.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_23 = __f0.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_24 = __f0.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_25 = __f0.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_30 = __f0.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_31 = __f0.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_32 = __f0.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
v_36 = __f3.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_49 = __f0.clone();
r_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("ancestor_of takes a string literal here"))) };
}
_ => {
__nm_trap();
}
}
}
return r_50;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_a8ad84eb(mut a0: u8) -> i64 {
return (9007199254740991u64 as i64);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_b643c33d(mut a0: u32) -> u8 {
return k_std_char_is_emoji_modifier_base_30ed1578(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_bb09982c(mut a0: Tstd_Option_960e8fd3) -> Tstrata_types_Result_bbb79185 {
let mut t_0: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_1: i64 = 0i64;
let mut r_2: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
t_0 = Tstrata_types_EvalError { f_0: Arc::<str>::from("integer-overflow") };
r_2 = Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C1(t_0)) };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_bbe06315(mut a0: Tstrata_types_Scope) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_0 = Arc::<str>::from("record");
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = Arc::<str>::from("old");
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = Arc::<str>::from("new");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value) -> Tstrata_types_Result_f9bc265d {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut v_7: u8 = 0u8;
let mut v_8: i64 = 0i64;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: i64 = 0i64;
let mut v_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_24: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut r_25: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut r_26: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0.clone();
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_6) != 0 {
r_26 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(0u8)) };
} else {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_7 = __f0.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_8 = __f0.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_9 = __f0.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_10 = __f0.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_11 = __f0.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_12 = __f0.clone();
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_13) != 0 {
r_25 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(0u8)) };
} else {
t_14 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a0.clone());
t_15 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a1.clone());
t_16 = __nm_seq(&*(t_14), &*(t_15));
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
t_18 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a0);
t_19 = __nm_cat(&*(Arc::<str>::from("cannot compare a ")), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" with a ")));
t_21 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a1);
t_22 = __nm_cat(&*(t_20), &*(t_21));
t_23 = Tstrata_types_EvalError { f_0: t_22 };
r_24 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_23)) };
} else {
r_24 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(1u8)) };
}
r_25 = r_24;
}
r_26 = r_25;
}
return r_26;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(mut a0: Tstrata_types_Expr) -> Arc<str> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_20: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut r_54: Arc<str> = Arc::<str>::from("");
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut v_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut v_120: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut r_138: Arc<str> = Arc::<str>::from("");
let mut v_139: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut v_146: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_147: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut r_154: Arc<str> = Arc::<str>::from("");
let mut v_155: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_156: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut v_162: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut r_165: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_165 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(v_0, Arc::<str>::from(""));
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
t_3 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315(v_1);
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(".")));
r_165 = __nm_cat(&*(t_4), &*(v_2));
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
t_8 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315(v_5);
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(".")));
t_10 = __nm_cat(&*(t_9), &*(v_6));
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(".")));
r_165 = __nm_cat(&*(t_11), &*(v_7));
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_12 = __f0.clone();
r_165 = __nm_cat(&*(Arc::<str>::from("param.")), &*(v_12));
}
__nm_Tstrata_types_Expr::C4 => {
r_165 = Arc::<str>::from("now");
}
__nm_Tstrata_types_Expr::C5 => {
r_165 = Arc::<str>::from("principal");
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_13 = __f0.clone();
t_14 = v_13.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("has_role(")), &*(t_14));
r_165 = __nm_cat(&*(t_15), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_16 = __f0.clone();
t_17 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_18 = __nm_cat(&*(Arc::<str>::from("not(")), &*(t_17));
r_165 = __nm_cat(&*(t_18), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_19 = __f0.clone();
r_165 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(v_19, Arc::<str>::from("and"), Arc::<str>::from("true"), Arc::<str>::from(""));
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_20 = __f0.clone();
r_165 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(v_20, Arc::<str>::from("or"), Arc::<str>::from("false"), Arc::<str>::from(""));
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
v_23 = __f2.clone();
{ let __nm_s = v_21;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_24 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_25 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" == ")));
t_27 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_23);
t_28 = __nm_cat(&*(t_26), &*(t_27));
r_54 = __nm_cat(&*(t_28), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_CmpOp::C1 => {
t_29 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_30 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_29));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(" != ")));
t_32 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_23);
t_33 = __nm_cat(&*(t_31), &*(t_32));
r_54 = __nm_cat(&*(t_33), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_CmpOp::C2 => {
t_34 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_35 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" < ")));
t_37 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_23);
t_38 = __nm_cat(&*(t_36), &*(t_37));
r_54 = __nm_cat(&*(t_38), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_CmpOp::C3 => {
t_39 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_40 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_39));
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(" <= ")));
t_42 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_23);
t_43 = __nm_cat(&*(t_41), &*(t_42));
r_54 = __nm_cat(&*(t_43), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_CmpOp::C4 => {
t_44 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_45 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" > ")));
t_47 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_23);
t_48 = __nm_cat(&*(t_46), &*(t_47));
r_54 = __nm_cat(&*(t_48), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_CmpOp::C5 => {
t_49 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_50 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_49));
t_51 = __nm_cat(&*(t_50), &*(Arc::<str>::from(" >= ")));
t_52 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_23);
t_53 = __nm_cat(&*(t_51), &*(t_52));
r_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
r_165 = r_54;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_57 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_55);
t_58 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_57));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(" in ")));
t_60 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_56);
t_61 = __nm_cat(&*(t_59), &*(t_60));
r_165 = __nm_cat(&*(t_61), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_62 = __f0.clone();
t_63 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_62);
t_64 = __nm_cat(&*(Arc::<str>::from("is_null(")), &*(t_63));
r_165 = __nm_cat(&*(t_64), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_65 = __f0.clone();
t_66 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_65);
t_67 = __nm_cat(&*(Arc::<str>::from("len(")), &*(t_66));
r_165 = __nm_cat(&*(t_67), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_68 = __f0.clone();
t_69 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_68);
t_70 = __nm_cat(&*(Arc::<str>::from("lower(")), &*(t_69));
r_165 = __nm_cat(&*(t_70), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
t_73 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_71);
t_74 = __nm_cat(&*(Arc::<str>::from("contains(")), &*(t_73));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from(", ")));
t_76 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_72);
t_77 = __nm_cat(&*(t_75), &*(t_76));
r_165 = __nm_cat(&*(t_77), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
t_80 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_78);
t_81 = __nm_cat(&*(Arc::<str>::from("starts_with(")), &*(t_80));
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(", ")));
t_83 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_79);
t_84 = __nm_cat(&*(t_82), &*(t_83));
r_165 = __nm_cat(&*(t_84), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_85 = __f0.clone();
t_86 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_85);
t_87 = __nm_cat(&*(Arc::<str>::from("is_slug(")), &*(t_86));
r_165 = __nm_cat(&*(t_87), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_88 = __f0.clone();
t_89 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_88);
t_90 = __nm_cat(&*(Arc::<str>::from("graphemes(")), &*(t_89));
r_165 = __nm_cat(&*(t_90), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_91 = __f0.clone();
t_92 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_91);
t_93 = __nm_cat(&*(Arc::<str>::from("is_emoji(")), &*(t_92));
r_165 = __nm_cat(&*(t_93), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
v_96 = __f2.clone();
v_97 = __f3.clone();
t_98 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_94);
t_99 = __nm_cat(&*(Arc::<str>::from("ancestor_of(")), &*(t_98));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(", ")));
t_101 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_95);
t_102 = __nm_cat(&*(t_100), &*(t_101));
t_103 = __nm_cat(&*(t_102), &*(Arc::<str>::from(", ")));
t_104 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_96);
t_105 = __nm_cat(&*(t_103), &*(t_104));
t_106 = __nm_cat(&*(t_105), &*(Arc::<str>::from(", ")));
t_107 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_97);
t_108 = __nm_cat(&*(t_106), &*(t_107));
r_165 = __nm_cat(&*(t_108), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
v_111 = __f2.clone();
t_112 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_109);
t_113 = __nm_cat(&*(Arc::<str>::from("if(")), &*(t_112));
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(", ")));
t_115 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_110);
t_116 = __nm_cat(&*(t_114), &*(t_115));
t_117 = __nm_cat(&*(t_116), &*(Arc::<str>::from(", ")));
t_118 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_111);
t_119 = __nm_cat(&*(t_117), &*(t_118));
r_165 = __nm_cat(&*(t_119), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_120 = __f0.clone();
v_121 = __f1.clone();
v_122 = __f2.clone();
{ let __nm_s = v_120;
match &*__nm_s.v {
__nm_Tstrata_types_ArithOp::C0 => {
t_123 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_121);
t_124 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_123));
t_125 = __nm_cat(&*(t_124), &*(Arc::<str>::from(" + ")));
t_126 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_122);
t_127 = __nm_cat(&*(t_125), &*(t_126));
r_138 = __nm_cat(&*(t_127), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_ArithOp::C1 => {
t_128 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_121);
t_129 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_128));
t_130 = __nm_cat(&*(t_129), &*(Arc::<str>::from(" - ")));
t_131 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_122);
t_132 = __nm_cat(&*(t_130), &*(t_131));
r_138 = __nm_cat(&*(t_132), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_ArithOp::C2 => {
t_133 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_121);
t_134 = __nm_cat(&*(Arc::<str>::from("(")), &*(t_133));
t_135 = __nm_cat(&*(t_134), &*(Arc::<str>::from(" * ")));
t_136 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_122);
t_137 = __nm_cat(&*(t_135), &*(t_136));
r_138 = __nm_cat(&*(t_137), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
r_165 = r_138;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_139 = __f0.clone();
v_140 = __f1.clone();
t_141 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_139);
t_142 = __nm_cat(&*(Arc::<str>::from("ms_between(")), &*(t_141));
t_143 = __nm_cat(&*(t_142), &*(Arc::<str>::from(", ")));
t_144 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_140);
t_145 = __nm_cat(&*(t_143), &*(t_144));
r_165 = __nm_cat(&*(t_145), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_146 = __f0.clone();
v_147 = __f1.clone();
{ let __nm_s = v_146;
match &*__nm_s.v {
__nm_Tstrata_types_DurationUnit::C0 => {
t_148 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_147);
t_149 = __nm_cat(&*(Arc::<str>::from("days(")), &*(t_148));
r_154 = __nm_cat(&*(t_149), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_DurationUnit::C1 => {
t_150 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_147);
t_151 = __nm_cat(&*(Arc::<str>::from("hours(")), &*(t_150));
r_154 = __nm_cat(&*(t_151), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_DurationUnit::C2 => {
t_152 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_147);
t_153 = __nm_cat(&*(Arc::<str>::from("minutes(")), &*(t_152));
r_154 = __nm_cat(&*(t_153), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
r_165 = r_154;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_155 = __f0.clone();
v_156 = __f1.clone();
t_157 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_155);
t_158 = __nm_cat(&*(Arc::<str>::from("concat(")), &*(t_157));
t_159 = __nm_cat(&*(t_158), &*(Arc::<str>::from(", ")));
t_160 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_156);
t_161 = __nm_cat(&*(t_159), &*(t_160));
r_165 = __nm_cat(&*(t_161), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_162 = __f0.clone();
t_163 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_162);
t_164 = __nm_cat(&*(Arc::<str>::from("text(")), &*(t_163));
r_165 = __nm_cat(&*(t_164), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_165;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(mut a0: Tstrata_types_Scope, mut a1: Arc<str>) -> Tstd_Option_4876a7a4 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_10: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_11: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_12: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_13: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_14: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_25: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_26: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_27: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_28: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_29: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut t_30: u8 = 0u8;
let mut t_31: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_34: u8 = 0u8;
let mut t_35: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_40: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_41: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_42: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_43: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_44: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_45: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
t_0 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$id")));
if (t_0) != 0 {
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
r_14 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_1)) };
} else {
t_2 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$version")));
if (t_2) != 0 {
t_3 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
r_13 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_3)) };
} else {
t_4 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$created_by")));
if (t_4) != 0 {
t_5 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
r_12 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_5)) };
} else {
t_6 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$created_at")));
if (t_6) != 0 {
t_7 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
r_11 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_7)) };
} else {
t_8 = __nm_seq(&*(a1), &*(Arc::<str>::from("$updated_at")));
if (t_8) != 0 {
t_9 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
r_10 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_9)) };
} else {
r_10 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C0) };
}
r_11 = r_10;
}
r_12 = r_11;
}
r_13 = r_12;
}
r_14 = r_13;
}
r_45 = r_14;
}
__nm_Tstrata_types_Scope::C1 => {
t_15 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$id")));
if (t_15) != 0 {
t_16 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
r_29 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_16)) };
} else {
t_17 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$version")));
if (t_17) != 0 {
t_18 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
r_28 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_18)) };
} else {
t_19 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$created_by")));
if (t_19) != 0 {
t_20 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
r_27 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_20)) };
} else {
t_21 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$created_at")));
if (t_21) != 0 {
t_22 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
r_26 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_22)) };
} else {
t_23 = __nm_seq(&*(a1), &*(Arc::<str>::from("$updated_at")));
if (t_23) != 0 {
t_24 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
r_25 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_24)) };
} else {
r_25 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C0) };
}
r_26 = r_25;
}
r_27 = r_26;
}
r_28 = r_27;
}
r_29 = r_28;
}
r_45 = r_29;
}
__nm_Tstrata_types_Scope::C2 => {
t_30 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$id")));
if (t_30) != 0 {
t_31 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
r_44 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_31)) };
} else {
t_32 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$version")));
if (t_32) != 0 {
t_33 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
r_43 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_33)) };
} else {
t_34 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$created_by")));
if (t_34) != 0 {
t_35 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
r_42 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_35)) };
} else {
t_36 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$created_at")));
if (t_36) != 0 {
t_37 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
r_41 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_37)) };
} else {
t_38 = __nm_seq(&*(a1), &*(Arc::<str>::from("$updated_at")));
if (t_38) != 0 {
t_39 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
r_40 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_39)) };
} else {
r_40 = Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C0) };
}
r_41 = r_40;
}
r_42 = r_41;
}
r_43 = r_42;
}
r_44 = r_43;
}
r_45 = r_44;
}
_ => {
__nm_trap();
}
}
}
return r_45;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(mut a0: Tstrata_types_Value) -> Arc<str> {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = Arc::<str>::from("null");
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_6 = Arc::<str>::from("bool");
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_6 = Arc::<str>::from("int");
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_6 = Arc::<str>::from("string");
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_6 = Arc::<str>::from("timestamp");
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
r_6 = Arc::<str>::from("reference");
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0.clone();
r_6 = Arc::<str>::from("list");
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value, mut a2: Arc<dyn Fn(Tstd_Ordering) -> u8>) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_1: u8 = 0u8;
let mut t_2: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_3: u8 = 0u8;
let mut t_4: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_5: i64 = 0i64;
let mut t_6: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_7: u8 = 0u8;
let mut t_8: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_9: i64 = 0i64;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut r_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_18: i64 = 0i64;
let mut t_19: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_21: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_22: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_24: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_27: u8 = 0u8;
let mut t_28: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_29: i64 = 0i64;
let mut t_30: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut r_34: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_35: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_38: i64 = 0i64;
let mut t_39: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_40: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_41: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_43: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_44: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_45: i64 = 0i64;
let mut t_46: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_47: u8 = 0u8;
let mut t_48: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_49: i64 = 0i64;
let mut t_50: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_53: i64 = 0i64;
let mut t_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut r_56: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_57: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_58: u8 = 0u8;
let mut t_59: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_60: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_61: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_62: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_63: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_64: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_65: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_66: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_67: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_68: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_69: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_70: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_71: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_72: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_73: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_1 = __f0.clone();
if (v_1) != 0 {
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_2 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_69 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_2)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_69 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_4)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_5 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_6 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_6)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_8)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_9 = __f0.clone();
t_10 = (((v_5) < (v_9)) as u8);
if (t_10) != 0 {
r_13 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_11 = (((v_5) == (v_9)) as u8);
if (t_11) != 0 {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
} else {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
r_13 = r_12;
}
t_14 = (&*(a2))(r_13);
t_15 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_14)) };
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_15)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_16 = __f0.clone();
t_17 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_17)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_18 = __f0.clone();
t_19 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_19)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_21)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_22 = __f0.clone();
t_23 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_23)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_24;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_25 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_26 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_26)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_27 = __f0.clone();
t_28 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_28)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_29 = __f0.clone();
t_30 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_30)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_31 = __f0.clone();
t_32 = __nm_slt(&*(v_25.clone()), &*(v_31.clone()));
if (t_32) != 0 {
r_35 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_33 = __nm_seq(&*(v_25), &*(v_31));
if (t_33) != 0 {
r_34 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
} else {
r_34 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
r_35 = r_34;
}
t_36 = (&*(a2))(r_35);
t_37 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_36)) };
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_37)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_38 = __f0.clone();
t_39 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_39)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_40 = __f0.clone();
t_41 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_41)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_42 = __f0.clone();
t_43 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_44;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_45 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_46 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_64 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_46)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_47 = __f0.clone();
t_48 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_64 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_48)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_49 = __f0.clone();
t_50 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_64 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_50)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_64 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_52)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_53 = __f0.clone();
t_54 = (((v_45) < (v_53)) as u8);
if (t_54) != 0 {
r_57 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_55 = (((v_45) == (v_53)) as u8);
if (t_55) != 0 {
r_56 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
} else {
r_56 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
r_57 = r_56;
}
t_58 = (&*(a2))(r_57);
t_59 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_58)) };
r_64 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_59)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_60 = __f0.clone();
t_61 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_64 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_61)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_62 = __f0.clone();
t_63 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_64 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_63)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_64;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_65 = __f0.clone();
t_66 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_69 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_66)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_67 = __f0.clone();
t_68 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(Arc::<str>::from("ordering"), a0);
r_69 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_68)) };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_69;
} else {
t_70 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_71 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_70)) };
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_72 = __f0.clone();
r_73 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_72)) };
}
_ => {
__nm_trap();
}
}
}
return r_73;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc8bafc(mut a0: u8) -> Big {
return Big::S(4096i64);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f44d439f(mut a0: u32) -> u8 {
return k_std_char_is_emoji_modifier_680df2aa(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(mut a0: Tstrata_types_Value, mut a1: Arc<str>) -> Arc<str> {
let mut v_0: u8 = 0u8;
let mut r_1: Arc<str> = Arc::<str>::from("");
let mut v_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u32 = 0u32;
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut x_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut r_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut v_27: i64 = 0i64;
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Big = Big::default();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: u64 = 0u64;
let mut t_35: Big = Big::default();
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Big = Big::default();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut t_48: Big = Big::default();
let mut t_49: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_50: Big = Big::default();
let mut t_51: u8 = 0u8;
let mut r_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut r_54: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_54 = __nm_cat(&*(a1), &*(Arc::<str>::from("null")));
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
if (v_0) != 0 {
r_1 = Arc::<str>::from("true");
} else {
r_1 = Arc::<str>::from("false");
}
r_54 = __nm_cat(&*(a1), &*(r_1));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_2 = __f0.clone();
t_3 = __nm_bofs(((v_2) as i128));
t_4 = __nm_bdec(t_3);
r_54 = __nm_cat(&*(a1), &*(t_4));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_5 = __f0.clone();
t_6 = __nm_cat(&*(a1), &*(Arc::<str>::from("'")));
t_7 = k_std_str_chars_34ebed42(v_5);
t_8 = Arc::<str>::from("");
t_10 = 0u64;
t_11 = (t_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.write_value");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_7[__nm_ix(t_10)].clone();
x_13 = k_std_char_code_b1b749bb(t_9);
t_14 = Big::S(39i64);
t_15 = __nm_beq(x_13.clone(), t_14);
if (t_15) != 0 {
r_25 = Arc::<str>::from("\\'");
} else {
t_16 = Big::S(92i64);
t_17 = __nm_beq(x_13.clone(), t_16);
if (t_17) != 0 {
r_24 = Arc::<str>::from("\\\\");
} else {
t_18 = Big::S(10i64);
t_19 = __nm_beq(x_13, t_18);
if (t_19) != 0 {
r_23 = Arc::<str>::from("\\n");
} else {
t_20 = Arc::new(Vec::<Big>::new());
t_21 = k_std_char_code_b1b749bb(t_9);
t_22 = { let mut __t = t_20; let __v = t_21; __nm_push("strata.kernel.model_core.tenant_rule_language.write_value", &mut __t, __v); __t };
r_23 = k_std_unicode_encode_7dd1ca56(t_22);
}
r_24 = r_23;
}
r_25 = r_24;
}
t_8 = __nm_cat(&*(t_8), &*(r_25));
t_10 = (t_10).wrapping_add(1u64);
}
t_26 = __nm_cat(&*(t_6), &*(t_8));
r_54 = __nm_cat(&*(t_26), &*(Arc::<str>::from("'")));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_27 = __f0.clone();
t_28 = __nm_cat(&*(a1), &*(Arc::<str>::from("time(")));
t_29 = __nm_bofs(((v_27) as i128));
t_30 = __nm_bdec(t_29);
t_31 = __nm_cat(&*(t_28), &*(t_30));
r_54 = __nm_cat(&*(t_31), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_32 = __f0.clone();
t_33 = __nm_cat(&*(a1), &*(Arc::<str>::from("ref(")));
t_34 = v_32.f_0.clone();
t_35 = __nm_bofu(((t_34) as u128));
t_36 = __nm_bdec(t_35);
t_37 = __nm_cat(&*(t_33), &*(t_36));
r_54 = __nm_cat(&*(t_37), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_38 = __f0.clone();
t_39 = Big::S(0i64);
t_40 = __nm_bofu((((v_38.len() as u64)) as u128));
t_41 = k_std_array_range_b5e8a0dd_u(t_39, t_40);
t_42 = __nm_cat(&*(a1), &*(Arc::<str>::from("[")));
t_43 = t_42;
t_45 = 0u64;
t_46 = (t_41.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.write_value");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = t_41[__nm_ix(t_45)].clone();
t_48 = __nm_bofu((((v_38.len() as u64)) as u128));
if (((__nm_blt(t_44.clone(), Big::S(0i64))) | (__nm_ble(t_48, t_44.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.write_value", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_49 = v_38[__nm_ix(((__nm_btos(t_44.clone())) as u64))].clone();
t_50 = Big::S(0i64);
t_51 = __nm_beq(t_44, t_50);
if (t_51) != 0 {
r_52 = Arc::<str>::from("");
} else {
r_52 = Arc::<str>::from(", ");
}
t_53 = __nm_cat(&*(t_43), &*(r_52));
t_43 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(t_49, t_53);
t_45 = (t_45).wrapping_add(1u64);
}
r_54 = __nm_cat(&*(t_43), &*(Arc::<str>::from("]")));
}
_ => {
__nm_trap();
}
}
}
return r_54;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f87ea597(mut a0: Arc<str>) -> i64 {
let mut t_0: Big = Big::default();
t_0 = k_std_str_grapheme_count_2b5b6d92(a0);
if (((__nm_blt(t_0.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.graphemes", &*(Arc::<str>::from("i64 out of range")));
} else {
}
return ((__nm_btos(t_0)) as i64);
}

