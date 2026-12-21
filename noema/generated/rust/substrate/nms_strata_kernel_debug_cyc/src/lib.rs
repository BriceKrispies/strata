#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_model::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_2ae9e396 {
C0,
C1(Tstrata_kernel_model_core_tenant_rule_language_Token),
}
#[derive(Clone)]
pub struct Tstd_Option_2ae9e396 { pub v: Arc<__nm_Tstd_Option_2ae9e396> }

impl Tstd_Option_2ae9e396 {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_cb0f03186d8901f17() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_59b01493 {
C0,
C1(Tstrata_kernel_model_core_tenant_rule_language_Record),
}
#[derive(Clone)]
pub struct Tstd_Option_59b01493 { pub v: Arc<__nm_Tstd_Option_59b01493> }

impl Tstd_Option_59b01493 {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_cbb0a8aa7379e001d() }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_39acfd07 {
pub f_0: Tstrata_types_Result_6525f067,
pub f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser,
}

impl Tstd_Tuple2_39acfd07 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_39acfd07 { f_0: Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) }, f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: Arc::new(Vec::new()), f_1: Big::default() } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_47d36745 {
pub f_0: Tstrata_types_Result_51e0da99,
pub f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser,
}

impl Tstd_Tuple2_47d36745 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_47d36745 { f_0: Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) }, f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: Arc::new(Vec::new()), f_1: Big::default() } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9214bf06 {
pub f_0: Tstrata_types_Result_bf59562b,
pub f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser,
}

impl Tstd_Tuple2_9214bf06 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9214bf06 { f_0: Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(Arc::new(String::new()))) }, f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: Arc::new(Vec::new()), f_1: Big::default() } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_97668a25 {
pub f_0: Tstd_Option_2ae9e396,
pub f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser,
}

impl Tstd_Tuple2_97668a25 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_97668a25 { f_0: Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C0) }, f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: Arc::new(Vec::new()), f_1: Big::default() } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9bdd9158 {
pub f_0: Tstrata_types_Result_4dad7280,
pub f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser,
}

impl Tstd_Tuple2_9bdd9158 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9bdd9158 { f_0: Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C0(0i64)) }, f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: Arc::new(Vec::new()), f_1: Big::default() } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_ba8de39a {
pub f_0: u8,
pub f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser,
}

impl Tstd_Tuple2_ba8de39a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: Arc::new(Vec::new()), f_1: Big::default() } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_model_core_tenant_rule_language_Env {
pub f_0: Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>,
pub f_1: Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>,
pub f_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>,
pub f_3: Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5>,
pub f_4: Arc<dyn Fn(u8) -> i64>,
pub f_5: Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>,
pub f_6: Arc<dyn Fn(Arc<String>) -> u8>,
}

impl Tstrata_kernel_model_core_tenant_rule_language_Env {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_Env { f_0: (Arc::new(|_p0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>), f_1: (Arc::new(|_p0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>), f_2: (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>), f_3: (Arc::new(|_p0: Arc<String>| -> Tstd_Option_c822ccc5 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5>), f_4: (Arc::new(|_p0: u8| -> i64 { __nm_trap() }) as Arc<dyn Fn(u8) -> i64>), f_5: (Arc::new(|_p0: u8| -> Tstd_Option_ac72a09a { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>), f_6: (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_model_core_tenant_rule_language_Parser {
pub f_0: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
pub f_1: Big,
}

impl Tstrata_kernel_model_core_tenant_rule_language_Parser {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: Arc::new(Vec::new()), f_1: Big::default() } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_model_core_tenant_rule_language_Record {
pub f_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>,
pub f_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f>,
}

impl Tstrata_kernel_model_core_tenant_rule_language_Record {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_Record { f_0: (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>), f_1: (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Result_fb6d630f { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f>) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_model_core_tenant_rule_language_Token {
C0(Arc<String>),
C1(i64),
C2(Arc<String>),
C3(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_model_core_tenant_rule_language_Token { pub v: Arc<__nm_Tstrata_kernel_model_core_tenant_rule_language_Token> }

impl Tstrata_kernel_model_core_tenant_rule_language_Token {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(Arc::new(String::new()))) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_model_core_tenant_rule_language_TypeEnv {
pub f_0: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>>,
pub f_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>,
pub f_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>>,
pub f_3: Arc<dyn Fn(Arc<String>) -> u8>,
pub f_4: Arc<dyn Fn(Arc<String>) -> u8>,
}

impl Tstrata_kernel_model_core_tenant_rule_language_TypeEnv {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_TypeEnv { f_0: (Arc::new(|_p0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e> { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>>), f_1: (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Result_6525f067 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>), f_2: (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>>), f_3: (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>), f_4: (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>) } }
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

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_fe8fc072 {
C0(Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_fe8fc072 { pub v: Arc<__nm_Tstrata_types_Result_fe8fc072> }

impl Tstrata_types_Result_fe8fc072 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C0(Arc::new(Vec::new()))) } }
}

pub fn k_strata_kernel_debug_bool_a84b00b3(mut a0: u8) -> Arc<String> {
let mut r_0: Arc<String>;
if (a0) != 0 {
r_0 = __nm_t604a7d77e9238547();
} else {
r_0 = __nm_tb4fa2cc3b3605c12();
}
return r_0;
}

pub fn k_strata_kernel_debug_char_094ea685(mut a0: u32) -> Arc<String> {
let mut t_50: Arc<dyn Fn(Big) -> Arc<String>>;
let mut t_51: Big;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
t_50 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_char_094ea685_l_0(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_51 = k_std_char_code_b1b749bb(a0);
t_52 = (&*(t_50))(t_51);
t_53 = __nm_cat(__nm_t130e7d4eb3e32b63(), &*{t_52});
return __nm_cat(t_53, &*{"'"});
}

fn k_strata_kernel_debug_char_094ea685_k2e9a0998__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_debug_char_094ea685_k2e9a0998() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_char_094ea685_k2e9a0998, k_strata_kernel_debug_char_094ea685_k2e9a0998__nm_init)) }

pub fn k_strata_kernel_debug_char_094ea685_l_0(mut a0: Big) -> Arc<String> {
let mut t_1: Big;
let mut t_2: u8;
let mut r_49: Arc<String>;
t_1 = Big::S(0i64);
t_2 = __nm_beq(a0.clone(), t_1);
if (t_2) != 0 {
r_49 = __nm_t4cfe04af4dda8281();
} else {
let mut t_3: Big;
let mut t_4: u8;
let mut r_48: Arc<String>;
t_3 = Big::S(9i64);
t_4 = __nm_beq(a0.clone(), t_3);
if (t_4) != 0 {
r_48 = __nm_tcd1baad4935da9c5();
} else {
let mut t_5: Big;
let mut t_6: u8;
let mut r_47: Arc<String>;
t_5 = Big::S(10i64);
t_6 = __nm_beq(a0.clone(), t_5);
if (t_6) != 0 {
r_47 = __nm_tf7b28048d9c03414();
} else {
let mut t_7: Big;
let mut t_8: u8;
let mut r_46: Arc<String>;
t_7 = Big::S(13i64);
t_8 = __nm_beq(a0.clone(), t_7);
if (t_8) != 0 {
r_46 = __nm_t16e5e07391663283();
} else {
let mut t_9: Big;
let mut t_10: u8;
let mut r_45: Arc<String>;
t_9 = Big::S(92i64);
t_10 = __nm_beq(a0.clone(), t_9);
if (t_10) != 0 {
r_45 = __nm_t15cf6f3eb0b2d6d0();
} else {
let mut t_11: Big;
let mut t_12: u8;
let mut r_44: Arc<String>;
t_11 = Big::S(39i64);
t_12 = __nm_beq(a0.clone(), t_11);
if (t_12) != 0 {
let mut t_13: Arc<Vec<Big>>;
let mut t_14: Arc<Vec<Big>>;
let mut t_15: Arc<String>;
t_13 = k_strata_kernel_debug_char_094ea685_k2e9a0998();
t_14 = { let mut __t = t_13; let __v = a0; __nm_push("strata.kernel.debug.char", &mut __t, __v); __t };
t_15 = k_std_unicode_encode_7dd1ca56(t_14);
r_44 = __nm_cat(__nm_tdbd301b66a566134(), &*{t_15});
} else {
let mut t_16: Big;
let mut t_17: u8;
let mut t_18: Big;
let mut t_19: u8;
let mut t_20: u8;
let mut r_43: Arc<String>;
t_16 = Big::S(32i64);
t_17 = __nm_blt(a0.clone(), t_16);
t_18 = Big::S(127i64);
t_19 = __nm_beq(a0.clone(), t_18);
t_20 = ((t_17) | (t_19));
if (t_20) != 0 {
let mut t_38: Arc<dyn Fn(Big) -> Arc<String>>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
t_38 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_char_094ea685_l_21(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_39 = (&*(t_38))(a0);
t_40 = __nm_cat(__nm_t8a53c05961107e0d(), &*{t_39});
r_43 = __nm_cat(t_40, &*{"}"});
} else {
let mut t_41: Arc<Vec<Big>>;
let mut t_42: Arc<Vec<Big>>;
t_41 = k_strata_kernel_debug_char_094ea685_k2e9a0998();
t_42 = { let mut __t = t_41; let __v = a0; __nm_push("strata.kernel.debug.char", &mut __t, __v); __t };
r_43 = k_std_unicode_encode_7dd1ca56(t_42);
}
r_44 = r_43;
}
r_45 = r_44;
}
r_46 = r_45;
}
r_47 = r_46;
}
r_48 = r_47;
}
r_49 = r_48;
}
return r_49;
}

pub fn k_strata_kernel_debug_char_094ea685_l_21(mut a0: Big) -> Arc<String> {
let mut t_22: Big;
let mut t_23: u8;
let mut r_37: Arc<String>;
let mut slf: Arc<dyn Fn(Big) -> Arc<String>>;
slf = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_char_094ea685_l_21(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_22 = Big::S(16i64);
t_23 = __nm_blt(a0.clone(), t_22);
if (t_23) != 0 {
let mut t_24: Arc<Vec<Big>>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_29: Big;
let mut t_30: Arc<Vec<Big>>;
t_24 = k_strata_kernel_debug_char_094ea685_k2e9a0998();
t_25 = Big::S(10i64);
t_26 = __nm_blt(a0.clone(), t_25);
if (t_26) != 0 {
let mut t_27: Big;
t_27 = Big::S(48i64);
r_29 = __nm_badd(a0, t_27);
} else {
let mut t_28: Big;
t_28 = Big::S(87i64);
r_29 = __nm_badd(a0, t_28);
}
t_30 = { let mut __t = t_24; let __v = r_29; __nm_push("strata.kernel.debug.char", &mut __t, __v); __t };
r_37 = k_std_unicode_encode_7dd1ca56(t_30);
} else {
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Arc<String>;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Arc<String>;
t_31 = Big::S(16i64);
if (__nm_beq(t_31.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.char", &*{"division by zero"});
} else {
}
t_32 = __nm_bediv(a0.clone(), t_31);
t_33 = (&*(slf.clone()))(t_32);
t_34 = Big::S(16i64);
if (__nm_beq(t_34.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.char", &*{"division by zero"});
} else {
}
t_35 = __nm_bemod(a0, t_34);
t_36 = (&*(slf))(t_35);
r_37 = __nm_cat(t_33, &*{t_36});
}
return r_37;
}

pub fn k_strata_kernel_debug_i64_83d260ae(mut a0: i64) -> Arc<String> {
let mut t_0: Big;
t_0 = __nm_bofs(((a0) as i128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_model_core_tenant_ru_eb124835(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String> {
let mut r_12: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
let mut v_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_str_366768f8(v_0);
t_2 = __nm_cat(__nm_t4eb0277629bec949(), &*{t_1});
r_12 = __nm_cat(t_2, &*{")"});
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
let mut v_3: i64;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
v_3 = __f0;
t_4 = k_strata_kernel_debug_i64_83d260ae(v_3);
t_5 = __nm_cat(__nm_t3b140fd6ebd8fd73(), &*{t_4});
r_12 = __nm_cat(t_5, &*{")"});
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
let mut v_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
v_6 = __f0;
t_7 = k_strata_kernel_debug_str_366768f8(v_6);
t_8 = __nm_cat(__nm_t0e826d759e6f6fb5(), &*{t_7});
r_12 = __nm_cat(t_8, &*{")"});
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_9 = __f0;
t_10 = k_strata_kernel_debug_str_366768f8(v_9);
t_11 = __nm_cat(__nm_t66c7111d2390bf01(), &*{t_10});
r_12 = __nm_cat(t_11, &*{")"});
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_debug_option_ebf99868_u(mut a0: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>, mut a1: Tstd_Option_2ae9e396) -> Arc<String> {
let mut r_3: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_3 = __nm_t1abab328af9ee2af();
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_0: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
v_0 = __f0;
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(__nm_t850a0a475d52a7e7(), &*{t_1});
r_3 = __nm_cat(t_2, &*{")"});
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_str_366768f8(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<Vec<u32>>;
let mut t_1: Arc<String>;
let mut t_3: u64;
let mut t_4: u64;
let mut t_59: Arc<String>;
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = __nm_t3776096e9733584b();
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.str");
let mut t_2: u32;
let mut t_56: Arc<dyn Fn(Big) -> Arc<String>>;
let mut t_57: Big;
let mut t_58: Arc<String>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_56 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_6(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_57 = k_std_char_code_b1b749bb(t_2);
t_58 = (&*(t_56))(t_57);
t_1 = __nm_cat(t_1, &*{t_58});
t_3 = (t_3).wrapping_add(1u64);
}
t_59 = __nm_cat(__nm_t342967f5872e9640(), &*{t_1});
return __nm_cat(t_59, &*{"\""});
}

fn k_strata_kernel_debug_str_366768f8_k27edc633__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_debug_str_366768f8_k27edc633() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_str_366768f8_k27edc633, k_strata_kernel_debug_str_366768f8_k27edc633__nm_init)) }

pub fn k_strata_kernel_debug_str_366768f8_l_27(mut a0: Big) -> Arc<String> {
let mut t_28: Big;
let mut t_29: u8;
let mut r_43: Arc<String>;
let mut slf: Arc<dyn Fn(Big) -> Arc<String>>;
slf = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_27(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_28 = Big::S(16i64);
t_29 = __nm_blt(a0.clone(), t_28);
if (t_29) != 0 {
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Big;
let mut t_32: u8;
let mut r_35: Big;
let mut t_36: Arc<Vec<Big>>;
t_30 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_31 = Big::S(10i64);
t_32 = __nm_blt(a0.clone(), t_31);
if (t_32) != 0 {
let mut t_33: Big;
t_33 = Big::S(48i64);
r_35 = __nm_badd(a0, t_33);
} else {
let mut t_34: Big;
t_34 = Big::S(87i64);
r_35 = __nm_badd(a0, t_34);
}
t_36 = { let mut __t = t_30; let __v = r_35; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
r_43 = k_std_unicode_encode_7dd1ca56(t_36);
} else {
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Arc<String>;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Arc<String>;
t_37 = Big::S(16i64);
if (__nm_beq(t_37.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.str", &*{"division by zero"});
} else {
}
t_38 = __nm_bediv(a0.clone(), t_37);
t_39 = (&*(slf.clone()))(t_38);
t_40 = Big::S(16i64);
if (__nm_beq(t_40.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.str", &*{"division by zero"});
} else {
}
t_41 = __nm_bemod(a0, t_40);
t_42 = (&*(slf))(t_41);
r_43 = __nm_cat(t_39, &*{t_42});
}
return r_43;
}

pub fn k_strata_kernel_debug_str_366768f8_l_6(mut a0: Big) -> Arc<String> {
let mut t_7: Big;
let mut t_8: u8;
let mut r_55: Arc<String>;
t_7 = Big::S(0i64);
t_8 = __nm_beq(a0.clone(), t_7);
if (t_8) != 0 {
r_55 = __nm_t4cfe04af4dda8281();
} else {
let mut t_9: Big;
let mut t_10: u8;
let mut r_54: Arc<String>;
t_9 = Big::S(9i64);
t_10 = __nm_beq(a0.clone(), t_9);
if (t_10) != 0 {
r_54 = __nm_tcd1baad4935da9c5();
} else {
let mut t_11: Big;
let mut t_12: u8;
let mut r_53: Arc<String>;
t_11 = Big::S(10i64);
t_12 = __nm_beq(a0.clone(), t_11);
if (t_12) != 0 {
r_53 = __nm_tf7b28048d9c03414();
} else {
let mut t_13: Big;
let mut t_14: u8;
let mut r_52: Arc<String>;
t_13 = Big::S(13i64);
t_14 = __nm_beq(a0.clone(), t_13);
if (t_14) != 0 {
r_52 = __nm_t16e5e07391663283();
} else {
let mut t_15: Big;
let mut t_16: u8;
let mut r_51: Arc<String>;
t_15 = Big::S(92i64);
t_16 = __nm_beq(a0.clone(), t_15);
if (t_16) != 0 {
r_51 = __nm_t15cf6f3eb0b2d6d0();
} else {
let mut t_17: Big;
let mut t_18: u8;
let mut r_50: Arc<String>;
t_17 = Big::S(34i64);
t_18 = __nm_beq(a0.clone(), t_17);
if (t_18) != 0 {
let mut t_19: Arc<Vec<Big>>;
let mut t_20: Arc<Vec<Big>>;
let mut t_21: Arc<String>;
t_19 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_20 = { let mut __t = t_19; let __v = a0; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
t_21 = k_std_unicode_encode_7dd1ca56(t_20);
r_50 = __nm_cat(__nm_tdbd301b66a566134(), &*{t_21});
} else {
let mut t_22: Big;
let mut t_23: u8;
let mut t_24: Big;
let mut t_25: u8;
let mut t_26: u8;
let mut r_49: Arc<String>;
t_22 = Big::S(32i64);
t_23 = __nm_blt(a0.clone(), t_22);
t_24 = Big::S(127i64);
t_25 = __nm_beq(a0.clone(), t_24);
t_26 = ((t_23) | (t_25));
if (t_26) != 0 {
let mut t_44: Arc<dyn Fn(Big) -> Arc<String>>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
t_44 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_27(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_45 = (&*(t_44))(a0);
t_46 = __nm_cat(__nm_t8a53c05961107e0d(), &*{t_45});
r_49 = __nm_cat(t_46, &*{"}"});
} else {
let mut t_47: Arc<Vec<Big>>;
let mut t_48: Arc<Vec<Big>>;
t_47 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_48 = { let mut __t = t_47; let __v = a0; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
r_49 = k_std_unicode_encode_7dd1ca56(t_48);
}
r_50 = r_49;
}
r_51 = r_50;
}
r_52 = r_51;
}
r_53 = r_52;
}
r_54 = r_53;
}
r_55 = r_54;
}
return r_55;
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d(mut a0: Tstrata_types_Action) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Action::C0 => {
r_0 = __nm_t6ddef9ab3676c4a7();
}
__nm_Tstrata_types_Action::C1 => {
r_0 = __nm_t330d018e85c070ac();
}
__nm_Tstrata_types_Action::C2 => {
r_0 = __nm_t4456975ac489300d();
}
__nm_Tstrata_types_Action::C3 => {
r_0 = __nm_t4321983836e4199f();
}
__nm_Tstrata_types_Action::C4 => {
r_0 = __nm_t6b3a51fd8ac7a6d4();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_FieldId_bc8f5ef1(mut a0: Tstrata_types_FieldId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_1 = __nm_cat(__nm_t3c5aeb5c0a86ceb8(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95(mut a0: Tstrata_types_IndexBound) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a();
t_1 = k_strata_kernel_debug_types_Value_e585e563(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = __nm_cat(t_2, &*{", inclusive: "});
t_4 = k_strata_kernel_debug_bool_a84b00b3(a0.f_1);
t_5 = __nm_cat(t_3, &*{t_4});
return __nm_cat(t_5, &*{" }"});
}

fn k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a__nm_init() -> Arc<String> {
return __nm_cat(__nm_t1e4c5332e54ceae0(), &*{"value: "});
}

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a, k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a__nm_init)) }

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c(mut a0: Tstrata_types_IndexPosition) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d();
t_1 = k_strata_kernel_debug_types_Value_e585e563(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = __nm_cat(t_2, &*{", id: "});
t_4 = k_strata_kernel_debug_types_RecordId_9f6053d9(a0.f_1);
t_5 = __nm_cat(t_3, &*{t_4});
return __nm_cat(t_5, &*{" }"});
}

fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d__nm_init() -> Arc<String> {
return __nm_cat(__nm_tc3dd9d8ca95ff476(), &*{"value: "});
}

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d, k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d__nm_init)) }

pub fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(mut a0: Tstrata_types_LedgerAccountId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_types_Uuid_92683a93(a0.f_0);
t_1 = __nm_cat(__nm_t1a2bf721f2bbc389(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449(mut a0: Tstrata_types_LedgerNeed) -> Arc<String> {
let mut r_77: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
let mut v_0: Tstrata_types_LedgerAccountId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e();
t_2 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
r_77 = __nm_cat(t_3, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
let mut v_4: Tstrata_types_LedgerAccountId;
let mut v_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
v_5 = __f1;
t_6 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef();
t_7 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_4);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{", key: "});
t_10 = k_strata_kernel_debug_str_366768f8(v_5);
t_11 = __nm_cat(t_9, &*{t_10});
r_77 = __nm_cat(t_11, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
let mut v_12: Tstrata_types_LedgerAccountId;
let mut v_13: Tstd_Option_dc91a3d8;
let mut v_14: u32;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<dyn Fn(u64) -> Arc<String>>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
t_15 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a();
t_16 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_12);
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_17, &*{", after: "});
t_19 = { (Arc::new(move |_a0: u64| -> Arc<String> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<String>>) };
t_20 = k_strata_kernel_debug_option_c8c442a3_u(t_19, v_13);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = __nm_cat(t_21, &*{", limit: "});
t_23 = k_strata_kernel_debug_u32_b59a57a5(v_14);
t_24 = __nm_cat(t_22, &*{t_23});
r_77 = __nm_cat(t_24, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
let mut v_25: Tstrata_types_LedgerUnit;
let mut v_26: Tstrata_types_LedgerScope;
let mut v_27: Tstrata_types_LedgerOrder;
let mut v_28: u32;
let mut v_29: u32;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
v_29 = __f4;
t_30 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea();
t_31 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_25);
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = __nm_cat(t_32, &*{", scope: "});
t_34 = k_strata_kernel_debug_types_LedgerScope_6878dbfc(v_26);
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = __nm_cat(t_35, &*{", order: "});
t_37 = k_strata_kernel_debug_types_LedgerOrder_9d3f7233(v_27);
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = __nm_cat(t_38, &*{", offset: "});
t_40 = k_strata_kernel_debug_u32_b59a57a5(v_28);
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = __nm_cat(t_41, &*{", limit: "});
t_43 = k_strata_kernel_debug_u32_b59a57a5(v_29);
t_44 = __nm_cat(t_42, &*{t_43});
r_77 = __nm_cat(t_44, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
let mut v_45: Tstrata_types_LedgerUnit;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
v_45 = __f0;
t_46 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4();
t_47 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_45);
t_48 = __nm_cat(t_46, &*{t_47});
r_77 = __nm_cat(t_48, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
let mut v_49: Tstrata_types_LedgerPoolName;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
v_49 = __f0;
t_50 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d();
t_51 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_49);
t_52 = __nm_cat(t_50, &*{t_51});
r_77 = __nm_cat(t_52, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
let mut v_53: Tstrata_types_LedgerOwner;
let mut v_54: Tstrata_types_LedgerUnit;
let mut v_55: Tstrata_types_LedgerScope;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
v_53 = __f0;
v_54 = __f1;
v_55 = __f2;
t_56 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b();
t_57 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5(v_53);
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = __nm_cat(t_58, &*{", unit: "});
t_60 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_54);
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = __nm_cat(t_61, &*{", scope: "});
t_63 = k_strata_kernel_debug_types_LedgerScope_6878dbfc(v_55);
t_64 = __nm_cat(t_62, &*{t_63});
r_77 = __nm_cat(t_64, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C7 => {
r_77 = __nm_tc004e1c1c6dfe911();
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
let mut v_65: Tstrata_types_LedgerUnit;
let mut v_66: i64;
let mut v_67: u32;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
t_68 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d();
t_69 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_65);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = __nm_cat(t_70, &*{", cutoff: "});
t_72 = k_strata_kernel_debug_i64_83d260ae(v_66);
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = __nm_cat(t_73, &*{", limit: "});
t_75 = k_strata_kernel_debug_u32_b59a57a5(v_67);
t_76 = __nm_cat(t_74, &*{t_75});
r_77 = __nm_cat(t_76, &*{" }"});
}
_ => {
__nm_trap();
}
}
}
return r_77;
}

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef__nm_init() -> Arc<String> {
return __nm_cat(__nm_te14a0e7367e5f154(), &*{"account: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef, k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d__nm_init() -> Arc<String> {
return __nm_cat(__nm_t6b16b525440c66c1(), &*{"pool: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d, k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4__nm_init() -> Arc<String> {
return __nm_cat(__nm_tb774f43c919cd362(), &*{"unit: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4, k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a__nm_init() -> Arc<String> {
return __nm_cat(__nm_t5caba1b6f875b78d(), &*{"account: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a, k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b__nm_init() -> Arc<String> {
return __nm_cat(__nm_t914e0fcb24e8fba3(), &*{"owner: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b, k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d__nm_init() -> Arc<String> {
return __nm_cat(__nm_t89d60fc329ef21b7(), &*{"unit: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d, k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e__nm_init() -> Arc<String> {
return __nm_cat(__nm_tf4e1a7f171f8b89a(), &*{"account: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e, k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea__nm_init() -> Arc<String> {
return __nm_cat(__nm_t72abdabd1ba9e6aa(), &*{"unit: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea, k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea__nm_init)) }

pub fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233(mut a0: Tstrata_types_LedgerOrder) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOrder::C0 => {
r_0 = __nm_t35f5a9d53ca7f267();
}
__nm_Tstrata_types_LedgerOrder::C1 => {
r_0 = __nm_t73c39676df36e7a3();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5(mut a0: Tstrata_types_LedgerOwner) -> Arc<String> {
let mut r_8: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6();
t_2 = k_strata_kernel_debug_types_PrincipalId_14653677(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
r_8 = __nm_cat(t_3, &*{" }"});
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
let mut v_4: Tstrata_types_LedgerPoolName;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c();
t_6 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_4);
t_7 = __nm_cat(t_5, &*{t_6});
r_8 = __nm_cat(t_7, &*{" }"});
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6__nm_init() -> Arc<String> {
return __nm_cat(__nm_tc514fc8ce804aafe(), &*{"principal: "});
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6, k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6__nm_init)) }

fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c__nm_init() -> Arc<String> {
return __nm_cat(__nm_tdb37e21d694f3b64(), &*{"pool: "});
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c, k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c__nm_init)) }

pub fn k_strata_kernel_debug_types_LedgerPoolName_ec402583(mut a0: Tstrata_types_LedgerPoolName) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_1 = __nm_cat(__nm_te46c69f6326f4773(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_LedgerScope_6878dbfc(mut a0: Tstrata_types_LedgerScope) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_1 = __nm_cat(__nm_t6288ef56f7273a52(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_LedgerUnit_b74d946b(mut a0: Tstrata_types_LedgerUnit) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_1 = __nm_cat(__nm_t5534a739d9d20f7f(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(mut a0: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_1 = __nm_cat(__nm_te8c3a8eaa31e378d(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_PrincipalId_14653677(mut a0: Tstrata_types_PrincipalId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_1 = __nm_cat(__nm_t72837e700429d137(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_RecordId_9f6053d9(mut a0: Tstrata_types_RecordId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_u64_e56c4624(a0.f_0);
t_1 = __nm_cat(__nm_t468ea366965c92ea(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e(mut a0: Tstrata_types_Resource) -> Arc<String> {
let mut r_8: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_2 = __nm_cat(__nm_t4ebf50e7eadbafe6(), &*{t_1});
r_8 = __nm_cat(t_2, &*{")"});
}
__nm_Tstrata_types_Resource::C1 => {
r_8 = __nm_t020220ccbf0b0aaa();
}
__nm_Tstrata_types_Resource::C2 => {
r_8 = __nm_t33788065f57c5828();
}
__nm_Tstrata_types_Resource::C3 => {
r_8 = __nm_t026ddbcdf94bb9e5();
}
__nm_Tstrata_types_Resource::C4(__f0) => {
let mut v_3: Tstd_Option_1e37c2cf;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
v_3 = __f0;
t_4 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc();
t_5 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<String> { k_strata_kernel_debug_types_LedgerUnit_b74d946b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_1500d187_u(t_5, v_3);
t_7 = __nm_cat(t_4, &*{t_6});
r_8 = __nm_cat(t_7, &*{" }"});
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc__nm_init() -> Arc<String> {
return __nm_cat(__nm_t030393d72718b642(), &*{"unit: "});
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc, k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc__nm_init)) }

pub fn k_strata_kernel_debug_types_Scope_973fbf08(mut a0: Tstrata_types_Scope) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = __nm_t2200ad70f62629a5();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = __nm_td2461949191865b0();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = __nm_t135da9184abdfef6();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_Shape_d236c0b5(mut a0: Tstrata_types_Shape) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Shape::C0 => {
r_0 = __nm_tec3df30ee95e84a0();
}
__nm_Tstrata_types_Shape::C1 => {
r_0 = __nm_tb74ae04d17863114();
}
__nm_Tstrata_types_Shape::C2 => {
r_0 = __nm_tee8acb5c673f209e();
}
__nm_Tstrata_types_Shape::C3 => {
r_0 = __nm_t57595963b7e36b7f();
}
__nm_Tstrata_types_Shape::C4 => {
r_0 = __nm_t9fa1d5441754496e();
}
__nm_Tstrata_types_Shape::C5 => {
r_0 = __nm_t446930593e60b237();
}
__nm_Tstrata_types_Shape::C6 => {
r_0 = __nm_tdfdce6c0c526971a();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04(mut a0: Tstrata_types_StateNeed) -> Arc<String> {
let mut r_110: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut v_1: Tstrata_types_RecordId;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b();
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{", id: "});
t_6 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_1);
t_7 = __nm_cat(t_5, &*{t_6});
r_110 = __nm_cat(t_7, &*{" }"});
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
let mut v_8: Tstrata_types_ObjectTypeId;
let mut v_9: Tstrata_types_FieldId;
let mut v_10: Tstrata_types_Value;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
v_8 = __f0;
v_9 = __f1;
v_10 = __f2;
t_11 = k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b();
t_12 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_8);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_13, &*{", field: "});
t_15 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_9);
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(t_16, &*{", value: "});
t_18 = k_strata_kernel_debug_types_Value_e585e563(v_10);
t_19 = __nm_cat(t_17, &*{t_18});
r_110 = __nm_cat(t_19, &*{" }"});
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
let mut v_20: Tstrata_types_ObjectTypeId;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
v_20 = __f0;
t_21 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_20);
t_22 = __nm_cat(__nm_td124620b3dfc6828(), &*{t_21});
r_110 = __nm_cat(t_22, &*{")"});
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
let mut v_23: Tstrata_types_ObjectTypeId;
let mut v_24: Tstd_Option_9c2dd50d;
let mut v_25: u32;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
v_23 = __f0;
v_24 = __f1;
v_25 = __f2;
t_26 = k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7();
t_27 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_23);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = __nm_cat(t_28, &*{", after: "});
t_30 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<String> { k_strata_kernel_debug_types_RecordId_9f6053d9(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>>) };
t_31 = k_strata_kernel_debug_option_0099c69c_u(t_30, v_24);
t_32 = __nm_cat(t_29, &*{t_31});
t_33 = __nm_cat(t_32, &*{", limit: "});
t_34 = k_strata_kernel_debug_u32_b59a57a5(v_25);
t_35 = __nm_cat(t_33, &*{t_34});
r_110 = __nm_cat(t_35, &*{" }"});
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
let mut v_36: Tstrata_types_ObjectTypeId;
let mut v_37: Tstd_Map_53439446;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_43: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
v_36 = __f0;
v_37 = __f1;
t_38 = k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039();
t_39 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_36);
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = __nm_cat(t_40, &*{", fields: "});
t_42 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_43 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_44 = k_strata_kernel_debug_map_44232892_u(t_42, t_43, v_37);
t_45 = __nm_cat(t_41, &*{t_44});
r_110 = __nm_cat(t_45, &*{" }"});
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
let mut v_46: Tstrata_types_LedgerNeed;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
v_46 = __f0;
t_47 = k_strata_kernel_debug_types_LedgerNeed_f4404449(v_46);
t_48 = __nm_cat(__nm_t0bcdd6f9ef392993(), &*{t_47});
r_110 = __nm_cat(t_48, &*{")"});
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_49: Tstrata_types_ObjectTypeId;
let mut v_50: Tstrata_types_FieldId;
let mut v_51: Tstrata_types_IndexBound;
let mut v_52: Tstrata_types_IndexBound;
let mut v_53: u8;
let mut v_54: Tstd_Option_7793767e;
let mut v_55: u32;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
v_52 = __f3;
v_53 = __f4;
v_54 = __f5;
v_55 = __f6;
t_56 = k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb();
t_57 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_49);
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = __nm_cat(t_58, &*{", field: "});
t_60 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_50);
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = __nm_cat(t_61, &*{", lower: "});
t_63 = k_strata_kernel_debug_types_IndexBound_fec7ed95(v_51);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = __nm_cat(t_64, &*{", upper: "});
t_66 = k_strata_kernel_debug_types_IndexBound_fec7ed95(v_52);
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = __nm_cat(t_67, &*{", descending: "});
t_69 = k_strata_kernel_debug_bool_a84b00b3(v_53);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = __nm_cat(t_70, &*{", after: "});
t_72 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<String> { k_strata_kernel_debug_types_IndexPosition_a0d3e96c(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>) };
t_73 = k_strata_kernel_debug_option_f6a40fe6_u(t_72, v_54);
t_74 = __nm_cat(t_71, &*{t_73});
t_75 = __nm_cat(t_74, &*{", limit: "});
t_76 = k_strata_kernel_debug_u32_b59a57a5(v_55);
t_77 = __nm_cat(t_75, &*{t_76});
r_110 = __nm_cat(t_77, &*{" }"});
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_78: Tstrata_types_ObjectTypeId;
let mut v_79: Tstrata_types_FieldId;
let mut v_80: Tstrata_types_Value;
let mut v_81: Arc<String>;
let mut v_82: u8;
let mut v_83: Tstd_Option_7793767e;
let mut v_84: u32;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
v_78 = __f0;
v_79 = __f1;
v_80 = __f2;
v_81 = __f3;
v_82 = __f4;
v_83 = __f5;
v_84 = __f6;
t_85 = k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef();
t_86 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_78);
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = __nm_cat(t_87, &*{", field: "});
t_89 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_79);
t_90 = __nm_cat(t_88, &*{t_89});
t_91 = __nm_cat(t_90, &*{", value: "});
t_92 = k_strata_kernel_debug_types_Value_e585e563(v_80);
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = __nm_cat(t_93, &*{", order: "});
t_95 = k_strata_kernel_debug_str_366768f8(v_81);
t_96 = __nm_cat(t_94, &*{t_95});
t_97 = __nm_cat(t_96, &*{", descending: "});
t_98 = k_strata_kernel_debug_bool_a84b00b3(v_82);
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = __nm_cat(t_99, &*{", after: "});
t_101 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<String> { k_strata_kernel_debug_types_IndexPosition_a0d3e96c(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>) };
t_102 = k_strata_kernel_debug_option_f6a40fe6_u(t_101, v_83);
t_103 = __nm_cat(t_100, &*{t_102});
t_104 = __nm_cat(t_103, &*{", limit: "});
t_105 = k_strata_kernel_debug_u32_b59a57a5(v_84);
t_106 = __nm_cat(t_104, &*{t_105});
r_110 = __nm_cat(t_106, &*{" }"});
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
let mut v_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
v_107 = __f0;
t_108 = k_strata_kernel_debug_str_366768f8(v_107);
t_109 = __nm_cat(__nm_t975caf8125214109(), &*{t_108});
r_110 = __nm_cat(t_109, &*{")"});
}
_ => {
__nm_trap();
}
}
}
return r_110;
}

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b__nm_init() -> Arc<String> {
return __nm_cat(__nm_tb91ea74054fa0b9a(), &*{"object: "});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b, k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b__nm_init)) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b__nm_init() -> Arc<String> {
return __nm_cat(__nm_tc68c3812d6b485ba(), &*{"object: "});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b, k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b__nm_init)) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039__nm_init() -> Arc<String> {
return __nm_cat(__nm_t6b942daf902a27a5(), &*{"object: "});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039, k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039__nm_init)) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef__nm_init() -> Arc<String> {
return __nm_cat(__nm_t9230f6337ef9df60(), &*{"object: "});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef, k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef__nm_init)) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb__nm_init() -> Arc<String> {
return __nm_cat(__nm_ta80dca30531fbe90(), &*{"object: "});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb, k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb__nm_init)) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7__nm_init() -> Arc<String> {
return __nm_cat(__nm_tbb2fcd486f632f1f(), &*{"object: "});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7, k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7__nm_init)) }

pub fn k_strata_kernel_debug_types_Uuid_92683a93(mut a0: Tstrata_types_Uuid) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_debug_types_Value_e585e563(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut r_19: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_19 = __nm_t431f77e4d2b517de();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_0: u8;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_bool_a84b00b3(v_0);
t_2 = __nm_cat(__nm_t3dfa92cf0770a7a6(), &*{t_1});
r_19 = __nm_cat(t_2, &*{")"});
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_3: i64;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
v_3 = __f0;
t_4 = k_strata_kernel_debug_i64_83d260ae(v_3);
t_5 = __nm_cat(__nm_t3b140fd6ebd8fd73(), &*{t_4});
r_19 = __nm_cat(t_5, &*{")"});
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
v_6 = __f0;
t_7 = k_strata_kernel_debug_str_366768f8(v_6);
t_8 = __nm_cat(__nm_t0e826d759e6f6fb5(), &*{t_7});
r_19 = __nm_cat(t_8, &*{")"});
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_9: i64;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_9 = __f0;
t_10 = k_strata_kernel_debug_i64_83d260ae(v_9);
t_11 = __nm_cat(__nm_tc5cdababc933a5f6(), &*{t_10});
r_19 = __nm_cat(t_11, &*{")"});
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_12: Tstrata_types_RecordId;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_12 = __f0;
t_13 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_12);
t_14 = __nm_cat(__nm_tab52609e76b500d8(), &*{t_13});
r_19 = __nm_cat(t_14, &*{")"});
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_15: Arc<Vec<Tstrata_types_Value>>;
let mut t_16: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
v_15 = __f0;
t_16 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_17 = k_strata_kernel_debug_array_0944478f_u(t_16, v_15);
t_18 = __nm_cat(__nm_t83ffbce60b62dd64(), &*{t_17});
r_19 = __nm_cat(t_18, &*{")"});
}
_ => {
__nm_trap();
}
}
}
return r_19;
}

pub fn k_strata_kernel_debug_u32_b59a57a5(mut a0: u32) -> Arc<String> {
let mut t_0: Big;
t_0 = __nm_bofu(((a0) as u128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_u64_e56c4624(mut a0: u64) -> Arc<String> {
let mut t_0: Big;
t_0 = __nm_bofu(((a0) as u128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(mut a0: Arc<Vec<Tstrata_types_Expr>>, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Arc<String>) -> Arc<String> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_20: Arc<String>;
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_20 = __nm_cat(a3, &*{a2});
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Arc<Vec<Big>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_9: u64;
let mut t_10: u64;
t_3 = Big::S(0i64);
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = k_std_array_range_b5e8a0dd_u(t_3, t_4);
t_6 = __nm_cat(a3, &*{"("});
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.write_joined");
let mut t_8: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut r_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Big;
let mut t_18: Tstrata_types_Expr;
let mut t_19: Arc<String>;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_12 = Big::S(0i64);
t_13 = __nm_beq(t_8.clone(), t_12);
if (t_13) != 0 {
r_15 = __nm_t3776096e9733584b();
} else {
let mut t_14: Arc<String>;
t_14 = __nm_cat(__nm_ta7ce2e9ba5625416(), &*{a1.as_str()});
r_15 = __nm_cat(t_14, &*{" "});
}
t_16 = __nm_cat(t_7, &*{r_15});
t_17 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.write_joined", &*{"array: out of bounds"});
} else {
}
t_18 = a0[__nm_ix(((__nm_btos(t_8)) as u64))].clone();
t_19 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_18);
t_7 = __nm_cat(t_16, &*{t_19});
t_9 = (t_9).wrapping_add(1u64);
}
r_20 = __nm_cat(t_7, &*{")"});
}
return r_20;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_0a42b42b_u(mut a0: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut a1: Tstd_Option_ac72a09a, mut a2: Tstrata_types_Scope, mut a3: Arc<String>) -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstd_Option_4876a7a4;
let mut r_3: Tstrata_types_Result_5281cd8e;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(a2, a3.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4876a7a4::C0 => {
let mut t_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>;
t_1 = (&*(a0.f_0))(a1);
r_3 = (&*(t_1))(a3);
}
__nm_Tstd_Option_4876a7a4::C1(__f0) => {
let mut v_2: Tstrata_types_Shape;
v_2 = __f0;
r_3 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_0e782069(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_47d36745;
let mut r_4: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_87621417(a0);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_1: Tstrata_types_Expr;
v_1 = __f0;
r_4 = k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u(v_1, t_0.f_1);
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_2: Arc<String>;
let mut t_3: Tstrata_types_Result_51e0da99;
v_2 = __f0;
t_3 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_2)) };
r_4 = Tstd_Tuple2_47d36745 { f_0: t_3, f_1: t_0.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_138d018c(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<Vec<u32>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_4: u64;
let mut t_5: u64;
let mut t_29: Big;
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = Big::S(3i64);
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.is_slug");
let mut t_3: u32;
let mut x_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_28: Big;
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
let mut t_10: Big;
let mut t_11: u8;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: u8;
let mut t_15: Big;
let mut t_16: u8;
let mut t_17: Big;
let mut t_18: u8;
let mut t_19: u8;
let mut t_20: u8;
let mut r_27: Big;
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
let mut t_21: Big;
let mut t_22: u8;
let mut r_26: Big;
t_21 = Big::S(45i64);
t_22 = __nm_beq(x_7, t_21);
if (t_22) != 0 {
let mut t_23: Big;
let mut t_24: u8;
let mut r_25: Big;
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
let mut t_0: Tstrata_types_Result_f9bc265d;
let mut r_7: Tstrata_types_Result_862bda5f;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_1: u8;
let mut r_5: Tstrata_types_Result_862bda5f;
v_1 = __f0;
if (v_1) != 0 {
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: Tstrata_types_Value;
t_2 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
t_3 = (((t_2) == (a2)) as u8);
t_4 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_3)) };
r_5 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_4)) };
} else {
r_5 = k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2();
}
r_7 = r_5;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_6: Tstrata_types_EvalError;
v_6 = __f0;
r_7 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2, k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_26aca3c2(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_3: u8;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_3550992f(a0.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut t_2: Big;
t_1 = k_std_str_grapheme_count_2b5b6d92(a0);
t_2 = Big::S(1i64);
r_3 = __nm_beq(t_1, t_2);
} else {
r_3 = 0u8;
}
return r_3;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser, mut a1: Arc<String>) -> Tstd_Tuple2_ba8de39a {
let mut x_0: Tstd_Option_2ae9e396;
let mut r_12: Tstd_Tuple2_ba8de39a;
x_0 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(a0.clone());
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_12 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_1: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut r_11: Tstd_Tuple2_ba8de39a;
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
let mut v_2: Arc<String>;
let mut t_3: u8;
let mut r_7: Tstd_Tuple2_ba8de39a;
v_2 = __f0;
t_3 = __nm_seq(&*{v_2}, &*{a1});
if (t_3) != 0 {
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Tstrata_kernel_model_core_tenant_rule_language_Parser;
t_4 = Big::S(1i64);
t_5 = __nm_badd(a0.f_1, t_4);
t_6 = Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: a0.f_0, f_1: t_5 };
r_7 = Tstd_Tuple2_ba8de39a { f_0: 1u8, f_1: t_6 };
} else {
r_7 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
r_11 = r_7;
}
_ => {
r_11 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
}
}
r_12 = r_11;
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3338f249_u(mut a0: Arc<Vec<Tstrata_types_Result_862bda5f>>, mut a1: u8, mut a2: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut t_0: u8;
let mut t_1: Tstrata_types_Value;
let mut t_2: Tstrata_types_Result_862bda5f;
let mut t_3: Tstrata_types_Result_862bda5f;
let mut t_5: u64;
let mut t_6: u64;
t_0 = ((a1) ^ (1u8));
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_0)) };
t_2 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1)) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.kleene");
let mut t_4: Tstrata_types_Result_862bda5f;
let mut r_55: Tstrata_types_Result_862bda5f;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a0[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_8: Tstrata_types_Value;
let mut r_53: Tstrata_types_Result_862bda5f;
v_8 = __f0.clone();
{ let __nm_s = v_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
let mut r_26: Tstrata_types_Result_862bda5f;
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_9: Tstrata_types_Value;
let mut r_24: Tstrata_types_Result_862bda5f;
v_9 = __f0;
{ let __nm_s = v_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_24 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_10: u8;
let mut t_11: u8;
let mut r_13: Tstrata_types_Result_862bda5f;
v_10 = __f0.clone();
t_11 = (((v_10) == (a1)) as u8);
if (t_11) != 0 {
let mut t_12: Tstrata_types_Value;
t_12 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(a1)) };
r_13 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_12)) };
} else {
r_13 = t_3;
}
r_24 = r_13;
}
_ => {
let mut t_15: Tstrata_types_EvalError;
t_15 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_9);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_15)) };
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_25: Tstrata_types_EvalError;
v_25 = __f0;
r_26 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_26;
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_27: u8;
let mut t_28: u8;
let mut r_47: Tstrata_types_Result_862bda5f;
v_27 = __f0;
t_28 = (((v_27) == (a1)) as u8);
if (t_28) != 0 {
r_47 = t_3;
} else {
let mut r_46: Tstrata_types_Result_862bda5f;
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_29: Tstrata_types_Value;
let mut r_44: Tstrata_types_Result_862bda5f;
v_29 = __f0;
{ let __nm_s = v_29.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_44 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_30: u8;
let mut t_31: u8;
let mut r_33: Tstrata_types_Result_862bda5f;
v_30 = __f0.clone();
t_31 = (((v_30) == (a1)) as u8);
if (t_31) != 0 {
let mut t_32: Tstrata_types_Value;
t_32 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(a1)) };
r_33 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_32)) };
} else {
r_33 = t_3;
}
r_44 = r_33;
}
_ => {
let mut t_35: Tstrata_types_EvalError;
t_35 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_29);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_35)) };
}
}
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_45: Tstrata_types_EvalError;
v_45 = __f0;
r_46 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_45)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
}
r_53 = r_47;
}
_ => {
r_53 = t_3;
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_55 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_55;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

fn k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595, k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_34350459(mut a0: Tstd_Option_2ae9e396) -> u8 {
let mut r_15: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_0: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut r_14: u8;
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: u8;
let mut t_5: u64;
let mut t_6: u64;
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_34350459_k0f9d5bf4();
t_3 = 0u8;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.ends_operand");
let mut t_4: Arc<String>;
let mut t_8: u8;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = __nm_seq(&*{t_4}, &*{v_1.as_str()});
t_3 = ((t_3) | (t_8));
t_5 = (t_5).wrapping_add(1u64);
}
r_14 = ((t_3) ^ (1u8));
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
let mut v_11: Arc<String>;
let mut t_12: u8;
let mut t_13: u8;
v_11 = __f0;
t_12 = __nm_seq(&*{v_11.as_str()}, &*{")"});
t_13 = __nm_seq(&*{v_11}, &*{"]"});
r_14 = ((t_12) | (t_13));
}
_ => {
r_14 = 1u8;
}
}
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

fn k_strata_kernel_model_core_tenant_rule_lan_34350459_k0f9d5bf4__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_t7067a6eec88c27b9(); __nm_push("strata.kernel.model_core.tenant_rule_language.ends_operand", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_t5260650a9abd9bde(); __nm_push("strata.kernel.model_core.tenant_rule_language.ends_operand", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = __nm_te3ca256e584378cb(); __nm_push("strata.kernel.model_core.tenant_rule_language.ends_operand", &mut __t, __v); __t };
return { let mut __t = t_3; let __v = __nm_t7e15593219a5c010(); __nm_push("strata.kernel.model_core.tenant_rule_language.ends_operand", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_34350459_k0f9d5bf4() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_34350459_k0f9d5bf4, k_strata_kernel_model_core_tenant_rule_lan_34350459_k0f9d5bf4__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f(mut a0: Arc<String>) -> u8 {
let mut x_0: Arc<Vec<u32>>;
let mut x_1: Big;
let mut t_3: Arc<dyn Fn(u32) -> Big>;
let mut t_4: Arc<Vec<Big>>;
let mut t_5: u64;
let mut t_6: u64;
let mut x_8: Arc<Vec<Big>>;
let mut t_9: Big;
let mut t_10: u8;
let mut r_100: u8;
let mut r_217: u8;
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
r_100 = k_strata_kernel_model_core_tenant_rule_lan_3550992f_o0(x_8.clone());
} else {
r_100 = k_strata_kernel_model_core_tenant_rule_lan_3550992f_o1(x_1.clone(), x_8.clone());
}
if (r_100) != 0 {
r_217 = 1u8;
} else {
r_217 = k_strata_kernel_model_core_tenant_rule_lan_3550992f_o2(x_1, x_8, x_0);
}
return r_217;
}

fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983__nm_init() -> Arc<Vec<u32>> {
return Arc::new(Vec::<u32>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983() -> Arc<Vec<u32>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983, k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d__nm_init() -> Tstd_Tuple2_ae8f356c {
let mut t_0: Arc<Vec<Arc<Vec<u32>>>>;
let mut t_1: Arc<Vec<u32>>;
t_0 = Arc::new(Vec::<Arc<Vec<u32>>>::new());
t_1 = Arc::new(Vec::<u32>::new());
return Tstd_Tuple2_ae8f356c { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d() -> Tstd_Tuple2_ae8f356c { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d, k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_115(mut a0: Big) -> u8 {
let mut t_116: Big;
let mut t_117: u8;
let mut t_118: Big;
let mut t_119: u8;
t_116 = Big::S(917536i64);
t_117 = __nm_ble(t_116, a0.clone());
t_118 = Big::S(917630i64);
t_119 = __nm_ble(a0, t_118);
return ((t_117) & (t_119));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_143(mut a0: Arc<Vec<u32>>) -> u8 {
let mut x_144: Big;
let mut t_145: Big;
let mut t_146: u8;
let mut r_214: u8;
x_144 = __nm_bofu((((a0.len() as u64)) as u128));
t_145 = Big::S(0i64);
t_146 = __nm_beq(x_144.clone(), t_145);
if (t_146) != 0 {
r_214 = 0u8;
} else {
let mut t_147: Big;
let mut t_148: Big;
let mut x_149: u32;
let mut t_150: Big;
let mut x_151: Big;
let mut t_152: Big;
let mut t_153: Big;
let mut x_154: Arc<Vec<u32>>;
let mut t_155: u8;
let mut t_156: Big;
let mut t_157: Big;
let mut t_158: u8;
let mut t_159: Big;
let mut t_160: Big;
let mut t_161: u8;
let mut t_162: u8;
let mut t_163: u8;
let mut t_164: u8;
let mut t_165: Big;
let mut t_166: Big;
let mut t_167: u8;
let mut t_168: Big;
let mut t_169: Big;
let mut t_170: u8;
let mut t_171: u8;
let mut t_172: Big;
let mut t_173: Big;
let mut t_174: u8;
let mut t_175: u8;
let mut t_176: Big;
let mut t_177: Big;
let mut t_178: u8;
let mut t_179: u8;
let mut t_180: u8;
let mut t_181: u8;
let mut r_213: u8;
t_147 = Big::S(0i64);
t_148 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_147.clone(), Big::S(0i64))) | (__nm_ble(t_148, t_147.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
x_149 = a0[__nm_ix(((__nm_btos(t_147)) as u64))].clone();
t_150 = Big::S(1i64);
x_151 = __nm_bsub(x_144, t_150);
t_152 = Big::S(1i64);
t_153 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_152.clone(), Big::S(0i64))) | (((__nm_blt(x_151.clone(), Big::S(0i64))) | (((__nm_blt(t_153.clone(), t_152.clone())) | (__nm_blt(__nm_bsub(t_153.clone(), t_152.clone()), x_151.clone())))))))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
x_154 = __nm_arr_slice("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", a0, ((__nm_btos(t_152)) as u64), ((__nm_btos(x_151.clone())) as u64));
t_155 = k_strata_kernel_model_core_tenant_rule_lan_8b60def1(x_149);
t_156 = Big::S(127462i64);
t_157 = k_std_char_code_b1b749bb(x_149);
t_158 = __nm_ble(t_156, t_157);
t_159 = k_std_char_code_b1b749bb(x_149);
t_160 = Big::S(127487i64);
t_161 = __nm_ble(t_159, t_160);
t_162 = ((t_158) & (t_161));
t_163 = ((t_162) ^ (1u8));
t_164 = ((t_155) & (t_163));
t_165 = Big::S(48i64);
t_166 = k_std_char_code_b1b749bb(x_149);
t_167 = __nm_ble(t_165, t_166);
t_168 = k_std_char_code_b1b749bb(x_149);
t_169 = Big::S(57i64);
t_170 = __nm_ble(t_168, t_169);
t_171 = ((t_167) & (t_170));
t_172 = k_std_char_code_b1b749bb(x_149);
t_173 = Big::S(35i64);
t_174 = __nm_beq(t_172, t_173);
t_175 = ((t_171) | (t_174));
t_176 = k_std_char_code_b1b749bb(x_149);
t_177 = Big::S(42i64);
t_178 = __nm_beq(t_176, t_177);
t_179 = ((t_175) | (t_178));
t_180 = ((t_179) ^ (1u8));
t_181 = ((t_164) & (t_180));
if (t_181) != 0 {
let mut t_182: Big;
let mut t_183: u8;
let mut r_189: u8;
let mut x_190: u8;
let mut r_195: Arc<Vec<u32>>;
let mut x_196: Arc<Vec<u32>>;
let mut x_197: Big;
let mut t_198: Big;
let mut t_199: u8;
let mut r_205: u8;
let mut x_206: u8;
let mut t_207: Big;
let mut t_208: u8;
let mut t_209: u8;
let mut t_210: u8;
let mut t_211: u8;
let mut t_212: u8;
t_182 = Big::S(0i64);
t_183 = __nm_blt(t_182, x_151.clone());
if (t_183) != 0 {
let mut t_184: Big;
let mut t_185: Big;
let mut t_186: u32;
let mut t_187: u8;
let mut t_188: u8;
t_184 = Big::S(0i64);
t_185 = __nm_bofu((((x_154.len() as u64)) as u128));
if (((__nm_blt(t_184.clone(), Big::S(0i64))) | (__nm_ble(t_185, t_184.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_186 = x_154[__nm_ix(((__nm_btos(t_184)) as u64))].clone();
t_187 = k_strata_kernel_model_core_tenant_rule_lan_f44d439f(t_186);
t_188 = k_strata_kernel_model_core_tenant_rule_lan_b643c33d(x_149);
r_189 = ((t_187) & (t_188));
} else {
r_189 = 0u8;
}
x_190 = r_189;
if (x_190) != 0 {
let mut t_191: Big;
let mut t_192: Big;
let mut t_193: Big;
let mut t_194: Big;
t_191 = Big::S(1i64);
t_192 = Big::S(1i64);
t_193 = __nm_bsub(x_151, t_192);
t_194 = __nm_bofu((((x_154.len() as u64)) as u128));
if (((__nm_blt(t_191.clone(), Big::S(0i64))) | (((__nm_blt(t_193.clone(), Big::S(0i64))) | (((__nm_blt(t_194.clone(), t_191.clone())) | (__nm_blt(__nm_bsub(t_194.clone(), t_191.clone()), t_193.clone())))))))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
r_195 = __nm_arr_slice("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", x_154, ((__nm_btos(t_191)) as u64), ((__nm_btos(t_193)) as u64));
} else {
r_195 = x_154;
}
x_196 = r_195;
x_197 = __nm_bofu((((x_196.len() as u64)) as u128));
t_198 = Big::S(1i64);
t_199 = __nm_beq(x_197.clone(), t_198);
if (t_199) != 0 {
let mut t_200: Big;
let mut t_201: Big;
let mut t_202: u32;
let mut t_203: Big;
let mut t_204: Big;
t_200 = Big::S(0i64);
t_201 = __nm_bofu((((x_196.len() as u64)) as u128));
if (((__nm_blt(t_200.clone(), Big::S(0i64))) | (__nm_ble(t_201, t_200.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_202 = {x_196}[__nm_ix(((__nm_btos(t_200)) as u64))].clone();
t_203 = k_std_char_code_b1b749bb(t_202);
t_204 = Big::S(65039i64);
r_205 = __nm_beq(t_203, t_204);
} else {
r_205 = 0u8;
}
x_206 = r_205;
t_207 = Big::S(0i64);
t_208 = __nm_beq(x_197, t_207);
t_209 = ((t_208) | (x_206));
t_210 = k_strata_kernel_model_core_tenant_rule_lan_61f41e30(x_149);
t_211 = ((t_210) | (x_190));
t_212 = ((t_211) | (x_206));
r_213 = ((t_209) & (t_212));
} else {
r_213 = 0u8;
}
r_214 = r_213;
}
return r_214;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_2(mut a0: u32) -> Big {
return k_std_char_code_b1b749bb(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_o0(mut x_8: Arc<Vec<Big>>) -> u8 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: u8;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: u8;
let mut t_21: u8;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: u8;
let mut t_27: u8;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u8;
let mut t_33: u8;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: u8;
let mut t_39: u8;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: u8;
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: u8;
let mut t_50: u8;
let mut t_51: Big;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: Big;
let mut t_55: u8;
let mut t_56: Big;
let mut t_57: Big;
let mut t_58: Big;
let mut t_59: Big;
let mut t_60: u8;
let mut t_61: u8;
let mut t_62: u8;
let mut r_100: u8;
t_11 = Big::S(48i64);
t_12 = Big::S(0i64);
t_13 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_14 = x_8[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
t_15 = __nm_ble(t_11, t_14);
t_16 = Big::S(0i64);
t_17 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_18 = x_8[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
t_19 = Big::S(57i64);
t_20 = __nm_ble(t_18, t_19);
t_21 = ((t_15) & (t_20));
t_22 = Big::S(0i64);
t_23 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_ble(t_23, t_22.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_24 = x_8[__nm_ix(((__nm_btos(t_22)) as u64))].clone();
t_25 = Big::S(35i64);
t_26 = __nm_beq(t_24, t_25);
t_27 = ((t_21) | (t_26));
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_30 = x_8[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
t_31 = Big::S(42i64);
t_32 = __nm_beq(t_30, t_31);
t_33 = ((t_27) | (t_32));
t_34 = Big::S(1i64);
t_35 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_ble(t_35, t_34.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_43 = x_8[__nm_ix(((__nm_btos(t_41)) as u64))].clone();
t_44 = __nm_ble(t_40, t_43);
t_45 = Big::S(0i64);
t_46 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (__nm_ble(t_46, t_45.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_54 = x_8[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
t_55 = __nm_ble(t_51, t_54);
t_56 = Big::S(1i64);
t_57 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_ble(t_57, t_56.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_58 = {x_8}[__nm_ix(((__nm_btos(t_56)) as u64))].clone();
t_59 = Big::S(127487i64);
t_60 = __nm_ble(t_58, t_59);
t_61 = ((t_55) & (t_60));
t_62 = ((t_50) & (t_61));
r_100 = ((t_39) | (t_62));
return r_100;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_o1(mut x_1: Big, mut x_8: Arc<Vec<Big>>) -> u8 {
let mut t_63: Big;
let mut t_64: u8;
let mut r_99: u8;
let mut r_100: u8;
t_63 = Big::S(3i64);
t_64 = __nm_beq(x_1, t_63);
if (t_64) != 0 {
let mut t_65: Big;
let mut t_66: Big;
let mut t_67: Big;
let mut t_68: Big;
let mut t_69: u8;
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: Big;
let mut t_74: u8;
let mut t_75: u8;
let mut t_76: Big;
let mut t_77: Big;
let mut t_78: Big;
let mut t_79: Big;
let mut t_80: u8;
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: Big;
let mut t_84: Big;
let mut t_85: u8;
let mut t_86: u8;
let mut t_87: Big;
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: Big;
let mut t_91: u8;
let mut t_92: u8;
let mut t_93: Big;
let mut t_94: Big;
let mut t_95: Big;
let mut t_96: Big;
let mut t_97: u8;
let mut t_98: u8;
t_65 = Big::S(1i64);
t_66 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (__nm_ble(t_66, t_65.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_67 = x_8[__nm_ix(((__nm_btos(t_65)) as u64))].clone();
t_68 = Big::S(65039i64);
t_69 = __nm_beq(t_67, t_68);
t_70 = Big::S(2i64);
t_71 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (__nm_ble(t_71, t_70.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_79 = x_8[__nm_ix(((__nm_btos(t_77)) as u64))].clone();
t_80 = __nm_ble(t_76, t_79);
t_81 = Big::S(0i64);
t_82 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_ble(t_82, t_81.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_83 = x_8[__nm_ix(((__nm_btos(t_81)) as u64))].clone();
t_84 = Big::S(57i64);
t_85 = __nm_ble(t_83, t_84);
t_86 = ((t_80) & (t_85));
t_87 = Big::S(0i64);
t_88 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_87.clone(), Big::S(0i64))) | (__nm_ble(t_88, t_87.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_89 = x_8[__nm_ix(((__nm_btos(t_87)) as u64))].clone();
t_90 = Big::S(35i64);
t_91 = __nm_beq(t_89, t_90);
t_92 = ((t_86) | (t_91));
t_93 = Big::S(0i64);
t_94 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_93.clone(), Big::S(0i64))) | (__nm_ble(t_94, t_93.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_95 = {x_8}[__nm_ix(((__nm_btos(t_93)) as u64))].clone();
t_96 = Big::S(42i64);
t_97 = __nm_beq(t_95, t_96);
t_98 = ((t_92) | (t_97));
r_99 = ((t_75) & (t_98));
} else {
r_99 = 0u8;
}
r_100 = r_99;
return r_100;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_o2(mut x_1: Big, mut x_8: Arc<Vec<Big>>, mut x_0: Arc<Vec<u32>>) -> u8 {
let mut t_101: Big;
let mut t_102: u8;
let mut r_127: u8;
let mut r_216: u8;
let mut r_217: u8;
t_101 = Big::S(3i64);
t_102 = __nm_ble(t_101, x_1.clone());
if (t_102) != 0 {
let mut t_103: Big;
let mut t_104: Big;
let mut t_105: Big;
let mut t_106: Big;
let mut t_107: u8;
let mut t_108: Big;
let mut t_109: Big;
let mut t_110: Big;
let mut t_111: Big;
let mut t_112: Big;
let mut t_113: u8;
let mut t_114: u8;
let mut t_120: Arc<dyn Fn(Big) -> u8>;
let mut t_121: Big;
let mut t_122: Big;
let mut t_123: Big;
let mut t_124: Big;
let mut t_125: Arc<Vec<Big>>;
let mut t_126: u8;
t_103 = Big::S(0i64);
t_104 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_103.clone(), Big::S(0i64))) | (__nm_ble(t_104, t_103.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_105 = x_8[__nm_ix(((__nm_btos(t_103)) as u64))].clone();
t_106 = Big::S(127988i64);
t_107 = __nm_beq(t_105, t_106);
t_108 = Big::S(1i64);
t_109 = __nm_bsub(x_1.clone(), t_108);
t_110 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_109.clone(), Big::S(0i64))) | (__nm_ble(t_110, t_109.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_125 = __nm_arr_slice("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", x_8, ((__nm_btos(t_121)) as u64), ((__nm_btos(t_123)) as u64));
t_126 = k_std_array_all_12daa9cd_u(t_120, t_125);
r_127 = ((t_114) & (t_126));
} else {
r_127 = 0u8;
}
if (r_127) != 0 {
r_216 = 1u8;
} else {
let mut t_128: Tstd_Tuple2_ae8f356c;
let mut t_129: Tstd_Tuple2_ae8f356c;
let mut t_131: u64;
let mut t_132: u64;
let mut x_141: Tstd_Tuple2_ae8f356c;
let mut x_142: Arc<Vec<Arc<Vec<u32>>>>;
let mut t_215: Arc<dyn Fn(Arc<Vec<u32>>) -> u8>;
t_128 = k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d();
t_129 = t_128;
t_131 = 0u64;
t_132 = (x_0.len() as u64);
'l_L_133: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme");
let mut t_130: u32;
let mut t_134: Big;
let mut t_135: Big;
let mut t_136: u8;
let mut r_140: Tstd_Tuple2_ae8f356c;
if ((((t_131) >= (t_132)) as u8)) != 0 {
break 'l_L_133;
} else {
}
t_130 = x_0[__nm_ix(t_131)].clone();
t_134 = k_std_char_code_b1b749bb(t_130);
t_135 = Big::S(8205i64);
t_136 = __nm_beq(t_134, t_135);
if (t_136) != 0 {
let mut t_137: Arc<Vec<Arc<Vec<u32>>>>;
let mut t_138: Arc<Vec<u32>>;
t_137 = { let mut __t = t_129.f_0; let __v = t_129.f_1; __nm_push("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &mut __t, __v); __t };
t_138 = k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983();
r_140 = Tstd_Tuple2_ae8f356c { f_0: t_137, f_1: t_138 };
} else {
let mut t_139: Arc<Vec<u32>>;
t_139 = { let mut __t = t_129.f_1; let __v = t_130; __nm_push("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &mut __t, __v); __t };
r_140 = Tstd_Tuple2_ae8f356c { f_0: t_129.f_0, f_1: t_139 };
}
t_129 = r_140;
t_131 = (t_131).wrapping_add(1u64);
}
x_141 = t_129;
x_142 = { let mut __t = x_141.f_0; let __v = x_141.f_1; __nm_push("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &mut __t, __v); __t };
t_215 = { (Arc::new(move |_a0: Arc<Vec<u32>>| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_143(_a0) }) as Arc<dyn Fn(Arc<Vec<u32>>) -> u8>) };
r_216 = k_std_array_all_819d2fdd_u(t_215, x_142);
}
r_217 = r_216;
return r_217;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstrata_types_Result_862bda5f;
let mut r_5: Tstrata_types_Result_f9bc265d;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1: Tstrata_types_Value;
let mut t_2: Tstrata_types_Value;
let mut t_3: u8;
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957();
t_3 = k_strata_types_Value_eq_f48447d0_u(v_1, t_2);
r_5 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(t_3)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_4: Tstrata_types_EvalError;
v_4 = __f0;
r_5 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957, k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_3dcb459a(mut a0: Arc<String>) -> Tstrata_types_Result_fe8fc072 {
let mut x_0: Arc<Vec<u32>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
x_0 = k_std_str_chars_34ebed42(a0);
x_1 = __nm_bofu((((x_0.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = k_strata_kernel_model_core_tenant_rule_lan_3dcb459a_k4cd7cc54();
return k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u(x_1, x_0, t_2, t_3);
}

fn k_strata_kernel_model_core_tenant_rule_lan_3dcb459a_k4cd7cc54__nm_init() -> Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> {
return Arc::new(Vec::<Tstrata_kernel_model_core_tenant_rule_language_Token>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3dcb459a_k4cd7cc54() -> Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_3dcb459a_k4cd7cc54, k_strata_kernel_model_core_tenant_rule_lan_3dcb459a_k4cd7cc54__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(mut a0: Arc<String>, mut a1: Tstrata_types_Value) -> Tstrata_types_EvalError {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
t_0 = __nm_cat(a0, &*{" does not apply to a "});
t_1 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a1);
t_2 = __nm_cat(t_0, &*{t_1});
return Tstrata_types_EvalError { f_0: t_2 };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_4eee708b(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_97668a25 {
let mut t_0: Big;
let mut t_1: u8;
let mut r_4: Tstd_Option_2ae9e396;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Tstrata_kernel_model_core_tenant_rule_language_Parser;
t_0 = __nm_bofu((((a0.f_0.len() as u64)) as u128));
t_1 = __nm_blt(a0.f_1.clone(), t_0);
if (t_1) != 0 {
let mut t_2: Big;
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Token;
t_2 = __nm_bofu((((a0.f_0.len() as u64)) as u128));
if (((__nm_blt(a0.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_2, a0.f_1.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.next", &*{"array: out of bounds"});
} else {
}
t_3 = a0.f_0[__nm_ix(((__nm_btos(a0.f_1.clone())) as u64))].clone();
r_4 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C1(t_3)) };
} else {
r_4 = __nm_cb0f03186d8901f17();
}
t_5 = Big::S(1i64);
t_6 = __nm_badd(a0.f_1, t_5);
t_7 = Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: a0.f_0, f_1: t_6 };
return Tstd_Tuple2_97668a25 { f_0: r_4, f_1: t_7 };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_54a29b73(mut a0: Arc<String>) -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Result_fe8fc072;
let mut r_20: Tstrata_types_Result_51e0da99;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_3dcb459a(a0.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fe8fc072::C0(__f0) => {
let mut v_1: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
let mut t_2: Big;
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Parser;
let mut t_4: Tstd_Tuple2_47d36745;
let mut r_18: Tstrata_types_Result_51e0da99;
v_1 = __f0;
t_2 = Big::S(0i64);
t_3 = Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: v_1, f_1: t_2 };
t_4 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_3);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_5: Tstrata_types_Expr;
let mut t_6: Tstd_Option_2ae9e396;
let mut r_13: Tstrata_types_Result_51e0da99;
v_5 = __f0;
t_6 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(t_4.f_1);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_13 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_5)) };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_7: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
v_7 = __f0;
t_8 = k_strata_kernel_debug_model_core_tenant_ru_eb124835(v_7);
t_9 = __nm_cat(__nm_tcd5b00ad18fbf70a(), &*{t_8});
t_10 = __nm_cat(t_9, &*{" after the expression in "});
t_11 = k_strata_kernel_debug_str_366768f8(a0);
t_12 = __nm_cat(t_10, &*{t_11});
r_13 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_18 = r_13;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
v_14 = __f0;
t_15 = __nm_cat(v_14, &*{" in "});
t_16 = k_strata_kernel_debug_str_366768f8(a0);
t_17 = __nm_cat(t_15, &*{t_16});
r_18 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_17)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_18;
}
__nm_Tstrata_types_Result_fe8fc072::C1(__f0) => {
let mut v_19: Arc<String>;
v_19 = __f0;
r_20 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_19)) };
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_5686ac61_u(mut a0: Arc<Vec<u32>>, mut a1: Big, mut a2: Big) -> Big {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop0");
let mut t_0: u8;
let mut r_19: Big;
t_0 = __nm_blt(a2.clone(), a1.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut t_2: u32;
let mut t_3: u8;
let mut t_4: Big;
let mut t_5: u32;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut t_9: Big;
let mut t_10: u32;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: u8;
let mut t_15: u8;
let mut r_18: Big;
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_1, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop0", &*{"array: out of bounds"});
} else {
}
t_2 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_3 = k_std_char_is_ascii_alnum_1395ebdd(t_2);
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_4, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop0", &*{"array: out of bounds"});
} else {
}
t_5 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_6 = k_std_char_code_b1b749bb(t_5);
t_7 = Big::S(95i64);
t_8 = __nm_beq(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_9, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop0", &*{"array: out of bounds"});
} else {
}
t_10 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_11 = k_std_char_code_b1b749bb(t_10);
t_12 = Big::S(36i64);
t_13 = __nm_beq(t_11, t_12);
t_14 = ((t_8) | (t_13));
t_15 = ((t_3) | (t_14));
if (t_15) != 0 {
let mut t_16: Big;
let mut t_17: Big;
let mut tcp_a0: Arc<Vec<u32>>;
let mut tcp_a1: Big;
let mut tcp_a2: Big;
t_16 = Big::S(1i64);
t_17 = __nm_badd(a2, t_16);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_17;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_18 = a2;
}
r_19 = r_18;
} else {
r_19 = a2;
}
return r_19;
}
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(mut a0: Tstrata_types_Shape, mut a1: Arc<Vec<Tstrata_types_Shape>>, mut a2: Arc<String>) -> Tstrata_types_Result_6525f067 {
let mut t_0: Tstrata_types_Shape;
let mut t_1: u8;
let mut t_2: u8;
let mut t_4: u64;
let mut t_5: u64;
let mut t_8: u8;
let mut r_13: Tstrata_types_Result_6525f067;
t_0 = __nm_cc01e2d1470e37137();
t_1 = k_strata_types_Shape_eq_003b5d33_u(a0.clone(), t_0);
t_2 = 0u8;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.expect");
let mut t_3: Tstrata_types_Shape;
let mut t_7: u8;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
t_7 = k_strata_types_Shape_eq_003b5d33_u(t_3, a0.clone());
t_2 = ((t_2) | (t_7));
t_4 = (t_4).wrapping_add(1u64);
}
t_8 = ((t_1) | (t_2));
if (t_8) != 0 {
r_13 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60();
} else {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_9 = __nm_cat(a2, &*{" does not accept a "});
t_10 = k_strata_kernel_debug_types_Shape_d236c0b5(a0);
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = __nm_cat(t_11, &*{" operand"});
r_13 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_12)) };
}
return r_13;
}

fn k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60, k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u(mut a0: Big, mut a1: Arc<Vec<u32>>, mut a2: Big, mut a3: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>) -> Tstrata_types_Result_fe8fc072 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
let mut t_0: u8;
let mut r_231: Tstrata_types_Result_fe8fc072;
t_0 = __nm_blt(a2.clone(), a0.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut x_2: u32;
let mut x_3: Big;
let mut t_4: u8;
let mut r_230: Tstrata_types_Result_fe8fc072;
let mut tcp_a0: Big;
let mut tcp_a1: Arc<Vec<u32>>;
let mut tcp_a2: Big;
let mut tcp_a3: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_1, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{"array: out of bounds"});
} else {
}
x_2 = a1[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
x_3 = k_std_char_code_b1b749bb(x_2);
t_4 = k_std_char_is_whitespace_b1bb973e(x_2);
if (t_4) != 0 {
let mut t_5: Big;
let mut t_6: Big;
t_5 = Big::S(1i64);
t_6 = __nm_badd(a2, t_5);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_6;
tcp_a3 = a3;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_7: u8;
let mut t_8: Big;
let mut t_9: u8;
let mut t_10: Big;
let mut t_11: u8;
let mut t_12: u8;
let mut t_13: u8;
let mut r_229: Tstrata_types_Result_fe8fc072;
t_7 = k_std_char_is_ascii_alpha_1e6d8fbc(x_2);
t_8 = Big::S(95i64);
t_9 = __nm_beq(x_3.clone(), t_8);
t_10 = Big::S(36i64);
t_11 = __nm_beq(x_3.clone(), t_10);
t_12 = ((t_9) | (t_11));
t_13 = ((t_7) | (t_12));
if (t_13) != 0 {
let mut t_14: Big;
let mut t_15: Big;
let mut x_16: Big;
let mut t_17: Arc<Vec<Big>>;
let mut t_18: Arc<String>;
let mut t_20: u64;
let mut t_21: u64;
let mut t_29: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_30: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_14 = Big::S(1i64);
t_15 = __nm_badd(a2.clone(), t_14);
x_16 = k_strata_kernel_model_core_tenant_rule_lan_5686ac61_u(a1.clone(), a0.clone(), t_15);
t_17 = k_std_array_range_b5e8a0dd_u(a2, x_16.clone());
t_18 = __nm_t3776096e9733584b();
t_20 = 0u64;
t_21 = (t_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
let mut t_19: Big;
let mut t_23: Arc<Vec<Big>>;
let mut t_24: Big;
let mut t_25: u32;
let mut t_26: Big;
let mut t_27: Arc<Vec<Big>>;
let mut t_28: Arc<String>;
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_17[__nm_ix(t_20)].clone();
t_23 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc();
t_24 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_24, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{"array: out of bounds"});
} else {
}
t_25 = a1[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
t_26 = k_std_char_code_b1b749bb(t_25);
t_27 = { let mut __t = t_23; let __v = t_26; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
t_28 = k_std_unicode_encode_7dd1ca56(t_27);
t_18 = __nm_cat(t_18, &*{t_28});
t_20 = (t_20).wrapping_add(1u64);
}
t_29 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(t_18)) };
t_30 = { let mut __t = a3; let __v = t_29; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = x_16;
tcp_a3 = t_30;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_31: u8;
let mut t_32: Big;
let mut t_33: u8;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: u8;
let mut r_41: u8;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: u8;
let mut r_50: Tstd_Option_2ae9e396;
let mut t_51: u8;
let mut t_52: u8;
let mut t_53: u8;
let mut t_54: u8;
let mut t_55: u8;
let mut r_228: Tstrata_types_Result_fe8fc072;
t_31 = k_std_char_is_ascii_digit_17c11b4a(x_2);
t_32 = Big::S(45i64);
t_33 = __nm_beq(x_3.clone(), t_32);
t_34 = Big::S(1i64);
t_35 = __nm_badd(a2.clone(), t_34);
t_36 = __nm_blt(t_35, a0.clone());
if (t_36) != 0 {
r_41 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o0(a2.clone(), a1.clone());
} else {
r_41 = 0u8;
}
t_42 = Big::S(0i64);
t_43 = __nm_bofu((((a3.len() as u64)) as u128));
t_44 = __nm_blt(t_42, t_43);
if (t_44) != 0 {
r_50 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o1(a3.clone());
} else {
r_50 = __nm_cb0f03186d8901f17();
}
t_51 = k_strata_kernel_model_core_tenant_rule_lan_34350459(r_50);
t_52 = ((t_51) ^ (1u8));
t_53 = ((r_41) & (t_52));
t_54 = ((t_33) & (t_53));
t_55 = ((t_31) | (t_54));
if (t_55) != 0 {
let mut t_56: Big;
let mut t_57: Big;
let mut x_58: Big;
let mut t_59: Arc<Vec<Big>>;
let mut t_60: Arc<String>;
let mut t_62: u64;
let mut t_63: u64;
let mut x_71: Arc<String>;
let mut t_72: Big;
let mut t_73: u8;
let mut r_75: Big;
let mut t_76: Arc<Vec<Big>>;
let mut t_77: Big;
let mut t_78: Big;
let mut t_80: u64;
let mut t_81: u64;
let mut x_90: Big;
let mut t_91: Big;
let mut t_92: u8;
let mut r_93: Big;
let mut x_94: Big;
let mut t_95: Big;
let mut t_96: u8;
let mut t_97: Big;
let mut t_98: u8;
let mut t_99: u8;
let mut r_104: Tstrata_types_Result_fe8fc072;
t_56 = Big::S(1i64);
t_57 = __nm_badd(a2.clone(), t_56);
x_58 = k_strata_kernel_model_core_tenant_rule_lan_aa42b699_u(a1.clone(), a0.clone(), t_57);
t_59 = k_std_array_range_b5e8a0dd_u(a2.clone(), x_58.clone());
t_60 = __nm_t3776096e9733584b();
t_62 = 0u64;
t_63 = (t_59.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
let mut t_61: Big;
let mut t_65: Arc<Vec<Big>>;
let mut t_66: Big;
let mut t_67: u32;
let mut t_68: Big;
let mut t_69: Arc<Vec<Big>>;
let mut t_70: Arc<String>;
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = t_59[__nm_ix(t_62)].clone();
t_65 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc();
t_66 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_61.clone(), Big::S(0i64))) | (__nm_ble(t_66, t_61.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{"array: out of bounds"});
} else {
}
t_67 = a1[__nm_ix(((__nm_btos(t_61)) as u64))].clone();
t_68 = k_std_char_code_b1b749bb(t_67);
t_69 = { let mut __t = t_65; let __v = t_68; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
t_70 = k_std_unicode_encode_7dd1ca56(t_69);
t_60 = __nm_cat(t_60, &*{t_70});
t_62 = (t_62).wrapping_add(1u64);
}
x_71 = t_60;
t_72 = Big::S(45i64);
t_73 = __nm_beq(x_3.clone(), t_72);
if (t_73) != 0 {
let mut t_74: Big;
t_74 = Big::S(1i64);
r_75 = __nm_badd(a2, t_74);
} else {
r_75 = a2;
}
t_76 = k_std_array_range_b5e8a0dd_u(r_75, x_58.clone());
t_77 = Big::S(0i64);
t_78 = t_77;
t_80 = 0u64;
t_81 = (t_76.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
let mut t_79: Big;
let mut t_83: Big;
let mut t_84: Big;
let mut t_85: Big;
let mut t_86: u32;
let mut t_87: Big;
let mut t_88: Big;
let mut t_89: Big;
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = t_76[__nm_ix(t_80)].clone();
t_83 = Big::S(10i64);
t_84 = __nm_bmul(t_78, t_83);
t_85 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_79.clone(), Big::S(0i64))) | (__nm_ble(t_85, t_79.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{"array: out of bounds"});
} else {
}
t_86 = a1[__nm_ix(((__nm_btos(t_79)) as u64))].clone();
t_87 = k_std_char_code_b1b749bb(t_86);
t_88 = Big::S(48i64);
t_89 = __nm_bsub(t_87, t_88);
t_78 = __nm_badd(t_84, t_89);
t_80 = (t_80).wrapping_add(1u64);
}
x_90 = t_78;
t_91 = Big::S(45i64);
t_92 = __nm_beq(x_3, t_91);
if (t_92) != 0 {
r_93 = __nm_bneg(x_90);
} else {
r_93 = x_90;
}
x_94 = r_93;
t_95 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4699560f();
t_96 = __nm_ble(t_95, x_94.clone());
t_97 = Big::S(9223372036854775807i64);
t_98 = __nm_ble(x_94.clone(), t_97);
t_99 = ((t_96) & (t_98));
if (t_99) != 0 {
let mut t_100: i64;
let mut t_101: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_102: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
if (((__nm_blt(x_94.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_94.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{"i64 out of range"});
} else {
}
t_100 = ((__nm_btos(x_94)) as i64);
t_101 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(t_100)) };
t_102 = { let mut __t = a3; let __v = t_101; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = x_58;
tcp_a3 = t_102;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_103: Arc<String>;
t_103 = __nm_cat(__nm_tfd9f6e5e83b957eb(), &*{x_71});
r_104 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C1(t_103)) };
}
r_228 = r_104;
} else {
let mut t_105: Big;
let mut t_106: u8;
let mut r_227: Tstrata_types_Result_fe8fc072;
t_105 = Big::S(39i64);
t_106 = __nm_beq(x_3, t_105);
if (t_106) != 0 {
let mut t_107: Big;
let mut t_108: Big;
let mut t_109: Tstrata_types_Result_30827ff8;
let mut r_116: Tstrata_types_Result_fe8fc072;
t_107 = Big::S(1i64);
t_108 = __nm_badd(a2, t_107);
t_109 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u(a1.clone(), a0.clone(), t_108, __nm_t3776096e9733584b());
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_30827ff8::C0(__f0) => {
let mut v_110: Tstd_Tuple2_95bd9b77;
let mut t_111: Big;
let mut t_112: Big;
let mut t_113: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_114: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
v_110 = __f0;
t_111 = Big::S(1i64);
t_112 = __nm_badd(v_110.f_0, t_111);
t_113 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(v_110.f_1)) };
t_114 = { let mut __t = a3; let __v = t_113; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_112;
tcp_a3 = t_114;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Result_30827ff8::C1(__f0) => {
let mut v_115: Arc<String>;
v_115 = __f0;
r_116 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C1(v_115)) };
}
_ => {
__nm_trap();
}
}
}
r_227 = r_116;
} else {
let mut t_117: Big;
let mut t_118: Big;
let mut t_119: u8;
let mut r_121: Big;
let mut t_122: Arc<Vec<Big>>;
let mut t_123: Arc<String>;
let mut t_125: u64;
let mut t_126: u64;
let mut x_134: Arc<String>;
let mut t_135: u8;
let mut r_226: Tstrata_types_Result_fe8fc072;
t_117 = Big::S(2i64);
t_118 = __nm_badd(a2.clone(), t_117);
t_119 = __nm_blt(t_118, a0.clone());
if (t_119) != 0 {
let mut t_120: Big;
t_120 = Big::S(2i64);
r_121 = __nm_badd(a2.clone(), t_120);
} else {
r_121 = a0.clone();
}
t_122 = k_std_array_range_b5e8a0dd_u(a2.clone(), r_121);
t_123 = __nm_t3776096e9733584b();
t_125 = 0u64;
t_126 = (t_122.len() as u64);
'l_L_127: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
let mut t_124: Big;
let mut t_128: Arc<Vec<Big>>;
let mut t_129: Big;
let mut t_130: u32;
let mut t_131: Big;
let mut t_132: Arc<Vec<Big>>;
let mut t_133: Arc<String>;
if ((((t_125) >= (t_126)) as u8)) != 0 {
break 'l_L_127;
} else {
}
t_124 = t_122[__nm_ix(t_125)].clone();
t_128 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc();
t_129 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_124.clone(), Big::S(0i64))) | (__nm_ble(t_129, t_124.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{"array: out of bounds"});
} else {
}
t_130 = a1[__nm_ix(((__nm_btos(t_124)) as u64))].clone();
t_131 = k_std_char_code_b1b749bb(t_130);
t_132 = { let mut __t = t_128; let __v = t_131; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
t_133 = k_std_unicode_encode_7dd1ca56(t_132);
t_123 = __nm_cat(t_123, &*{t_133});
t_125 = (t_125).wrapping_add(1u64);
}
x_134 = t_123;
t_135 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_t96e15df6c9abf5b2());
if (t_135) != 0 {
let mut t_136: Big;
let mut t_137: Big;
let mut t_138: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_139: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_136 = Big::S(2i64);
t_137 = __nm_badd(a2, t_136);
t_138 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kad21edd6();
t_139 = { let mut __t = a3; let __v = t_138; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_137;
tcp_a3 = t_139;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_140: u8;
let mut r_225: Tstrata_types_Result_fe8fc072;
t_140 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_te0d3970848af2c8f());
if (t_140) != 0 {
let mut t_141: Big;
let mut t_142: Big;
let mut t_143: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_144: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_141 = Big::S(2i64);
t_142 = __nm_badd(a2, t_141);
t_143 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1343f97c();
t_144 = { let mut __t = a3; let __v = t_143; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_142;
tcp_a3 = t_144;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_145: u8;
let mut r_224: Tstrata_types_Result_fe8fc072;
t_145 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_t05cc837e9fc34708());
if (t_145) != 0 {
let mut t_146: Big;
let mut t_147: Big;
let mut t_148: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_149: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_146 = Big::S(2i64);
t_147 = __nm_badd(a2, t_146);
t_148 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb5e57070();
t_149 = { let mut __t = a3; let __v = t_148; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_147;
tcp_a3 = t_149;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_150: u8;
let mut r_223: Tstrata_types_Result_fe8fc072;
t_150 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_t685ef9a1d43ac480());
if (t_150) != 0 {
let mut t_151: Big;
let mut t_152: Big;
let mut t_153: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_154: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_151 = Big::S(2i64);
t_152 = __nm_badd(a2, t_151);
t_153 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kcddaf27a();
t_154 = { let mut __t = a3; let __v = t_153; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_152;
tcp_a3 = t_154;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_155: u8;
let mut r_222: Tstrata_types_Result_fe8fc072;
t_155 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_tdba3d76f3f80c081());
if (t_155) != 0 {
let mut t_156: Big;
let mut t_157: Big;
let mut t_158: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_159: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_156 = Big::S(1i64);
t_157 = __nm_badd(a2, t_156);
t_158 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k73fa2007();
t_159 = { let mut __t = a3; let __v = t_158; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_157;
tcp_a3 = t_159;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_160: u8;
let mut r_221: Tstrata_types_Result_fe8fc072;
t_160 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_te9f83fe3f6e96991());
if (t_160) != 0 {
let mut t_161: Big;
let mut t_162: Big;
let mut t_163: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_164: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_161 = Big::S(1i64);
t_162 = __nm_badd(a2, t_161);
t_163 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc7992ee8();
t_164 = { let mut __t = a3; let __v = t_163; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_162;
tcp_a3 = t_164;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_165: u8;
let mut r_220: Tstrata_types_Result_fe8fc072;
t_165 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_tbeebe9748c706a7f());
if (t_165) != 0 {
let mut t_166: Big;
let mut t_167: Big;
let mut t_168: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_169: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_166 = Big::S(1i64);
t_167 = __nm_badd(a2, t_166);
t_168 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k44e32010();
t_169 = { let mut __t = a3; let __v = t_168; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_167;
tcp_a3 = t_169;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_170: u8;
let mut r_219: Tstrata_types_Result_fe8fc072;
t_170 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_t3b8cd80840d11ba8());
if (t_170) != 0 {
let mut t_171: Big;
let mut t_172: Big;
let mut t_173: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_174: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_171 = Big::S(1i64);
t_172 = __nm_badd(a2, t_171);
t_173 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kd2d56434();
t_174 = { let mut __t = a3; let __v = t_173; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_172;
tcp_a3 = t_174;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_175: u8;
let mut r_218: Tstrata_types_Result_fe8fc072;
t_175 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_tb9da67b8d20cad93());
if (t_175) != 0 {
let mut t_176: Big;
let mut t_177: Big;
let mut t_178: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_179: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_176 = Big::S(1i64);
t_177 = __nm_badd(a2, t_176);
t_178 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k34339f08();
t_179 = { let mut __t = a3; let __v = t_178; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_177;
tcp_a3 = t_179;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_180: u8;
let mut r_217: Tstrata_types_Result_fe8fc072;
t_180 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_t945abf4c7178574f());
if (t_180) != 0 {
let mut t_181: Big;
let mut t_182: Big;
let mut t_183: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_184: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_181 = Big::S(1i64);
t_182 = __nm_badd(a2, t_181);
t_183 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0e2d6b57();
t_184 = { let mut __t = a3; let __v = t_183; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_182;
tcp_a3 = t_184;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_185: u8;
let mut r_216: Tstrata_types_Result_fe8fc072;
t_185 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_tb4f9541a15355ccd());
if (t_185) != 0 {
let mut t_186: Big;
let mut t_187: Big;
let mut t_188: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_189: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_186 = Big::S(1i64);
t_187 = __nm_badd(a2, t_186);
t_188 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc24aa311();
t_189 = { let mut __t = a3; let __v = t_188; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_187;
tcp_a3 = t_189;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_190: u8;
let mut r_215: Tstrata_types_Result_fe8fc072;
t_190 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_t1cbe2c3134e0ac8e());
if (t_190) != 0 {
let mut t_191: Big;
let mut t_192: Big;
let mut t_193: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_194: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_191 = Big::S(1i64);
t_192 = __nm_badd(a2, t_191);
t_193 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k38f6c5b0();
t_194 = { let mut __t = a3; let __v = t_193; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_192;
tcp_a3 = t_194;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_195: u8;
let mut r_214: Tstrata_types_Result_fe8fc072;
t_195 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_tb6de26b1bbd9d889());
if (t_195) != 0 {
let mut t_196: Big;
let mut t_197: Big;
let mut t_198: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_199: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_196 = Big::S(1i64);
t_197 = __nm_badd(a2, t_196);
t_198 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke190c19d();
t_199 = { let mut __t = a3; let __v = t_198; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_197;
tcp_a3 = t_199;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_200: u8;
let mut r_213: Tstrata_types_Result_fe8fc072;
t_200 = k_std_str_starts_with_27c40306_u(x_134.clone(), __nm_tfefbd9946477318f());
if (t_200) != 0 {
let mut t_201: Big;
let mut t_202: Big;
let mut t_203: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_204: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_201 = Big::S(1i64);
t_202 = __nm_badd(a2, t_201);
t_203 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0cb3817c();
t_204 = { let mut __t = a3; let __v = t_203; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_202;
tcp_a3 = t_204;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_205: u8;
let mut r_212: Tstrata_types_Result_fe8fc072;
t_205 = k_std_str_starts_with_27c40306_u(x_134, __nm_t3a586aaa070548f1());
if (t_205) != 0 {
let mut t_206: Big;
let mut t_207: Big;
let mut t_208: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_209: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_206 = Big::S(1i64);
t_207 = __nm_badd(a2, t_206);
t_208 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k50acb3b9();
t_209 = { let mut __t = a3; let __v = t_208; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_207;
tcp_a3 = t_209;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
r_212 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o2(x_2);
}
r_213 = r_212;
}
r_214 = r_213;
}
r_215 = r_214;
}
r_216 = r_215;
}
r_217 = r_216;
}
r_218 = r_217;
}
r_219 = r_218;
}
r_220 = r_219;
}
r_221 = r_220;
}
r_222 = r_221;
}
r_223 = r_222;
}
r_224 = r_223;
}
r_225 = r_224;
}
r_226 = r_225;
}
r_227 = r_226;
}
r_228 = r_227;
}
r_229 = r_228;
}
r_230 = r_229;
}
r_231 = r_230;
} else {
r_231 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C0(a3)) };
}
return r_231;
}
}

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0cb3817c__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_tfefbd9946477318f())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0cb3817c() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0cb3817c, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0cb3817c__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0e2d6b57__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_t945abf4c7178574f())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0e2d6b57() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0e2d6b57, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0e2d6b57__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1343f97c__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_te0d3970848af2c8f())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1343f97c() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1343f97c, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1343f97c__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k34339f08__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_tb9da67b8d20cad93())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k34339f08() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k34339f08, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k34339f08__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k38f6c5b0__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_t1cbe2c3134e0ac8e())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k38f6c5b0() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k38f6c5b0, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k38f6c5b0__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k44e32010__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_tbeebe9748c706a7f())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k44e32010() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k44e32010, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k44e32010__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4699560f__nm_init() -> Big {
let mut t_0: Big;
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4699560f() -> Big { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4699560f, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4699560f__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k50acb3b9__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_t3a586aaa070548f1())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k50acb3b9() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k50acb3b9, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k50acb3b9__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k73fa2007__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_tdba3d76f3f80c081())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k73fa2007() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k73fa2007, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k73fa2007__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kad21edd6__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_t96e15df6c9abf5b2())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kad21edd6() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kad21edd6, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kad21edd6__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb5e57070__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_t05cc837e9fc34708())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb5e57070() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb5e57070, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb5e57070__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc24aa311__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_tb4f9541a15355ccd())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc24aa311() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc24aa311, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc24aa311__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc7992ee8__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_te9f83fe3f6e96991())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc7992ee8() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc7992ee8, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc7992ee8__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kcddaf27a__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_t685ef9a1d43ac480())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kcddaf27a() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kcddaf27a, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kcddaf27a__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kd2d56434__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_t3b8cd80840d11ba8())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kd2d56434() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kd2d56434, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kd2d56434__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke190c19d__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__nm_tb6de26b1bbd9d889())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke190c19d() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke190c19d, k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke190c19d__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o0(mut a2: Big, mut a1: Arc<Vec<u32>>) -> u8 {
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: u32;
let mut r_41: u8;
t_37 = Big::S(1i64);
t_38 = __nm_badd(a2, t_37);
t_39 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_38.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{"array: out of bounds"});
} else {
}
t_40 = {a1}[__nm_ix(((__nm_btos(t_38)) as u64))].clone();
r_41 = k_std_char_is_ascii_digit_17c11b4a(t_40);
return r_41;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o1(mut a3: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>) -> Tstd_Option_2ae9e396 {
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut r_50: Tstd_Option_2ae9e396;
t_45 = __nm_bofu((((a3.len() as u64)) as u128));
t_46 = Big::S(1i64);
t_47 = __nm_bsub(t_45, t_46);
t_48 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_47.clone(), Big::S(0i64))) | (__nm_ble(t_48, t_47.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{"array: out of bounds"});
} else {
}
t_49 = {a3}[__nm_ix(((__nm_btos(t_47)) as u64))].clone();
r_50 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C1(t_49)) };
return r_50;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o2(mut x_2: u32) -> Tstrata_types_Result_fe8fc072 {
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut r_212: Tstrata_types_Result_fe8fc072;
t_210 = k_strata_kernel_debug_char_094ea685(x_2);
t_211 = __nm_cat(__nm_tc9fd31b056361b36(), &*{t_210});
r_212 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C1(t_211)) };
return r_212;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(mut a0: Tstd_Option_59b01493, mut a1: Tstrata_types_Scope, mut a2: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut r_11: Tstrata_types_Result_862bda5f;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59b01493::C0 => {
r_11 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae();
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
let mut v_0: Tstrata_kernel_model_core_tenant_rule_language_Record;
let mut t_1: Tstd_Option_4876a7a4;
let mut r_10: Tstrata_types_Result_862bda5f;
v_0 = __f0;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(a1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4876a7a4::C0 => {
let mut x_2: Tstrata_types_Result_fb6d630f;
let mut r_7: Tstrata_types_Result_862bda5f;
x_2 = (&*(v_0.f_1))(a2.clone());
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_3: Tstrata_types_Value;
v_3 = __f0;
r_7 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_3)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut t_5: Arc<String>;
let mut t_6: Tstrata_types_EvalError;
t_5 = __nm_cat(__nm_t0ab7e99f85fffc71(), &*{a2});
t_6 = Tstrata_types_EvalError { f_0: t_5 };
r_7 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_6)) };
}
_ => {
__nm_trap();
}
}
}
r_10 = r_7;
}
__nm_Tstd_Option_4876a7a4::C1(__f0) => {
let mut t_9: Tstrata_types_Value;
t_9 = (&*(v_0.f_0))(a2);
r_10 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_9)) };
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae, k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_61f41e30(mut a0: u32) -> u8 {
return k_std_char_is_emoji_presentation_6175cdbc(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser, mut a1: Arc<String>) -> Tstd_Tuple2_ba8de39a {
let mut x_0: Tstd_Option_2ae9e396;
let mut r_12: Tstd_Tuple2_ba8de39a;
x_0 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(a0.clone());
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_12 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_1: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut r_11: Tstd_Tuple2_ba8de39a;
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: u8;
let mut r_10: Tstd_Tuple2_ba8de39a;
v_5 = __f0;
t_6 = __nm_seq(&*{v_5}, &*{a1});
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_kernel_model_core_tenant_rule_language_Parser;
t_7 = Big::S(1i64);
t_8 = __nm_badd(a0.f_1, t_7);
t_9 = Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: a0.f_0, f_1: t_8 };
r_10 = Tstd_Tuple2_ba8de39a { f_0: 1u8, f_1: t_9 };
} else {
r_10 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
r_11 = r_10;
}
_ => {
r_11 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
}
}
r_12 = r_11;
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_9bdd9158 {
let mut x_0: Tstd_Tuple2_39acfd07;
let mut r_34: Tstd_Tuple2_9bdd9158;
x_0 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(a0, __nm_t945abf4c7178574f());
{ let __nm_s = x_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut x_2: Tstd_Tuple2_97668a25;
let mut r_31: Tstd_Tuple2_9bdd9158;
x_2 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b(x_0.f_1);
{ let __nm_s = x_2.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
let mut t_3: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Tstrata_types_Result_4dad7280;
t_3 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_4 = k_strata_kernel_debug_option_ebf99868_u(t_3, x_2.f_0);
t_5 = __nm_cat(__nm_t8f06b0a6aa62807b(), &*{t_4});
t_6 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(t_5)) };
r_31 = Tstd_Tuple2_9bdd9158 { f_0: t_6, f_1: x_2.f_1 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_7: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut r_30: Tstd_Tuple2_9bdd9158;
v_7 = __f0.clone();
{ let __nm_s = v_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
let mut v_13: i64;
let mut x_14: Tstd_Tuple2_39acfd07;
let mut r_19: Tstd_Tuple2_9bdd9158;
v_13 = __f0;
x_14 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(x_2.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = x_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_16: Tstrata_types_Result_4dad7280;
t_16 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C0(v_13)) };
r_19 = Tstd_Tuple2_9bdd9158 { f_0: t_16, f_1: x_14.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_17: Arc<String>;
let mut t_18: Tstrata_types_Result_4dad7280;
v_17 = __f0;
t_18 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(v_17)) };
r_19 = Tstd_Tuple2_9bdd9158 { f_0: t_18, f_1: x_14.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_19;
}
_ => {
let mut t_9: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_types_Result_4dad7280;
t_9 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_ebf99868_u(t_9, x_2.f_0);
t_11 = __nm_cat(__nm_t8f06b0a6aa62807b(), &*{t_10});
t_12 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(t_11)) };
r_30 = Tstd_Tuple2_9bdd9158 { f_0: t_12, f_1: x_2.f_1 };
}
}
}
r_31 = r_30;
}
_ => {
__nm_trap();
}
}
}
r_34 = r_31;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Tstrata_types_Result_4dad7280;
v_32 = __f0;
t_33 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(v_32)) };
r_34 = Tstd_Tuple2_9bdd9158 { f_0: t_33, f_1: x_0.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser, mut a1: Arc<String>) -> Tstd_Tuple2_39acfd07 {
let mut x_0: Tstd_Tuple2_ba8de39a;
let mut r_10: Tstd_Tuple2_39acfd07;
x_0 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a0, a1.clone());
if (x_0.f_0) != 0 {
let mut t_1: Tstrata_types_Result_6525f067;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d();
r_10 = Tstd_Tuple2_39acfd07 { f_0: t_1, f_1: x_0.f_1 };
} else {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_6: Tstd_Option_2ae9e396;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Tstrata_types_Result_6525f067;
t_2 = k_strata_kernel_debug_str_366768f8(a1);
t_3 = __nm_cat(__nm_t98cfe54bf85303f8(), &*{t_2});
t_4 = __nm_cat(t_3, &*{", found "});
t_5 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_6 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(x_0.f_1.clone());
t_7 = k_strata_kernel_debug_option_ebf99868_u(t_5, t_6);
t_8 = __nm_cat(t_4, &*{t_7});
t_9 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_8)) };
r_10 = Tstd_Tuple2_39acfd07 { f_0: t_9, f_1: x_0.f_1 };
}
return r_10;
}

fn k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d, k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_78636de6(mut a0: Tstrata_types_Value) -> Tstrata_types_Shape {
let mut r_6: Tstrata_types_Shape;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = __nm_cc01e2d1470e37137();
}
__nm_Tstrata_types_Value::C1(__f0) => {
r_6 = __nm_ca9fda66cd665eaa2();
}
__nm_Tstrata_types_Value::C2(__f0) => {
r_6 = __nm_c3c38e3731f53ecd3();
}
__nm_Tstrata_types_Value::C3(__f0) => {
r_6 = __nm_c0d1130738e181488();
}
__nm_Tstrata_types_Value::C4(__f0) => {
r_6 = __nm_ca4031d6280991d54();
}
__nm_Tstrata_types_Value::C5(__f0) => {
r_6 = __nm_c849d5159edbca3dc();
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_6 = __nm_c36c1606ce0a834a8();
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
let mut r_1109: Tstrata_types_Result_862bda5f;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
v_0 = __f0;
r_1109 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_0)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_1: Tstrata_types_Scope;
let mut v_2: Arc<String>;
let mut t_3: Tstd_Option_59b01493;
v_1 = __f0;
v_2 = __f1;
t_3 = (&*(a1.f_0))(v_1.clone());
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(t_3, v_1, v_2);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_4: Tstrata_types_Scope;
let mut v_5: Arc<String>;
let mut v_6: Arc<String>;
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o0(a1, v_4, v_5, v_6);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_36: Arc<String>;
let mut t_37: Tstd_Option_c822ccc5;
let mut r_39: Tstrata_types_Result_862bda5f;
v_36 = __f0;
t_37 = (&*(a1.f_3))(v_36);
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_39 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_38: Tstrata_types_Value;
v_38 = __f0;
r_39 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_38)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_39;
}
__nm_Tstrata_types_Expr::C4 => {
let mut t_40: i64;
let mut t_41: Tstrata_types_Value;
t_40 = (&*(a1.f_4))(0u8);
t_41 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_40)) };
r_1109 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_41)) };
}
__nm_Tstrata_types_Expr::C5 => {
let mut t_42: Tstd_Option_ac72a09a;
let mut r_45: Tstrata_types_Result_862bda5f;
t_42 = (&*(a1.f_5))(0u8);
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_45 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_43: Arc<String>;
let mut t_44: Tstrata_types_Value;
v_43 = __f0;
t_44 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_43)) };
r_45 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_44)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_45;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_46: Tstrata_types_RoleId;
let mut t_47: u8;
let mut t_48: Tstrata_types_Value;
v_46 = __f0;
t_47 = (&*(a1.f_6))(v_46.f_0);
t_48 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_47)) };
r_1109 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_48)) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_49: Tstrata_types_Expr;
v_49 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o1(v_49, a1);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_68: Arc<Vec<Tstrata_types_Expr>>;
let mut t_71: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>;
let mut t_72: Arc<Vec<Tstrata_types_Result_862bda5f>>;
let mut t_73: u64;
let mut t_74: u64;
v_68 = __f0;
t_71 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_862bda5f { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_69(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>) };
t_72 = Arc::new(Vec::<Tstrata_types_Result_862bda5f>::new());
t_73 = 0u64;
t_74 = (v_68.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
{ let __v = (&*(t_71.clone()))(v_68[__nm_ix(t_73)].clone()); __nm_push("strata.kernel.model_core.tenant_rule_language.eval", &mut t_72, __v); }
t_73 = (t_73).wrapping_add(1u64);
}
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u(t_72, 0u8, __nm_t5260650a9abd9bde());
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_76: Arc<Vec<Tstrata_types_Expr>>;
let mut t_79: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>;
let mut t_80: Arc<Vec<Tstrata_types_Result_862bda5f>>;
let mut t_81: u64;
let mut t_82: u64;
v_76 = __f0;
t_79 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_862bda5f { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_77(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>) };
t_80 = Arc::new(Vec::<Tstrata_types_Result_862bda5f>::new());
t_81 = 0u64;
t_82 = (v_76.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
{ let __v = (&*(t_79.clone()))(v_76[__nm_ix(t_81)].clone()); __nm_push("strata.kernel.model_core.tenant_rule_language.eval", &mut t_80, __v); }
t_81 = (t_81).wrapping_add(1u64);
}
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u(t_80, 1u8, __nm_t7067a6eec88c27b9());
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_84: Tstrata_types_CmpOp;
let mut v_85: Tstrata_types_Expr;
let mut v_86: Tstrata_types_Expr;
v_84 = __f0;
v_85 = __f1;
v_86 = __f2;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o2(v_84, v_85, a1, v_86);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_148: Tstrata_types_Expr;
let mut v_149: Tstrata_types_Expr;
v_148 = __f0;
v_149 = __f1;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o3(v_148, a1, v_149);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_193: Tstrata_types_Expr;
let mut t_194: Tstrata_types_Result_862bda5f;
let mut r_205: Tstrata_types_Result_862bda5f;
v_193 = __f0;
t_194 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_193, a1);
{ let __nm_s = t_194;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_195: Tstrata_types_Value;
let mut r_202: u8;
let mut t_203: Tstrata_types_Value;
v_195 = __f0;
{ let __nm_s = v_195;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_202 = 1u8;
}
_ => {
r_202 = 0u8;
}
}
}
t_203 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(r_202)) };
r_205 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_203)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_204: Tstrata_types_EvalError;
v_204 = __f0;
r_205 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_204)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_205;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_206: Tstrata_types_Expr;
v_206 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o4(v_206, a1);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_229: Tstrata_types_Expr;
v_229 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o5(v_229, a1);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_248: Tstrata_types_Expr;
let mut v_249: Tstrata_types_Expr;
v_248 = __f0;
v_249 = __f1;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o6(v_248, a1, v_249);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_306: Tstrata_types_Expr;
let mut v_307: Tstrata_types_Expr;
v_306 = __f0;
v_307 = __f1;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o7(v_306, a1, v_307);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_358: Tstrata_types_Expr;
v_358 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o8(v_358, a1);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_377: Tstrata_types_Expr;
v_377 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o9(v_377, a1);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_396: Tstrata_types_Expr;
v_396 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o10(v_396, a1);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_415: Tstrata_types_Expr;
let mut v_416: Tstrata_types_Expr;
let mut v_417: Tstrata_types_Expr;
let mut v_418: Tstrata_types_Expr;
v_415 = __f0;
v_416 = __f1;
v_417 = __f2;
v_418 = __f3;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o11(v_415, a1, v_416, v_417, v_418);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_485: Tstrata_types_Expr;
let mut v_486: Tstrata_types_Expr;
let mut v_487: Tstrata_types_Expr;
let mut t_488: Tstrata_types_Result_862bda5f;
let mut r_504: Tstrata_types_Result_862bda5f;
v_485 = __f0;
v_486 = __f1;
v_487 = __f2;
t_488 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_485, a1.clone());
{ let __nm_s = t_488;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_489: Tstrata_types_Value;
let mut r_502: Tstrata_types_Result_862bda5f;
let mut tcp_a0: Tstrata_types_Expr;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Env;
v_489 = __f0;
{ let __nm_s = v_489.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
tcp_a0 = v_487;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_490: u8;
let mut r_491: Tstrata_types_Result_862bda5f;
v_490 = __f0.clone();
if (v_490) != 0 {
tcp_a0 = v_486;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
tcp_a0 = v_487;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
r_502 = r_491;
}
_ => {
let mut t_493: Tstrata_types_EvalError;
t_493 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t4ead36615eb69424(), v_489);
r_502 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_493)) };
}
}
}
r_504 = r_502;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_503: Tstrata_types_EvalError;
v_503 = __f0;
r_504 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_503)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_504;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_505: Tstrata_types_ArithOp;
let mut v_506: Tstrata_types_Expr;
let mut v_507: Tstrata_types_Expr;
v_505 = __f0;
v_506 = __f1;
v_507 = __f2;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o12(v_505, v_506, a1, v_507);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_822: Tstrata_types_Expr;
let mut v_823: Tstrata_types_Expr;
v_822 = __f0;
v_823 = __f1;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o16(v_822, a1, v_823);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_901: Tstrata_types_DurationUnit;
let mut v_902: Tstrata_types_Expr;
v_901 = __f0;
v_902 = __f1;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o17(v_901, v_902, a1);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_1027: Tstrata_types_Expr;
let mut v_1028: Tstrata_types_Expr;
v_1027 = __f0;
v_1028 = __f1;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o21(v_1027, a1, v_1028);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_1084: Tstrata_types_Expr;
v_1084 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o22(v_1084, a1);
}
_ => {
__nm_trap();
}
}
}
return r_1109;
}
}

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee__nm_init() -> Big {
let mut t_0: Big;
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee() -> Big { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee, k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd, k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_EvalError;
t_0 = Tstrata_types_EvalError { f_0: __nm_t835ee9e2a8ddc9b9() };
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f, k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_107(mut a0: Tstd_Ordering) -> u8 {
let mut r_108: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_108 = 1u8;
}
_ => {
r_108 = 0u8;
}
}
}
return r_108;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_118(mut a0: Tstd_Ordering) -> u8 {
let mut r_119: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_119 = 0u8;
}
_ => {
r_119 = 1u8;
}
}
}
return r_119;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_129(mut a0: Tstd_Ordering) -> u8 {
let mut r_130: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_130 = 1u8;
}
_ => {
r_130 = 0u8;
}
}
}
return r_130;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_140(mut a0: Tstd_Ordering) -> u8 {
let mut r_141: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_141 = 0u8;
}
_ => {
r_141 = 1u8;
}
}
}
return r_141;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_69(mut cp_70: Tstrata_kernel_model_core_tenant_rule_language_Env, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, cp_70);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_77(mut cp_78: Tstrata_kernel_model_core_tenant_rule_language_Env, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, cp_78);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o0(mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_4: Tstrata_types_Scope, mut v_5: Arc<String>, mut v_6: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut t_7: Tstd_Option_59b01493;
let mut r_35: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_7 = (&*(a1.f_0))(v_4.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59b01493::C0 => {
r_35 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
let mut v_8: Tstrata_kernel_model_core_tenant_rule_language_Record;
let mut t_9: Tstrata_types_Result_fb6d630f;
let mut r_34: Tstrata_types_Result_862bda5f;
v_8 = __f0;
t_9 = (&*(v_8.f_1))(v_5.clone());
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_10: Tstrata_types_Value;
let mut r_31: Tstrata_types_Result_862bda5f;
v_10 = __f0;
{ let __nm_s = v_10.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_31 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_19: Tstrata_types_RecordId;
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>;
let mut t_21: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>;
let mut t_22: Tstrata_types_Result_7ece02a5;
let mut r_28: Tstrata_types_Result_862bda5f;
v_19 = __f0.clone();
t_20 = (&*(a1.f_1))(v_4.clone());
t_21 = (&*(t_20))(v_5);
t_22 = (&*(t_21))(v_19);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7ece02a5::C0(__f0) => {
let mut v_23: Tstd_Option_59b01493;
let mut r_26: Tstrata_types_Result_862bda5f;
v_23 = __f0;
{ let __nm_s = v_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59b01493::C0 => {
r_26 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
let mut v_24: Tstrata_kernel_model_core_tenant_rule_language_Record;
let mut t_25: Tstd_Option_59b01493;
v_24 = __f0;
t_25 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(v_24)) };
r_26 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(t_25, v_4, v_6);
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_7ece02a5::C1(__f0) => {
let mut v_27: Tstrata_types_EvalError;
v_27 = __f0;
r_28 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_28;
}
_ => {
let mut t_12: Tstrata_types_EvalError;
t_12 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t5cb79b34cf139381(), v_10);
r_31 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_12)) };
}
}
}
r_34 = r_31;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Tstrata_types_EvalError;
v_32 = __f0;
t_33 = Tstrata_types_EvalError { f_0: v_32 };
r_34 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_33)) };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_34;
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_35;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o1(mut v_49: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_50: Tstrata_types_Result_862bda5f;
let mut r_67: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_50 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_49, a1);
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_51: Tstrata_types_Value;
let mut r_65: Tstrata_types_Result_862bda5f;
v_51 = __f0;
{ let __nm_s = v_51.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_65 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_52: u8;
let mut t_53: u8;
let mut t_54: Tstrata_types_Value;
v_52 = __f0.clone();
t_53 = ((v_52) ^ (1u8));
t_54 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_53)) };
r_65 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_54)) };
}
_ => {
let mut t_56: Tstrata_types_EvalError;
t_56 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_te3ca256e584378cb(), v_51);
r_65 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_56)) };
}
}
}
r_67 = r_65;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_66: Tstrata_types_EvalError;
v_66 = __f0;
r_67 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_67;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o10(mut v_396: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_397: Tstrata_types_Result_862bda5f;
let mut r_414: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_397 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_396, a1);
{ let __nm_s = t_397;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_398: Tstrata_types_Value;
let mut r_412: Tstrata_types_Result_862bda5f;
v_398 = __f0;
{ let __nm_s = v_398.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_412 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_403: Arc<String>;
let mut t_404: u8;
let mut t_405: Tstrata_types_Value;
v_403 = __f0.clone();
t_404 = k_strata_kernel_model_core_tenant_rule_lan_26aca3c2(v_403);
t_405 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_404)) };
r_412 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_405)) };
}
_ => {
let mut t_400: Tstrata_types_EvalError;
t_400 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t79aef6c576b4c77a(), v_398);
r_412 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_400)) };
}
}
}
r_414 = r_412;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_413: Tstrata_types_EvalError;
v_413 = __f0;
r_414 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_413)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_414;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o11(mut v_415: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_416: Tstrata_types_Expr, mut v_417: Tstrata_types_Expr, mut v_418: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_419: Tstrata_types_Result_862bda5f;
let mut r_484: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_419 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_415, a1.clone());
{ let __nm_s = t_419;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_420: Tstrata_types_Value;
let mut t_421: Tstrata_types_Result_862bda5f;
let mut r_482: Tstrata_types_Result_862bda5f;
v_420 = __f0;
t_421 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_416, a1.clone());
{ let __nm_s = t_421;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_422: Tstrata_types_Value;
let mut t_423: Tstrata_types_Result_bf59562b;
let mut r_480: Tstrata_types_Result_862bda5f;
v_422 = __f0;
t_423 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_417);
{ let __nm_s = t_423;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_424: Arc<String>;
let mut t_425: Tstrata_types_Result_bf59562b;
let mut r_477: Tstrata_types_Result_862bda5f;
v_424 = __f0;
t_425 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_418);
{ let __nm_s = t_425;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_426: Arc<String>;
let mut r_433: u8;
let mut r_440: u8;
let mut t_441: u8;
let mut r_474: Tstrata_types_Result_862bda5f;
v_426 = __f0;
{ let __nm_s = v_420.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_433 = 1u8;
}
_ => {
r_433 = 0u8;
}
}
}
{ let __nm_s = v_422.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_440 = 1u8;
}
_ => {
r_440 = 0u8;
}
}
}
t_441 = ((r_433) | (r_440));
if (t_441) != 0 {
r_474 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_473: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_420.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_473 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_450: Tstrata_types_RecordId;
let mut r_470: Tstrata_types_Result_862bda5f;
v_450 = __f0.clone();
{ let __nm_s = v_422;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_470 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_459: Tstrata_types_RecordId;
let mut t_460: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>;
let mut t_461: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>;
let mut t_462: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>;
let mut t_463: Tstrata_types_Result_f9bc265d;
let mut r_467: Tstrata_types_Result_862bda5f;
v_459 = __f0;
t_460 = (&*(a1.f_2))(v_424);
t_461 = (&*(t_460))(v_426);
t_462 = (&*(t_461))(v_450);
t_463 = (&*(t_462))(v_459);
{ let __nm_s = t_463;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_464: u8;
let mut t_465: Tstrata_types_Value;
v_464 = __f0;
t_465 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(v_464)) };
r_467 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_465)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_466: Tstrata_types_EvalError;
v_466 = __f0;
r_467 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_466)) };
}
_ => {
__nm_trap();
}
}
}
r_470 = r_467;
}
_ => {
let mut t_452: Tstrata_types_EvalError;
t_452 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t7b97bd8aec032247(), v_420);
r_470 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_452)) };
}
}
}
r_473 = r_470;
}
_ => {
let mut t_443: Tstrata_types_EvalError;
t_443 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t7b97bd8aec032247(), v_420);
r_473 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_443)) };
}
}
}
r_474 = r_473;
}
r_477 = r_474;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_475: Arc<String>;
let mut t_476: Tstrata_types_EvalError;
v_475 = __f0;
t_476 = Tstrata_types_EvalError { f_0: v_475 };
r_477 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_476)) };
}
_ => {
__nm_trap();
}
}
}
r_480 = r_477;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_478: Arc<String>;
let mut t_479: Tstrata_types_EvalError;
v_478 = __f0;
t_479 = Tstrata_types_EvalError { f_0: v_478 };
r_480 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_479)) };
}
_ => {
__nm_trap();
}
}
}
r_482 = r_480;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_481: Tstrata_types_EvalError;
v_481 = __f0;
r_482 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_481)) };
}
_ => {
__nm_trap();
}
}
}
r_484 = r_482;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_483: Tstrata_types_EvalError;
v_483 = __f0;
r_484 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_483)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_484;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o12(mut v_505: Tstrata_types_ArithOp, mut v_506: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_507: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut r_821: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_505;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
r_821 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o13(v_506, a1, v_507);
}
__nm_Tstrata_types_ArithOp::C1 => {
r_821 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o14(v_506, a1, v_507);
}
__nm_Tstrata_types_ArithOp::C2 => {
r_821 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o15(v_506, a1, v_507);
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_821;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o13(mut v_506: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_507: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_508: Tstrata_types_Result_862bda5f;
let mut r_625: Tstrata_types_Result_862bda5f;
let mut r_821: Tstrata_types_Result_862bda5f;
t_508 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_506, a1.clone());
{ let __nm_s = t_508;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_509: Tstrata_types_Value;
let mut t_510: Tstrata_types_Result_862bda5f;
let mut r_623: Tstrata_types_Result_862bda5f;
v_509 = __f0;
t_510 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_507, a1);
{ let __nm_s = t_510;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_511: Tstrata_types_Value;
let mut r_518: u8;
let mut r_525: u8;
let mut t_526: u8;
let mut r_621: Tstrata_types_Result_862bda5f;
v_511 = __f0;
{ let __nm_s = v_509.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_518 = 1u8;
}
_ => {
r_518 = 0u8;
}
}
}
{ let __nm_s = v_511.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_525 = 1u8;
}
_ => {
r_525 = 0u8;
}
}
}
t_526 = ((r_518) | (r_525));
if (t_526) != 0 {
r_621 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_620: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_509.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_620 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_529: i64;
let mut r_570: Tstrata_types_Result_862bda5f;
v_529 = __f0.clone();
{ let __nm_s = v_511.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_570 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_532: i64;
let mut t_533: Tstrata_types_Result_bbb79185;
let mut r_561: Tstrata_types_Result_862bda5f;
v_532 = __f0.clone();
t_533 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_529);
{ let __nm_s = t_533;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_534: i64;
let mut t_535: Tstrata_types_Result_bbb79185;
let mut r_559: Tstrata_types_Result_862bda5f;
v_534 = __f0;
t_535 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_532);
{ let __nm_s = t_535;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_536: i64;
let mut t_537: Big;
let mut t_538: Big;
let mut t_539: Big;
let mut t_540: Big;
let mut t_541: u8;
let mut t_542: Big;
let mut t_543: Big;
let mut t_544: Big;
let mut t_545: Big;
let mut t_546: u8;
let mut t_547: u8;
let mut r_552: Tstd_Option_960e8fd3;
let mut t_553: Tstrata_types_Result_bbb79185;
let mut r_557: Tstrata_types_Result_862bda5f;
v_536 = __f0;
t_537 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_538 = __nm_bofs(((v_534) as i128));
t_539 = __nm_bofs(((v_536) as i128));
t_540 = __nm_badd(t_538, t_539);
t_541 = __nm_ble(t_537, t_540);
t_542 = __nm_bofs(((v_534) as i128));
t_543 = __nm_bofs(((v_536) as i128));
t_544 = __nm_badd(t_542, t_543);
t_545 = Big::S(9223372036854775807i64);
t_546 = __nm_ble(t_544, t_545);
t_547 = ((t_541) & (t_546));
if (t_547) != 0 {
let mut t_548: Big;
let mut t_549: Big;
let mut t_550: Big;
let mut t_551: i64;
t_548 = __nm_bofs(((v_534) as i128));
t_549 = __nm_bofs(((v_536) as i128));
t_550 = __nm_badd(t_548, t_549);
if (((__nm_blt(t_550.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_550.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_551 = ((__nm_btos(t_550)) as i64);
r_552 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_551)) };
} else {
r_552 = __nm_c1b702981a87e507f();
}
t_553 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_552);
{ let __nm_s = t_553;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_554: i64;
let mut t_555: Tstrata_types_Value;
v_554 = __f0;
t_555 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_554)) };
r_557 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_555)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_556: Tstrata_types_EvalError;
v_556 = __f0;
r_557 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_556)) };
}
_ => {
__nm_trap();
}
}
}
r_559 = r_557;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_558: Tstrata_types_EvalError;
v_558 = __f0;
r_559 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_558)) };
}
_ => {
__nm_trap();
}
}
}
r_561 = r_559;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_560: Tstrata_types_EvalError;
v_560 = __f0;
r_561 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_560)) };
}
_ => {
__nm_trap();
}
}
}
r_570 = r_561;
}
_ => {
let mut t_531: Tstrata_types_EvalError;
t_531 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tbeebe9748c706a7f(), v_511);
r_570 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_531)) };
}
}
}
r_620 = r_570;
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_573: i64;
let mut r_615: Tstrata_types_Result_862bda5f;
v_573 = __f0.clone();
{ let __nm_s = v_511.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_577: i64;
let mut t_578: Tstrata_types_Result_bbb79185;
let mut r_606: Tstrata_types_Result_862bda5f;
v_577 = __f0.clone();
t_578 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_573);
{ let __nm_s = t_578;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_579: i64;
let mut t_580: Tstrata_types_Result_bbb79185;
let mut r_604: Tstrata_types_Result_862bda5f;
v_579 = __f0;
t_580 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_577);
{ let __nm_s = t_580;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_581: i64;
let mut t_582: Big;
let mut t_583: Big;
let mut t_584: Big;
let mut t_585: Big;
let mut t_586: u8;
let mut t_587: Big;
let mut t_588: Big;
let mut t_589: Big;
let mut t_590: Big;
let mut t_591: u8;
let mut t_592: u8;
let mut r_597: Tstd_Option_960e8fd3;
let mut t_598: Tstrata_types_Result_bbb79185;
let mut r_602: Tstrata_types_Result_862bda5f;
v_581 = __f0;
t_582 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_583 = __nm_bofs(((v_579) as i128));
t_584 = __nm_bofs(((v_581) as i128));
t_585 = __nm_badd(t_583, t_584);
t_586 = __nm_ble(t_582, t_585);
t_587 = __nm_bofs(((v_579) as i128));
t_588 = __nm_bofs(((v_581) as i128));
t_589 = __nm_badd(t_587, t_588);
t_590 = Big::S(9223372036854775807i64);
t_591 = __nm_ble(t_589, t_590);
t_592 = ((t_586) & (t_591));
if (t_592) != 0 {
let mut t_593: Big;
let mut t_594: Big;
let mut t_595: Big;
let mut t_596: i64;
t_593 = __nm_bofs(((v_579) as i128));
t_594 = __nm_bofs(((v_581) as i128));
t_595 = __nm_badd(t_593, t_594);
if (((__nm_blt(t_595.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_595.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_596 = ((__nm_btos(t_595)) as i64);
r_597 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_596)) };
} else {
r_597 = __nm_c1b702981a87e507f();
}
t_598 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_597);
{ let __nm_s = t_598;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_599: i64;
let mut t_600: Tstrata_types_Value;
v_599 = __f0;
t_600 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_599)) };
r_602 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_600)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_601: Tstrata_types_EvalError;
v_601 = __f0;
r_602 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_601)) };
}
_ => {
__nm_trap();
}
}
}
r_604 = r_602;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_603: Tstrata_types_EvalError;
v_603 = __f0;
r_604 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_603)) };
}
_ => {
__nm_trap();
}
}
}
r_606 = r_604;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_605: Tstrata_types_EvalError;
v_605 = __f0;
r_606 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_605)) };
}
_ => {
__nm_trap();
}
}
}
r_615 = r_606;
}
_ => {
let mut t_574: Tstrata_types_EvalError;
t_574 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tbeebe9748c706a7f(), v_511);
r_615 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_574)) };
}
}
}
r_620 = r_615;
}
_ => {
let mut t_528: Tstrata_types_EvalError;
t_528 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tbeebe9748c706a7f(), v_509);
r_620 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_528)) };
}
}
}
r_621 = r_620;
}
r_623 = r_621;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_622: Tstrata_types_EvalError;
v_622 = __f0;
r_623 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_622)) };
}
_ => {
__nm_trap();
}
}
}
r_625 = r_623;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_624: Tstrata_types_EvalError;
v_624 = __f0;
r_625 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_624)) };
}
_ => {
__nm_trap();
}
}
}
r_821 = r_625;
return r_821;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o14(mut v_506: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_507: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_626: Tstrata_types_Result_862bda5f;
let mut r_743: Tstrata_types_Result_862bda5f;
let mut r_821: Tstrata_types_Result_862bda5f;
t_626 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_506, a1.clone());
{ let __nm_s = t_626;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_627: Tstrata_types_Value;
let mut t_628: Tstrata_types_Result_862bda5f;
let mut r_741: Tstrata_types_Result_862bda5f;
v_627 = __f0;
t_628 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_507, a1);
{ let __nm_s = t_628;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_629: Tstrata_types_Value;
let mut r_636: u8;
let mut r_643: u8;
let mut t_644: u8;
let mut r_739: Tstrata_types_Result_862bda5f;
v_629 = __f0;
{ let __nm_s = v_627.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_636 = 1u8;
}
_ => {
r_636 = 0u8;
}
}
}
{ let __nm_s = v_629.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_643 = 1u8;
}
_ => {
r_643 = 0u8;
}
}
}
t_644 = ((r_636) | (r_643));
if (t_644) != 0 {
r_739 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_738: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_627.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_738 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_647: i64;
let mut r_688: Tstrata_types_Result_862bda5f;
v_647 = __f0.clone();
{ let __nm_s = v_629.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_688 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_650: i64;
let mut t_651: Tstrata_types_Result_bbb79185;
let mut r_679: Tstrata_types_Result_862bda5f;
v_650 = __f0.clone();
t_651 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_647);
{ let __nm_s = t_651;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_652: i64;
let mut t_653: Tstrata_types_Result_bbb79185;
let mut r_677: Tstrata_types_Result_862bda5f;
v_652 = __f0;
t_653 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_650);
{ let __nm_s = t_653;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_654: i64;
let mut t_655: Big;
let mut t_656: Big;
let mut t_657: Big;
let mut t_658: Big;
let mut t_659: u8;
let mut t_660: Big;
let mut t_661: Big;
let mut t_662: Big;
let mut t_663: Big;
let mut t_664: u8;
let mut t_665: u8;
let mut r_670: Tstd_Option_960e8fd3;
let mut t_671: Tstrata_types_Result_bbb79185;
let mut r_675: Tstrata_types_Result_862bda5f;
v_654 = __f0;
t_655 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_656 = __nm_bofs(((v_652) as i128));
t_657 = __nm_bofs(((v_654) as i128));
t_658 = __nm_bsub(t_656, t_657);
t_659 = __nm_ble(t_655, t_658);
t_660 = __nm_bofs(((v_652) as i128));
t_661 = __nm_bofs(((v_654) as i128));
t_662 = __nm_bsub(t_660, t_661);
t_663 = Big::S(9223372036854775807i64);
t_664 = __nm_ble(t_662, t_663);
t_665 = ((t_659) & (t_664));
if (t_665) != 0 {
let mut t_666: Big;
let mut t_667: Big;
let mut t_668: Big;
let mut t_669: i64;
t_666 = __nm_bofs(((v_652) as i128));
t_667 = __nm_bofs(((v_654) as i128));
t_668 = __nm_bsub(t_666, t_667);
if (((__nm_blt(t_668.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_668.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_669 = ((__nm_btos(t_668)) as i64);
r_670 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_669)) };
} else {
r_670 = __nm_c1b702981a87e507f();
}
t_671 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_670);
{ let __nm_s = t_671;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_672: i64;
let mut t_673: Tstrata_types_Value;
v_672 = __f0;
t_673 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_672)) };
r_675 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_673)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_674: Tstrata_types_EvalError;
v_674 = __f0;
r_675 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_674)) };
}
_ => {
__nm_trap();
}
}
}
r_677 = r_675;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_676: Tstrata_types_EvalError;
v_676 = __f0;
r_677 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_676)) };
}
_ => {
__nm_trap();
}
}
}
r_679 = r_677;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_678: Tstrata_types_EvalError;
v_678 = __f0;
r_679 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_678)) };
}
_ => {
__nm_trap();
}
}
}
r_688 = r_679;
}
_ => {
let mut t_649: Tstrata_types_EvalError;
t_649 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t3b8cd80840d11ba8(), v_629);
r_688 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_649)) };
}
}
}
r_738 = r_688;
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_691: i64;
let mut r_733: Tstrata_types_Result_862bda5f;
v_691 = __f0.clone();
{ let __nm_s = v_629.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_695: i64;
let mut t_696: Tstrata_types_Result_bbb79185;
let mut r_724: Tstrata_types_Result_862bda5f;
v_695 = __f0.clone();
t_696 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_691);
{ let __nm_s = t_696;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_697: i64;
let mut t_698: Tstrata_types_Result_bbb79185;
let mut r_722: Tstrata_types_Result_862bda5f;
v_697 = __f0;
t_698 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_695);
{ let __nm_s = t_698;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_699: i64;
let mut t_700: Big;
let mut t_701: Big;
let mut t_702: Big;
let mut t_703: Big;
let mut t_704: u8;
let mut t_705: Big;
let mut t_706: Big;
let mut t_707: Big;
let mut t_708: Big;
let mut t_709: u8;
let mut t_710: u8;
let mut r_715: Tstd_Option_960e8fd3;
let mut t_716: Tstrata_types_Result_bbb79185;
let mut r_720: Tstrata_types_Result_862bda5f;
v_699 = __f0;
t_700 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_701 = __nm_bofs(((v_697) as i128));
t_702 = __nm_bofs(((v_699) as i128));
t_703 = __nm_bsub(t_701, t_702);
t_704 = __nm_ble(t_700, t_703);
t_705 = __nm_bofs(((v_697) as i128));
t_706 = __nm_bofs(((v_699) as i128));
t_707 = __nm_bsub(t_705, t_706);
t_708 = Big::S(9223372036854775807i64);
t_709 = __nm_ble(t_707, t_708);
t_710 = ((t_704) & (t_709));
if (t_710) != 0 {
let mut t_711: Big;
let mut t_712: Big;
let mut t_713: Big;
let mut t_714: i64;
t_711 = __nm_bofs(((v_697) as i128));
t_712 = __nm_bofs(((v_699) as i128));
t_713 = __nm_bsub(t_711, t_712);
if (((__nm_blt(t_713.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_713.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_714 = ((__nm_btos(t_713)) as i64);
r_715 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_714)) };
} else {
r_715 = __nm_c1b702981a87e507f();
}
t_716 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_715);
{ let __nm_s = t_716;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_717: i64;
let mut t_718: Tstrata_types_Value;
v_717 = __f0;
t_718 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_717)) };
r_720 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_718)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_719: Tstrata_types_EvalError;
v_719 = __f0;
r_720 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_719)) };
}
_ => {
__nm_trap();
}
}
}
r_722 = r_720;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_721: Tstrata_types_EvalError;
v_721 = __f0;
r_722 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_721)) };
}
_ => {
__nm_trap();
}
}
}
r_724 = r_722;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_723: Tstrata_types_EvalError;
v_723 = __f0;
r_724 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_723)) };
}
_ => {
__nm_trap();
}
}
}
r_733 = r_724;
}
_ => {
let mut t_692: Tstrata_types_EvalError;
t_692 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t3b8cd80840d11ba8(), v_629);
r_733 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_692)) };
}
}
}
r_738 = r_733;
}
_ => {
let mut t_646: Tstrata_types_EvalError;
t_646 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t3b8cd80840d11ba8(), v_627);
r_738 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_646)) };
}
}
}
r_739 = r_738;
}
r_741 = r_739;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_740: Tstrata_types_EvalError;
v_740 = __f0;
r_741 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_740)) };
}
_ => {
__nm_trap();
}
}
}
r_743 = r_741;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_742: Tstrata_types_EvalError;
v_742 = __f0;
r_743 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_742)) };
}
_ => {
__nm_trap();
}
}
}
r_821 = r_743;
return r_821;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o15(mut v_506: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_507: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_744: Tstrata_types_Result_862bda5f;
let mut r_820: Tstrata_types_Result_862bda5f;
let mut r_821: Tstrata_types_Result_862bda5f;
t_744 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_506, a1.clone());
{ let __nm_s = t_744;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_745: Tstrata_types_Value;
let mut t_746: Tstrata_types_Result_862bda5f;
let mut r_818: Tstrata_types_Result_862bda5f;
v_745 = __f0;
t_746 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_507, a1);
{ let __nm_s = t_746;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_747: Tstrata_types_Value;
let mut r_754: u8;
let mut r_761: u8;
let mut t_762: u8;
let mut r_816: Tstrata_types_Result_862bda5f;
v_747 = __f0;
{ let __nm_s = v_745.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_754 = 1u8;
}
_ => {
r_754 = 0u8;
}
}
}
{ let __nm_s = v_747.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_761 = 1u8;
}
_ => {
r_761 = 0u8;
}
}
}
t_762 = ((r_754) | (r_761));
if (t_762) != 0 {
r_816 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_815: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_745.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_815 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_765: i64;
let mut r_806: Tstrata_types_Result_862bda5f;
v_765 = __f0.clone();
{ let __nm_s = v_747.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_806 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_768: i64;
let mut t_769: Tstrata_types_Result_bbb79185;
let mut r_797: Tstrata_types_Result_862bda5f;
v_768 = __f0.clone();
t_769 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_765);
{ let __nm_s = t_769;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_770: i64;
let mut t_771: Tstrata_types_Result_bbb79185;
let mut r_795: Tstrata_types_Result_862bda5f;
v_770 = __f0;
t_771 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_768);
{ let __nm_s = t_771;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_772: i64;
let mut t_773: Big;
let mut t_774: Big;
let mut t_775: Big;
let mut t_776: Big;
let mut t_777: u8;
let mut t_778: Big;
let mut t_779: Big;
let mut t_780: Big;
let mut t_781: Big;
let mut t_782: u8;
let mut t_783: u8;
let mut r_788: Tstd_Option_960e8fd3;
let mut t_789: Tstrata_types_Result_bbb79185;
let mut r_793: Tstrata_types_Result_862bda5f;
v_772 = __f0;
t_773 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_774 = __nm_bofs(((v_770) as i128));
t_775 = __nm_bofs(((v_772) as i128));
t_776 = __nm_bmul(t_774, t_775);
t_777 = __nm_ble(t_773, t_776);
t_778 = __nm_bofs(((v_770) as i128));
t_779 = __nm_bofs(((v_772) as i128));
t_780 = __nm_bmul(t_778, t_779);
t_781 = Big::S(9223372036854775807i64);
t_782 = __nm_ble(t_780, t_781);
t_783 = ((t_777) & (t_782));
if (t_783) != 0 {
let mut t_784: Big;
let mut t_785: Big;
let mut t_786: Big;
let mut t_787: i64;
t_784 = __nm_bofs(((v_770) as i128));
t_785 = __nm_bofs(((v_772) as i128));
t_786 = __nm_bmul(t_784, t_785);
if (((__nm_blt(t_786.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_786.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_787 = ((__nm_btos(t_786)) as i64);
r_788 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_787)) };
} else {
r_788 = __nm_c1b702981a87e507f();
}
t_789 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_788);
{ let __nm_s = t_789;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_790: i64;
let mut t_791: Tstrata_types_Value;
v_790 = __f0;
t_791 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_790)) };
r_793 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_791)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_792: Tstrata_types_EvalError;
v_792 = __f0;
r_793 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_792)) };
}
_ => {
__nm_trap();
}
}
}
r_795 = r_793;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_794: Tstrata_types_EvalError;
v_794 = __f0;
r_795 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_794)) };
}
_ => {
__nm_trap();
}
}
}
r_797 = r_795;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_796: Tstrata_types_EvalError;
v_796 = __f0;
r_797 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_796)) };
}
_ => {
__nm_trap();
}
}
}
r_806 = r_797;
}
_ => {
let mut t_767: Tstrata_types_EvalError;
t_767 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tb9da67b8d20cad93(), v_747);
r_806 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_767)) };
}
}
}
r_815 = r_806;
}
_ => {
let mut t_764: Tstrata_types_EvalError;
t_764 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tb9da67b8d20cad93(), v_745);
r_815 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_764)) };
}
}
}
r_816 = r_815;
}
r_818 = r_816;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_817: Tstrata_types_EvalError;
v_817 = __f0;
r_818 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_817)) };
}
_ => {
__nm_trap();
}
}
}
r_820 = r_818;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_819: Tstrata_types_EvalError;
v_819 = __f0;
r_820 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_819)) };
}
_ => {
__nm_trap();
}
}
}
r_821 = r_820;
return r_821;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o16(mut v_822: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_823: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_824: Tstrata_types_Result_862bda5f;
let mut r_900: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_824 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_822, a1.clone());
{ let __nm_s = t_824;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_825: Tstrata_types_Value;
let mut t_826: Tstrata_types_Result_862bda5f;
let mut r_898: Tstrata_types_Result_862bda5f;
v_825 = __f0;
t_826 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_823, a1);
{ let __nm_s = t_826;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_827: Tstrata_types_Value;
let mut r_834: u8;
let mut r_841: u8;
let mut t_842: u8;
let mut r_896: Tstrata_types_Result_862bda5f;
v_827 = __f0;
{ let __nm_s = v_825.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_834 = 1u8;
}
_ => {
r_834 = 0u8;
}
}
}
{ let __nm_s = v_827.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_841 = 1u8;
}
_ => {
r_841 = 0u8;
}
}
}
t_842 = ((r_834) | (r_841));
if (t_842) != 0 {
r_896 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_895: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_825.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_895 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_849: i64;
let mut r_890: Tstrata_types_Result_862bda5f;
v_849 = __f0.clone();
{ let __nm_s = v_827.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_890 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_856: i64;
let mut t_857: Tstrata_types_Result_bbb79185;
let mut r_885: Tstrata_types_Result_862bda5f;
v_856 = __f0.clone();
t_857 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_856);
{ let __nm_s = t_857;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_858: i64;
let mut t_859: Tstrata_types_Result_bbb79185;
let mut r_883: Tstrata_types_Result_862bda5f;
v_858 = __f0;
t_859 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_849);
{ let __nm_s = t_859;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_860: i64;
let mut t_861: Big;
let mut t_862: Big;
let mut t_863: Big;
let mut t_864: Big;
let mut t_865: u8;
let mut t_866: Big;
let mut t_867: Big;
let mut t_868: Big;
let mut t_869: Big;
let mut t_870: u8;
let mut t_871: u8;
let mut r_876: Tstd_Option_960e8fd3;
let mut t_877: Tstrata_types_Result_bbb79185;
let mut r_881: Tstrata_types_Result_862bda5f;
v_860 = __f0;
t_861 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_862 = __nm_bofs(((v_858) as i128));
t_863 = __nm_bofs(((v_860) as i128));
t_864 = __nm_bsub(t_862, t_863);
t_865 = __nm_ble(t_861, t_864);
t_866 = __nm_bofs(((v_858) as i128));
t_867 = __nm_bofs(((v_860) as i128));
t_868 = __nm_bsub(t_866, t_867);
t_869 = Big::S(9223372036854775807i64);
t_870 = __nm_ble(t_868, t_869);
t_871 = ((t_865) & (t_870));
if (t_871) != 0 {
let mut t_872: Big;
let mut t_873: Big;
let mut t_874: Big;
let mut t_875: i64;
t_872 = __nm_bofs(((v_858) as i128));
t_873 = __nm_bofs(((v_860) as i128));
t_874 = __nm_bsub(t_872, t_873);
if (((__nm_blt(t_874.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_874.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_875 = ((__nm_btos(t_874)) as i64);
r_876 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_875)) };
} else {
r_876 = __nm_c1b702981a87e507f();
}
t_877 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_876);
{ let __nm_s = t_877;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_878: i64;
let mut t_879: Tstrata_types_Value;
v_878 = __f0;
t_879 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_878)) };
r_881 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_879)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_880: Tstrata_types_EvalError;
v_880 = __f0;
r_881 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_880)) };
}
_ => {
__nm_trap();
}
}
}
r_883 = r_881;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_882: Tstrata_types_EvalError;
v_882 = __f0;
r_883 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_882)) };
}
_ => {
__nm_trap();
}
}
}
r_885 = r_883;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_884: Tstrata_types_EvalError;
v_884 = __f0;
r_885 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_884)) };
}
_ => {
__nm_trap();
}
}
}
r_890 = r_885;
}
_ => {
let mut t_851: Tstrata_types_EvalError;
t_851 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t0975288d0e7b577e(), v_827);
r_890 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_851)) };
}
}
}
r_895 = r_890;
}
_ => {
let mut t_844: Tstrata_types_EvalError;
t_844 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t0975288d0e7b577e(), v_825);
r_895 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_844)) };
}
}
}
r_896 = r_895;
}
r_898 = r_896;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_897: Tstrata_types_EvalError;
v_897 = __f0;
r_898 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_897)) };
}
_ => {
__nm_trap();
}
}
}
r_900 = r_898;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_899: Tstrata_types_EvalError;
v_899 = __f0;
r_900 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_899)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_900;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o17(mut v_901: Tstrata_types_DurationUnit, mut v_902: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut r_1026: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_901;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
r_1026 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o18(v_902, a1);
}
__nm_Tstrata_types_DurationUnit::C1 => {
r_1026 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o19(v_902, a1);
}
__nm_Tstrata_types_DurationUnit::C2 => {
r_1026 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o20(v_902, a1);
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_1026;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o18(mut v_902: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_903: Tstrata_types_Result_862bda5f;
let mut r_943: Tstrata_types_Result_862bda5f;
let mut r_1026: Tstrata_types_Result_862bda5f;
t_903 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_902, a1);
{ let __nm_s = t_903;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_904: Tstrata_types_Value;
let mut r_941: Tstrata_types_Result_862bda5f;
v_904 = __f0;
{ let __nm_s = v_904.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_941 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_907: i64;
let mut t_908: Tstrata_types_Result_bbb79185;
let mut r_932: Tstrata_types_Result_862bda5f;
v_907 = __f0.clone();
t_908 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_907);
{ let __nm_s = t_908;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_909: i64;
let mut t_910: Big;
let mut t_911: Big;
let mut t_912: Big;
let mut t_913: Big;
let mut t_914: u8;
let mut t_915: Big;
let mut t_916: Big;
let mut t_917: Big;
let mut t_918: Big;
let mut t_919: u8;
let mut t_920: u8;
let mut r_925: Tstd_Option_960e8fd3;
let mut t_926: Tstrata_types_Result_bbb79185;
let mut r_930: Tstrata_types_Result_862bda5f;
v_909 = __f0;
t_910 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_911 = __nm_bofs(((v_909) as i128));
t_912 = Big::S(86400000i64);
t_913 = __nm_bmul(t_911, t_912);
t_914 = __nm_ble(t_910, t_913);
t_915 = __nm_bofs(((v_909) as i128));
t_916 = Big::S(86400000i64);
t_917 = __nm_bmul(t_915, t_916);
t_918 = Big::S(9223372036854775807i64);
t_919 = __nm_ble(t_917, t_918);
t_920 = ((t_914) & (t_919));
if (t_920) != 0 {
let mut t_921: Big;
let mut t_922: Big;
let mut t_923: Big;
let mut t_924: i64;
t_921 = __nm_bofs(((v_909) as i128));
t_922 = Big::S(86400000i64);
t_923 = __nm_bmul(t_921, t_922);
if (((__nm_blt(t_923.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_923.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_924 = ((__nm_btos(t_923)) as i64);
r_925 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_924)) };
} else {
r_925 = __nm_c1b702981a87e507f();
}
t_926 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_925);
{ let __nm_s = t_926;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_927: i64;
let mut t_928: Tstrata_types_Value;
v_927 = __f0;
t_928 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_927)) };
r_930 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_928)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_929: Tstrata_types_EvalError;
v_929 = __f0;
r_930 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_929)) };
}
_ => {
__nm_trap();
}
}
}
r_932 = r_930;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_931: Tstrata_types_EvalError;
v_931 = __f0;
r_932 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_931)) };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_932;
}
_ => {
let mut t_906: Tstrata_types_EvalError;
t_906 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_teb79b8839102eddf(), v_904);
r_941 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_906)) };
}
}
}
r_943 = r_941;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_942: Tstrata_types_EvalError;
v_942 = __f0;
r_943 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_942)) };
}
_ => {
__nm_trap();
}
}
}
r_1026 = r_943;
return r_1026;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o19(mut v_902: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_944: Tstrata_types_Result_862bda5f;
let mut r_984: Tstrata_types_Result_862bda5f;
let mut r_1026: Tstrata_types_Result_862bda5f;
t_944 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_902, a1);
{ let __nm_s = t_944;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_945: Tstrata_types_Value;
let mut r_982: Tstrata_types_Result_862bda5f;
v_945 = __f0;
{ let __nm_s = v_945.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_982 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_948: i64;
let mut t_949: Tstrata_types_Result_bbb79185;
let mut r_973: Tstrata_types_Result_862bda5f;
v_948 = __f0.clone();
t_949 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_948);
{ let __nm_s = t_949;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_950: i64;
let mut t_951: Big;
let mut t_952: Big;
let mut t_953: Big;
let mut t_954: Big;
let mut t_955: u8;
let mut t_956: Big;
let mut t_957: Big;
let mut t_958: Big;
let mut t_959: Big;
let mut t_960: u8;
let mut t_961: u8;
let mut r_966: Tstd_Option_960e8fd3;
let mut t_967: Tstrata_types_Result_bbb79185;
let mut r_971: Tstrata_types_Result_862bda5f;
v_950 = __f0;
t_951 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_952 = __nm_bofs(((v_950) as i128));
t_953 = Big::S(3600000i64);
t_954 = __nm_bmul(t_952, t_953);
t_955 = __nm_ble(t_951, t_954);
t_956 = __nm_bofs(((v_950) as i128));
t_957 = Big::S(3600000i64);
t_958 = __nm_bmul(t_956, t_957);
t_959 = Big::S(9223372036854775807i64);
t_960 = __nm_ble(t_958, t_959);
t_961 = ((t_955) & (t_960));
if (t_961) != 0 {
let mut t_962: Big;
let mut t_963: Big;
let mut t_964: Big;
let mut t_965: i64;
t_962 = __nm_bofs(((v_950) as i128));
t_963 = Big::S(3600000i64);
t_964 = __nm_bmul(t_962, t_963);
if (((__nm_blt(t_964.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_964.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_965 = ((__nm_btos(t_964)) as i64);
r_966 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_965)) };
} else {
r_966 = __nm_c1b702981a87e507f();
}
t_967 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_966);
{ let __nm_s = t_967;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_968: i64;
let mut t_969: Tstrata_types_Value;
v_968 = __f0;
t_969 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_968)) };
r_971 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_969)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_970: Tstrata_types_EvalError;
v_970 = __f0;
r_971 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_970)) };
}
_ => {
__nm_trap();
}
}
}
r_973 = r_971;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_972: Tstrata_types_EvalError;
v_972 = __f0;
r_973 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_972)) };
}
_ => {
__nm_trap();
}
}
}
r_982 = r_973;
}
_ => {
let mut t_947: Tstrata_types_EvalError;
t_947 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tfcf780d655761898(), v_945);
r_982 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_947)) };
}
}
}
r_984 = r_982;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_983: Tstrata_types_EvalError;
v_983 = __f0;
r_984 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_983)) };
}
_ => {
__nm_trap();
}
}
}
r_1026 = r_984;
return r_1026;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o2(mut v_84: Tstrata_types_CmpOp, mut v_85: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_86: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut r_147: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
let mut t_87: Tstrata_types_Result_862bda5f;
let mut r_94: Tstrata_types_Result_862bda5f;
t_87 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_85, a1.clone());
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_88: Tstrata_types_Value;
let mut t_89: Tstrata_types_Result_862bda5f;
let mut r_92: Tstrata_types_Result_862bda5f;
v_88 = __f0;
t_89 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_86, a1);
{ let __nm_s = t_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_90: Tstrata_types_Value;
v_90 = __f0;
r_92 = k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u(v_88, v_90, 1u8);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_91: Tstrata_types_EvalError;
v_91 = __f0;
r_92 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_91)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_92;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_93: Tstrata_types_EvalError;
v_93 = __f0;
r_94 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_94;
}
__nm_Tstrata_types_CmpOp::C1 => {
let mut t_95: Tstrata_types_Result_862bda5f;
let mut r_102: Tstrata_types_Result_862bda5f;
t_95 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_85, a1.clone());
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_96: Tstrata_types_Value;
let mut t_97: Tstrata_types_Result_862bda5f;
let mut r_100: Tstrata_types_Result_862bda5f;
v_96 = __f0;
t_97 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_86, a1);
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_98: Tstrata_types_Value;
v_98 = __f0;
r_100 = k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u(v_96, v_98, 0u8);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_99: Tstrata_types_EvalError;
v_99 = __f0;
r_100 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_100;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_101: Tstrata_types_EvalError;
v_101 = __f0;
r_102 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_101)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_102;
}
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_103: Tstrata_types_Result_862bda5f;
let mut r_113: Tstrata_types_Result_862bda5f;
t_103 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_85, a1.clone());
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_104: Tstrata_types_Value;
let mut t_105: Tstrata_types_Result_862bda5f;
let mut r_111: Tstrata_types_Result_862bda5f;
v_104 = __f0;
t_105 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_86, a1);
{ let __nm_s = t_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_106: Tstrata_types_Value;
let mut t_109: Arc<dyn Fn(Tstd_Ordering) -> u8>;
v_106 = __f0;
t_109 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_107(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_111 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_104, v_106, t_109);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_110: Tstrata_types_EvalError;
v_110 = __f0;
r_111 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_110)) };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_111;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_112: Tstrata_types_EvalError;
v_112 = __f0;
r_113 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_112)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_113;
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_114: Tstrata_types_Result_862bda5f;
let mut r_124: Tstrata_types_Result_862bda5f;
t_114 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_85, a1.clone());
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_115: Tstrata_types_Value;
let mut t_116: Tstrata_types_Result_862bda5f;
let mut r_122: Tstrata_types_Result_862bda5f;
v_115 = __f0;
t_116 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_86, a1);
{ let __nm_s = t_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_117: Tstrata_types_Value;
let mut t_120: Arc<dyn Fn(Tstd_Ordering) -> u8>;
v_117 = __f0;
t_120 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_118(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_122 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_115, v_117, t_120);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_121: Tstrata_types_EvalError;
v_121 = __f0;
r_122 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_122;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_123: Tstrata_types_EvalError;
v_123 = __f0;
r_124 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_123)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_124;
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_125: Tstrata_types_Result_862bda5f;
let mut r_135: Tstrata_types_Result_862bda5f;
t_125 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_85, a1.clone());
{ let __nm_s = t_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_126: Tstrata_types_Value;
let mut t_127: Tstrata_types_Result_862bda5f;
let mut r_133: Tstrata_types_Result_862bda5f;
v_126 = __f0;
t_127 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_86, a1);
{ let __nm_s = t_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_128: Tstrata_types_Value;
let mut t_131: Arc<dyn Fn(Tstd_Ordering) -> u8>;
v_128 = __f0;
t_131 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_129(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_133 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_126, v_128, t_131);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_132: Tstrata_types_EvalError;
v_132 = __f0;
r_133 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_132)) };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_133;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_134: Tstrata_types_EvalError;
v_134 = __f0;
r_135 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_134)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_135;
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_136: Tstrata_types_Result_862bda5f;
let mut r_146: Tstrata_types_Result_862bda5f;
t_136 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_85, a1.clone());
{ let __nm_s = t_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_137: Tstrata_types_Value;
let mut t_138: Tstrata_types_Result_862bda5f;
let mut r_144: Tstrata_types_Result_862bda5f;
v_137 = __f0;
t_138 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_86, a1);
{ let __nm_s = t_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_139: Tstrata_types_Value;
let mut t_142: Arc<dyn Fn(Tstd_Ordering) -> u8>;
v_139 = __f0;
t_142 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_140(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_144 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_137, v_139, t_142);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_143: Tstrata_types_EvalError;
v_143 = __f0;
r_144 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_143)) };
}
_ => {
__nm_trap();
}
}
}
r_146 = r_144;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_145: Tstrata_types_EvalError;
v_145 = __f0;
r_146 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_145)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_146;
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_147;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o20(mut v_902: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_985: Tstrata_types_Result_862bda5f;
let mut r_1025: Tstrata_types_Result_862bda5f;
let mut r_1026: Tstrata_types_Result_862bda5f;
t_985 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_902, a1);
{ let __nm_s = t_985;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_986: Tstrata_types_Value;
let mut r_1023: Tstrata_types_Result_862bda5f;
v_986 = __f0;
{ let __nm_s = v_986.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1023 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_989: i64;
let mut t_990: Tstrata_types_Result_bbb79185;
let mut r_1014: Tstrata_types_Result_862bda5f;
v_989 = __f0.clone();
t_990 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_989);
{ let __nm_s = t_990;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_991: i64;
let mut t_992: Big;
let mut t_993: Big;
let mut t_994: Big;
let mut t_995: Big;
let mut t_996: u8;
let mut t_997: Big;
let mut t_998: Big;
let mut t_999: Big;
let mut t_1000: Big;
let mut t_1001: u8;
let mut t_1002: u8;
let mut r_1007: Tstd_Option_960e8fd3;
let mut t_1008: Tstrata_types_Result_bbb79185;
let mut r_1012: Tstrata_types_Result_862bda5f;
v_991 = __f0;
t_992 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_993 = __nm_bofs(((v_991) as i128));
t_994 = Big::S(60000i64);
t_995 = __nm_bmul(t_993, t_994);
t_996 = __nm_ble(t_992, t_995);
t_997 = __nm_bofs(((v_991) as i128));
t_998 = Big::S(60000i64);
t_999 = __nm_bmul(t_997, t_998);
t_1000 = Big::S(9223372036854775807i64);
t_1001 = __nm_ble(t_999, t_1000);
t_1002 = ((t_996) & (t_1001));
if (t_1002) != 0 {
let mut t_1003: Big;
let mut t_1004: Big;
let mut t_1005: Big;
let mut t_1006: i64;
t_1003 = __nm_bofs(((v_991) as i128));
t_1004 = Big::S(60000i64);
t_1005 = __nm_bmul(t_1003, t_1004);
if (((__nm_blt(t_1005.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_1005.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_1006 = ((__nm_btos(t_1005)) as i64);
r_1007 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_1006)) };
} else {
r_1007 = __nm_c1b702981a87e507f();
}
t_1008 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_1007);
{ let __nm_s = t_1008;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_1009: i64;
let mut t_1010: Tstrata_types_Value;
v_1009 = __f0;
t_1010 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_1009)) };
r_1012 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1010)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1011: Tstrata_types_EvalError;
v_1011 = __f0;
r_1012 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1011)) };
}
_ => {
__nm_trap();
}
}
}
r_1014 = r_1012;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1013: Tstrata_types_EvalError;
v_1013 = __f0;
r_1014 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1013)) };
}
_ => {
__nm_trap();
}
}
}
r_1023 = r_1014;
}
_ => {
let mut t_988: Tstrata_types_EvalError;
t_988 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t016f98a9635c7c33(), v_986);
r_1023 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_988)) };
}
}
}
r_1025 = r_1023;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1024: Tstrata_types_EvalError;
v_1024 = __f0;
r_1025 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1024)) };
}
_ => {
__nm_trap();
}
}
}
r_1026 = r_1025;
return r_1026;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o21(mut v_1027: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_1028: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_1029: Tstrata_types_Result_862bda5f;
let mut r_1083: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_1029 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1027, a1.clone());
{ let __nm_s = t_1029;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1030: Tstrata_types_Value;
let mut t_1031: Tstrata_types_Result_862bda5f;
let mut r_1081: Tstrata_types_Result_862bda5f;
v_1030 = __f0;
t_1031 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1028, a1);
{ let __nm_s = t_1031;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1032: Tstrata_types_Value;
let mut r_1039: u8;
let mut r_1046: u8;
let mut t_1047: u8;
let mut r_1079: Tstrata_types_Result_862bda5f;
v_1032 = __f0;
{ let __nm_s = v_1030.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1039 = 1u8;
}
_ => {
r_1039 = 0u8;
}
}
}
{ let __nm_s = v_1032.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1046 = 1u8;
}
_ => {
r_1046 = 0u8;
}
}
}
t_1047 = ((r_1039) | (r_1046));
if (t_1047) != 0 {
r_1079 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_1078: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_1030.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1078 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_1052: Arc<String>;
let mut r_1071: Tstrata_types_Result_862bda5f;
v_1052 = __f0.clone();
{ let __nm_s = v_1032.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1071 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_1057: Arc<String>;
let mut t_1058: Big;
let mut t_1059: Arc<String>;
let mut t_1060: Big;
let mut t_1061: u8;
let mut r_1064: Tstrata_types_Result_862bda5f;
v_1057 = __f0.clone();
t_1058 = k_strata_kernel_model_core_tenant_rule_lan_ecc8bafc(0u8);
t_1059 = __nm_cat(v_1052.clone(), &*{v_1057.as_str()});
t_1060 = __nm_bofu(((__nm_sblen(&*{t_1059})) as u128));
t_1061 = __nm_blt(t_1058, t_1060);
if (t_1061) != 0 {
r_1064 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f();
} else {
let mut t_1062: Arc<String>;
let mut t_1063: Tstrata_types_Value;
t_1062 = __nm_cat(v_1052, &*{v_1057});
t_1063 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1062)) };
r_1064 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1063)) };
}
r_1071 = r_1064;
}
_ => {
let mut t_1054: Tstrata_types_EvalError;
t_1054 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t5ecffb9a4a99476b(), v_1032);
r_1071 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1054)) };
}
}
}
r_1078 = r_1071;
}
_ => {
let mut t_1049: Tstrata_types_EvalError;
t_1049 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t5ecffb9a4a99476b(), v_1030);
r_1078 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1049)) };
}
}
}
r_1079 = r_1078;
}
r_1081 = r_1079;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1080: Tstrata_types_EvalError;
v_1080 = __f0;
r_1081 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1080)) };
}
_ => {
__nm_trap();
}
}
}
r_1083 = r_1081;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1082: Tstrata_types_EvalError;
v_1082 = __f0;
r_1083 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1082)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_1083;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o22(mut v_1084: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_1085: Tstrata_types_Result_862bda5f;
let mut r_1108: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_1085 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1084, a1);
{ let __nm_s = t_1085;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1086: Tstrata_types_Value;
let mut r_1106: Tstrata_types_Result_862bda5f;
v_1086 = __f0;
{ let __nm_s = v_1086.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1106 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_1087: u8;
let mut r_1088: Arc<String>;
let mut t_1089: Tstrata_types_Value;
v_1087 = __f0.clone();
if (v_1087) != 0 {
r_1088 = __nm_t604a7d77e9238547();
} else {
r_1088 = __nm_tb4fa2cc3b3605c12();
}
t_1089 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(r_1088)) };
r_1106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1089)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_1090: i64;
let mut t_1091: Big;
let mut t_1092: Arc<String>;
let mut t_1093: Tstrata_types_Value;
v_1090 = __f0.clone();
t_1091 = __nm_bofs(((v_1090) as i128));
t_1092 = __nm_bdec(t_1091);
t_1093 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1092)) };
r_1106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1093)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_1094: Arc<String>;
let mut t_1095: Tstrata_types_Value;
v_1094 = __f0.clone();
t_1095 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_1094)) };
r_1106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1095)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_1096: i64;
let mut t_1097: Big;
let mut t_1098: Arc<String>;
let mut t_1099: Tstrata_types_Value;
v_1096 = __f0.clone();
t_1097 = __nm_bofs(((v_1096) as i128));
t_1098 = __nm_bdec(t_1097);
t_1099 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1098)) };
r_1106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1099)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_1100: Tstrata_types_RecordId;
let mut t_1101: Big;
let mut t_1102: Arc<String>;
let mut t_1103: Tstrata_types_Value;
v_1100 = __f0.clone();
t_1101 = __nm_bofu(((v_1100.f_0) as u128));
t_1102 = __nm_bdec(t_1101);
t_1103 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1102)) };
r_1106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1103)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut t_1105: Tstrata_types_EvalError;
t_1105 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t147bb94a94d87089(), v_1086);
r_1106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1105)) };
}
_ => {
__nm_trap();
}
}
}
r_1108 = r_1106;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1107: Tstrata_types_EvalError;
v_1107 = __f0;
r_1108 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1107)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_1108;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o3(mut v_148: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_149: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_150: Tstrata_types_Result_862bda5f;
let mut r_192: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_150 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_148, a1.clone());
{ let __nm_s = t_150;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_151: Tstrata_types_Value;
let mut t_152: Tstrata_types_Result_862bda5f;
let mut r_190: Tstrata_types_Result_862bda5f;
v_151 = __f0;
t_152 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_149, a1);
{ let __nm_s = t_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_153: Tstrata_types_Value;
let mut r_160: u8;
let mut r_167: u8;
let mut t_168: u8;
let mut r_188: Tstrata_types_Result_862bda5f;
v_153 = __f0;
{ let __nm_s = v_151.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_160 = 1u8;
}
_ => {
r_160 = 0u8;
}
}
}
{ let __nm_s = v_153.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_167 = 1u8;
}
_ => {
r_167 = 0u8;
}
}
}
t_168 = ((r_160) | (r_167));
if (t_168) != 0 {
r_188 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_187: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_153.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_187 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_179: Arc<Vec<Tstrata_types_Value>>;
let mut t_180: u8;
let mut t_182: u64;
let mut t_183: u64;
let mut t_186: Tstrata_types_Value;
v_179 = __f0.clone();
t_180 = 0u8;
t_182 = 0u64;
t_183 = (v_179.len() as u64);
'l_L_184: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
let mut t_181: Tstrata_types_Value;
let mut t_185: u8;
if ((((t_182) >= (t_183)) as u8)) != 0 {
break 'l_L_184;
} else {
}
t_181 = v_179[__nm_ix(t_182)].clone();
t_185 = k_strata_types_Value_eq_f48447d0_u(t_181, v_151.clone());
t_180 = ((t_180) | (t_185));
t_182 = (t_182).wrapping_add(1u64);
}
t_186 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_180)) };
r_187 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_186)) };
}
_ => {
let mut t_170: Tstrata_types_EvalError;
t_170 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t7e15593219a5c010(), v_153);
r_187 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_170)) };
}
}
}
r_188 = r_187;
}
r_190 = r_188;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_189: Tstrata_types_EvalError;
v_189 = __f0;
r_190 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_189)) };
}
_ => {
__nm_trap();
}
}
}
r_192 = r_190;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_191: Tstrata_types_EvalError;
v_191 = __f0;
r_192 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_191)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_192;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o4(mut v_206: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_207: Tstrata_types_Result_862bda5f;
let mut r_228: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_207 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_206, a1);
{ let __nm_s = t_207;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_208: Tstrata_types_Value;
let mut r_226: Tstrata_types_Result_862bda5f;
v_208 = __f0;
{ let __nm_s = v_208.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_226 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_213: Arc<String>;
let mut t_214: Arc<Vec<u32>>;
let mut t_215: Big;
let mut t_216: i64;
let mut t_217: Tstrata_types_Value;
v_213 = __f0.clone();
t_214 = k_std_str_chars_34ebed42(v_213);
t_215 = __nm_bofu(((({t_214}.len() as u64)) as u128));
if (((__nm_blt(t_215.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_215.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_216 = ((__nm_btos(t_215)) as i64);
t_217 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_216)) };
r_226 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_217)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_222: Arc<Vec<Tstrata_types_Value>>;
let mut t_223: Big;
let mut t_224: i64;
let mut t_225: Tstrata_types_Value;
v_222 = __f0.clone();
t_223 = __nm_bofu(((({v_222}.len() as u64)) as u128));
if (((__nm_blt(t_223.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_223.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_224 = ((__nm_btos(t_223)) as i64);
t_225 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_224)) };
r_226 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_225)) };
}
_ => {
let mut t_210: Tstrata_types_EvalError;
t_210 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tdaa18e78549b2fe7(), v_208);
r_226 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_210)) };
}
}
}
r_228 = r_226;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_227: Tstrata_types_EvalError;
v_227 = __f0;
r_228 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_227)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_228;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o5(mut v_229: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_230: Tstrata_types_Result_862bda5f;
let mut r_247: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_230 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_229, a1);
{ let __nm_s = t_230;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_231: Tstrata_types_Value;
let mut r_245: Tstrata_types_Result_862bda5f;
v_231 = __f0;
{ let __nm_s = v_231.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_245 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Tstrata_types_Value;
v_236 = __f0.clone();
t_237 = k_std_str_to_lowercase_dad1948f(v_236);
t_238 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_237)) };
r_245 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_238)) };
}
_ => {
let mut t_233: Tstrata_types_EvalError;
t_233 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t36dcc78845bf56a2(), v_231);
r_245 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_233)) };
}
}
}
r_247 = r_245;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_246: Tstrata_types_EvalError;
v_246 = __f0;
r_247 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_246)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_247;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o6(mut v_248: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_249: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_250: Tstrata_types_Result_862bda5f;
let mut r_305: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_250 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_248, a1.clone());
{ let __nm_s = t_250;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_251: Tstrata_types_Value;
let mut t_252: Tstrata_types_Result_862bda5f;
let mut r_303: Tstrata_types_Result_862bda5f;
v_251 = __f0;
t_252 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_249, a1);
{ let __nm_s = t_252;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_253: Tstrata_types_Value;
let mut r_260: u8;
let mut r_267: u8;
let mut t_268: u8;
let mut r_301: Tstrata_types_Result_862bda5f;
v_253 = __f0;
{ let __nm_s = v_251.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_260 = 1u8;
}
_ => {
r_260 = 0u8;
}
}
}
{ let __nm_s = v_253.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_267 = 1u8;
}
_ => {
r_267 = 0u8;
}
}
}
t_268 = ((r_260) | (r_267));
if (t_268) != 0 {
r_301 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_300: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_251.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_300 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_273: Arc<String>;
let mut r_287: Tstrata_types_Result_862bda5f;
v_273 = __f0.clone();
{ let __nm_s = v_253;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_287 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_278: Arc<String>;
let mut t_279: u8;
let mut t_280: Tstrata_types_Value;
v_278 = __f0;
t_279 = k_std_str_contains_d3ca5232_u(v_273, v_278);
t_280 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_279)) };
r_287 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_280)) };
}
_ => {
let mut t_275: Tstrata_types_EvalError;
t_275 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t4baf4c15162fbb2b(), v_251);
r_287 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_275)) };
}
}
}
r_300 = r_287;
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_292: Arc<Vec<Tstrata_types_Value>>;
let mut t_293: u8;
let mut t_295: u64;
let mut t_296: u64;
let mut t_299: Tstrata_types_Value;
v_292 = __f0.clone();
t_293 = 0u8;
t_295 = 0u64;
t_296 = (v_292.len() as u64);
'l_L_297: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
let mut t_294: Tstrata_types_Value;
let mut t_298: u8;
if ((((t_295) >= (t_296)) as u8)) != 0 {
break 'l_L_297;
} else {
}
t_294 = v_292[__nm_ix(t_295)].clone();
t_298 = k_strata_types_Value_eq_f48447d0_u(t_294, v_253.clone());
t_293 = ((t_293) | (t_298));
t_295 = (t_295).wrapping_add(1u64);
}
t_299 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_293)) };
r_300 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_299)) };
}
_ => {
let mut t_270: Tstrata_types_EvalError;
t_270 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t4baf4c15162fbb2b(), v_251);
r_300 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_270)) };
}
}
}
r_301 = r_300;
}
r_303 = r_301;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_302: Tstrata_types_EvalError;
v_302 = __f0;
r_303 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_302)) };
}
_ => {
__nm_trap();
}
}
}
r_305 = r_303;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_304: Tstrata_types_EvalError;
v_304 = __f0;
r_305 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_304)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_305;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o7(mut v_306: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_307: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_308: Tstrata_types_Result_862bda5f;
let mut r_357: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_308 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_306, a1.clone());
{ let __nm_s = t_308;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_309: Tstrata_types_Value;
let mut t_310: Tstrata_types_Result_862bda5f;
let mut r_355: Tstrata_types_Result_862bda5f;
v_309 = __f0;
t_310 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_307, a1);
{ let __nm_s = t_310;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_311: Tstrata_types_Value;
let mut r_318: u8;
let mut r_325: u8;
let mut t_326: u8;
let mut r_353: Tstrata_types_Result_862bda5f;
v_311 = __f0;
{ let __nm_s = v_309.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_318 = 1u8;
}
_ => {
r_318 = 0u8;
}
}
}
{ let __nm_s = v_311.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_325 = 1u8;
}
_ => {
r_325 = 0u8;
}
}
}
t_326 = ((r_318) | (r_325));
if (t_326) != 0 {
r_353 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_352: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_309.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_352 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_331: Arc<String>;
let mut r_345: Tstrata_types_Result_862bda5f;
v_331 = __f0.clone();
{ let __nm_s = v_311;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_345 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_336: Arc<String>;
let mut t_337: u8;
let mut t_338: Tstrata_types_Value;
v_336 = __f0;
t_337 = k_std_str_starts_with_27c40306_u(v_331, v_336);
t_338 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_337)) };
r_345 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_338)) };
}
_ => {
let mut t_333: Tstrata_types_EvalError;
t_333 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tf8052105d22ab7c5(), v_309);
r_345 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_333)) };
}
}
}
r_352 = r_345;
}
_ => {
let mut t_328: Tstrata_types_EvalError;
t_328 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tf8052105d22ab7c5(), v_309);
r_352 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_328)) };
}
}
}
r_353 = r_352;
}
r_355 = r_353;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_354: Tstrata_types_EvalError;
v_354 = __f0;
r_355 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_354)) };
}
_ => {
__nm_trap();
}
}
}
r_357 = r_355;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_356: Tstrata_types_EvalError;
v_356 = __f0;
r_357 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_356)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_357;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o8(mut v_358: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_359: Tstrata_types_Result_862bda5f;
let mut r_376: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_359 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_358, a1);
{ let __nm_s = t_359;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_360: Tstrata_types_Value;
let mut r_374: Tstrata_types_Result_862bda5f;
v_360 = __f0;
{ let __nm_s = v_360.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_374 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_365: Arc<String>;
let mut t_366: u8;
let mut t_367: Tstrata_types_Value;
v_365 = __f0.clone();
t_366 = k_strata_kernel_model_core_tenant_rule_lan_138d018c(v_365);
t_367 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_366)) };
r_374 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_367)) };
}
_ => {
let mut t_362: Tstrata_types_EvalError;
t_362 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t525b8a727ecb8f16(), v_360);
r_374 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_362)) };
}
}
}
r_376 = r_374;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_375: Tstrata_types_EvalError;
v_375 = __f0;
r_376 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_375)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_376;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o9(mut v_377: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_378: Tstrata_types_Result_862bda5f;
let mut r_395: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_378 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_377, a1);
{ let __nm_s = t_378;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_379: Tstrata_types_Value;
let mut r_393: Tstrata_types_Result_862bda5f;
v_379 = __f0;
{ let __nm_s = v_379.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_393 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_384: Arc<String>;
let mut t_385: i64;
let mut t_386: Tstrata_types_Value;
v_384 = __f0.clone();
t_385 = k_strata_kernel_model_core_tenant_rule_lan_f87ea597(v_384);
t_386 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_385)) };
r_393 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_386)) };
}
_ => {
let mut t_381: Tstrata_types_EvalError;
t_381 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tc010e61e87718a88(), v_379);
r_393 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_381)) };
}
}
}
r_395 = r_393;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_394: Tstrata_types_EvalError;
v_394 = __f0;
r_395 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_394)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_395;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_87621417(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_47d36745;
let mut r_4: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(a0);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_1: Tstrata_types_Expr;
v_1 = __f0;
r_4 = k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u(v_1, t_0.f_1);
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_2: Arc<String>;
let mut t_3: Tstrata_types_Result_51e0da99;
v_2 = __f0;
t_3 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_2)) };
r_4 = Tstd_Tuple2_47d36745 { f_0: t_3, f_1: t_0.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_8b60def1(mut a0: u32) -> u8 {
return k_std_char_is_emoji_b0a07d4f(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_8d466fb3(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_47d36745;
let mut r_6: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(a0);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_1: Tstrata_types_Expr;
let mut t_2: Arc<Vec<Tstrata_types_Expr>>;
let mut t_3: Arc<Vec<Tstrata_types_Expr>>;
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_8d466fb3_kb661ee3f();
t_3 = { let mut __t = t_2; let __v = v_1; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_1", &mut __t, __v); __t };
r_6 = k_strata_kernel_model_core_tenant_rule_lan_ab6e16ed_u(t_3, t_0.f_1);
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_4: Arc<String>;
let mut t_5: Tstrata_types_Result_51e0da99;
v_4 = __f0;
t_5 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_4)) };
r_6 = Tstd_Tuple2_47d36745 { f_0: t_5, f_1: t_0.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_model_core_tenant_rule_lan_8d466fb3_kb661ee3f__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_8d466fb3_kb661ee3f() -> Arc<Vec<Tstrata_types_Expr>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_8d466fb3_kb661ee3f, k_strata_kernel_model_core_tenant_rule_lan_8d466fb3_kb661ee3f__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_97668a25;
let mut r_592: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b(a0);
{ let __nm_s = t_0.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_Result_51e0da99;
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_2 = k_strata_kernel_debug_option_ebf99868_u(t_1, t_0.f_0);
t_3 = __nm_cat(__nm_tcd5b00ad18fbf70a(), &*{t_2});
t_4 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_3)) };
r_592 = Tstd_Tuple2_47d36745 { f_0: t_4, f_1: t_0.f_1 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_5: Tstrata_kernel_model_core_tenant_rule_language_Token;
v_5 = __f0.clone();
r_592 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o0(v_5, t_0);
}
_ => {
__nm_trap();
}
}
}
return r_592;
}

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0__nm_init() -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Value;
let mut t_1: Tstrata_types_Expr;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(0u8)) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_1)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0() -> Tstrata_types_Result_51e0da99 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0, k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440__nm_init() -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Value;
let mut t_1: Tstrata_types_Expr;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_1)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440() -> Tstrata_types_Result_51e0da99 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440, k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620__nm_init() -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Expr;
t_0 = __nm_c8980303cc5222626();
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620() -> Tstrata_types_Result_51e0da99 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620, k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1__nm_init() -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Value;
let mut t_1: Tstrata_types_Expr;
t_0 = __nm_c053eefea213274eb();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_1)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1() -> Tstrata_types_Result_51e0da99 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1, k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(__nm_tb0e594b20600194f())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0() -> Tstrata_types_Result_51e0da99 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0, k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab__nm_init() -> Arc<Vec<Tstrata_types_Value>> {
return Arc::new(Vec::<Tstrata_types_Value>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab() -> Arc<Vec<Tstrata_types_Value>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab, k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a__nm_init() -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Expr;
t_0 = __nm_cd73a0f4de3d891cc();
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a() -> Tstrata_types_Result_51e0da99 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a, k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o0(mut v_5: Tstrata_kernel_model_core_tenant_rule_language_Token, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut r_591: Tstd_Tuple2_47d36745;
let mut r_592: Tstd_Tuple2_47d36745;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
let mut v_6: Arc<String>;
v_6 = __f0;
r_591 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o1(v_6, t_0);
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
let mut v_562: i64;
let mut t_563: Tstrata_types_Value;
let mut t_564: Tstrata_types_Expr;
let mut t_565: Tstrata_types_Result_51e0da99;
v_562 = __f0;
t_563 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_562)) };
t_564 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_563)) };
t_565 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_564)) };
r_591 = Tstd_Tuple2_47d36745 { f_0: t_565, f_1: t_0.f_1 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
let mut v_566: Arc<String>;
let mut t_567: Tstrata_types_Value;
let mut t_568: Tstrata_types_Expr;
let mut t_569: Tstrata_types_Result_51e0da99;
v_566 = __f0;
t_567 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_566)) };
t_568 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_567)) };
t_569 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_568)) };
r_591 = Tstd_Tuple2_47d36745 { f_0: t_569, f_1: t_0.f_1 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
let mut v_570: Arc<String>;
v_570 = __f0;
r_591 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o44(v_570, t_0);
}
_ => {
__nm_trap();
}
}
}
r_592 = r_591;
return r_592;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o1(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_7: u8;
let mut r_561: Tstd_Tuple2_47d36745;
let mut r_591: Tstd_Tuple2_47d36745;
t_7 = __nm_seq(&*{v_6.as_str()}, &*{"true"});
if (t_7) != 0 {
let mut t_8: Tstrata_types_Result_51e0da99;
t_8 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440();
r_561 = Tstd_Tuple2_47d36745 { f_0: t_8, f_1: t_0.f_1 };
} else {
r_561 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o2(v_6, t_0);
}
r_591 = r_561;
return r_591;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o10(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_54: u8;
let mut r_554: Tstd_Tuple2_47d36745;
let mut r_555: Tstd_Tuple2_47d36745;
t_54 = __nm_seq(&*{v_6.as_str()}, &*{"record"});
if (t_54) != 0 {
r_554 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o11(t_0);
} else {
r_554 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o12(v_6, t_0);
}
r_555 = r_554;
return r_555;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o11(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_55: Tstd_Tuple2_39acfd07;
let mut r_77: Tstd_Tuple2_47d36745;
let mut r_554: Tstd_Tuple2_47d36745;
t_55 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t3a586aaa070548f1());
{ let __nm_s = t_55.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_57: Tstd_Tuple2_9214bf06;
let mut r_74: Tstd_Tuple2_47d36745;
t_57 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_55.f_1);
{ let __nm_s = t_57.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_58: Arc<String>;
let mut t_59: Tstd_Tuple2_ba8de39a;
let mut r_71: Tstd_Tuple2_47d36745;
v_58 = __f0;
t_59 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_57.f_1, __nm_t3a586aaa070548f1());
if (t_59.f_0) != 0 {
let mut t_60: Tstd_Tuple2_9214bf06;
let mut r_67: Tstd_Tuple2_47d36745;
t_60 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_59.f_1);
{ let __nm_s = t_60.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_61: Arc<String>;
let mut t_62: Tstrata_types_Scope;
let mut t_63: Tstrata_types_Expr;
let mut t_64: Tstrata_types_Result_51e0da99;
v_61 = __f0;
t_62 = __nm_c3009ab5c1d86c946();
t_63 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(t_62, v_58, v_61)) };
t_64 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_63)) };
r_67 = Tstd_Tuple2_47d36745 { f_0: t_64, f_1: t_60.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_65: Arc<String>;
let mut t_66: Tstrata_types_Result_51e0da99;
v_65 = __f0;
t_66 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_65)) };
r_67 = Tstd_Tuple2_47d36745 { f_0: t_66, f_1: t_60.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_67;
} else {
let mut t_68: Tstrata_types_Scope;
let mut t_69: Tstrata_types_Expr;
let mut t_70: Tstrata_types_Result_51e0da99;
t_68 = __nm_c3009ab5c1d86c946();
t_69 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_68, v_58)) };
t_70 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_69)) };
r_71 = Tstd_Tuple2_47d36745 { f_0: t_70, f_1: t_59.f_1 };
}
r_74 = r_71;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_72: Arc<String>;
let mut t_73: Tstrata_types_Result_51e0da99;
v_72 = __f0;
t_73 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_72)) };
r_74 = Tstd_Tuple2_47d36745 { f_0: t_73, f_1: t_57.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_74;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_75: Arc<String>;
let mut t_76: Tstrata_types_Result_51e0da99;
v_75 = __f0;
t_76 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_75)) };
r_77 = Tstd_Tuple2_47d36745 { f_0: t_76, f_1: t_55.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_554 = r_77;
return r_554;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o12(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_78: u8;
let mut r_553: Tstd_Tuple2_47d36745;
let mut r_554: Tstd_Tuple2_47d36745;
t_78 = __nm_seq(&*{v_6.as_str()}, &*{"old"});
if (t_78) != 0 {
r_553 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o13(t_0);
} else {
r_553 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o14(v_6, t_0);
}
r_554 = r_553;
return r_554;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o13(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_79: Tstd_Tuple2_39acfd07;
let mut r_101: Tstd_Tuple2_47d36745;
let mut r_553: Tstd_Tuple2_47d36745;
t_79 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t3a586aaa070548f1());
{ let __nm_s = t_79.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_81: Tstd_Tuple2_9214bf06;
let mut r_98: Tstd_Tuple2_47d36745;
t_81 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_79.f_1);
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_82: Arc<String>;
let mut t_83: Tstd_Tuple2_ba8de39a;
let mut r_95: Tstd_Tuple2_47d36745;
v_82 = __f0;
t_83 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_81.f_1, __nm_t3a586aaa070548f1());
if (t_83.f_0) != 0 {
let mut t_84: Tstd_Tuple2_9214bf06;
let mut r_91: Tstd_Tuple2_47d36745;
t_84 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_83.f_1);
{ let __nm_s = t_84.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_85: Arc<String>;
let mut t_86: Tstrata_types_Scope;
let mut t_87: Tstrata_types_Expr;
let mut t_88: Tstrata_types_Result_51e0da99;
v_85 = __f0;
t_86 = __nm_ce3e8b2ff318e336f();
t_87 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(t_86, v_82, v_85)) };
t_88 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_87)) };
r_91 = Tstd_Tuple2_47d36745 { f_0: t_88, f_1: t_84.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_89: Arc<String>;
let mut t_90: Tstrata_types_Result_51e0da99;
v_89 = __f0;
t_90 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_89)) };
r_91 = Tstd_Tuple2_47d36745 { f_0: t_90, f_1: t_84.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_91;
} else {
let mut t_92: Tstrata_types_Scope;
let mut t_93: Tstrata_types_Expr;
let mut t_94: Tstrata_types_Result_51e0da99;
t_92 = __nm_ce3e8b2ff318e336f();
t_93 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_92, v_82)) };
t_94 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_93)) };
r_95 = Tstd_Tuple2_47d36745 { f_0: t_94, f_1: t_83.f_1 };
}
r_98 = r_95;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_96: Arc<String>;
let mut t_97: Tstrata_types_Result_51e0da99;
v_96 = __f0;
t_97 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_96)) };
r_98 = Tstd_Tuple2_47d36745 { f_0: t_97, f_1: t_81.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Tstrata_types_Result_51e0da99;
v_99 = __f0;
t_100 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_99)) };
r_101 = Tstd_Tuple2_47d36745 { f_0: t_100, f_1: t_79.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_553 = r_101;
return r_553;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o14(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_102: u8;
let mut r_552: Tstd_Tuple2_47d36745;
let mut r_553: Tstd_Tuple2_47d36745;
t_102 = __nm_seq(&*{v_6.as_str()}, &*{"new"});
if (t_102) != 0 {
r_552 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o15(t_0);
} else {
r_552 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o16(v_6, t_0);
}
r_553 = r_552;
return r_553;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o15(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_103: Tstd_Tuple2_39acfd07;
let mut r_125: Tstd_Tuple2_47d36745;
let mut r_552: Tstd_Tuple2_47d36745;
t_103 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t3a586aaa070548f1());
{ let __nm_s = t_103.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_105: Tstd_Tuple2_9214bf06;
let mut r_122: Tstd_Tuple2_47d36745;
t_105 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_103.f_1);
{ let __nm_s = t_105.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_106: Arc<String>;
let mut t_107: Tstd_Tuple2_ba8de39a;
let mut r_119: Tstd_Tuple2_47d36745;
v_106 = __f0;
t_107 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_105.f_1, __nm_t3a586aaa070548f1());
if (t_107.f_0) != 0 {
let mut t_108: Tstd_Tuple2_9214bf06;
let mut r_115: Tstd_Tuple2_47d36745;
t_108 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_107.f_1);
{ let __nm_s = t_108.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_109: Arc<String>;
let mut t_110: Tstrata_types_Scope;
let mut t_111: Tstrata_types_Expr;
let mut t_112: Tstrata_types_Result_51e0da99;
v_109 = __f0;
t_110 = __nm_c759e092d0fd62cce();
t_111 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(t_110, v_106, v_109)) };
t_112 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_111)) };
r_115 = Tstd_Tuple2_47d36745 { f_0: t_112, f_1: t_108.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_113: Arc<String>;
let mut t_114: Tstrata_types_Result_51e0da99;
v_113 = __f0;
t_114 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_113)) };
r_115 = Tstd_Tuple2_47d36745 { f_0: t_114, f_1: t_108.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_115;
} else {
let mut t_116: Tstrata_types_Scope;
let mut t_117: Tstrata_types_Expr;
let mut t_118: Tstrata_types_Result_51e0da99;
t_116 = __nm_c759e092d0fd62cce();
t_117 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_116, v_106)) };
t_118 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_117)) };
r_119 = Tstd_Tuple2_47d36745 { f_0: t_118, f_1: t_107.f_1 };
}
r_122 = r_119;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_120: Arc<String>;
let mut t_121: Tstrata_types_Result_51e0da99;
v_120 = __f0;
t_121 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_120)) };
r_122 = Tstd_Tuple2_47d36745 { f_0: t_121, f_1: t_105.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_122;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_123: Arc<String>;
let mut t_124: Tstrata_types_Result_51e0da99;
v_123 = __f0;
t_124 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_123)) };
r_125 = Tstd_Tuple2_47d36745 { f_0: t_124, f_1: t_103.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_552 = r_125;
return r_552;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o16(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_126: u8;
let mut r_551: Tstd_Tuple2_47d36745;
let mut r_552: Tstd_Tuple2_47d36745;
t_126 = __nm_seq(&*{v_6.as_str()}, &*{"time"});
if (t_126) != 0 {
let mut t_127: Tstd_Tuple2_9bdd9158;
let mut r_134: Tstd_Tuple2_47d36745;
t_127 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f(t_0.f_1);
{ let __nm_s = t_127.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
let mut v_128: i64;
let mut t_129: Tstrata_types_Value;
let mut t_130: Tstrata_types_Expr;
let mut t_131: Tstrata_types_Result_51e0da99;
v_128 = __f0;
t_129 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_128)) };
t_130 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_129)) };
t_131 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_130)) };
r_134 = Tstd_Tuple2_47d36745 { f_0: t_131, f_1: t_127.f_1 };
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
let mut v_132: Arc<String>;
let mut t_133: Tstrata_types_Result_51e0da99;
v_132 = __f0;
t_133 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_132)) };
r_134 = Tstd_Tuple2_47d36745 { f_0: t_133, f_1: t_127.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_551 = r_134;
} else {
r_551 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o17(v_6, t_0);
}
r_552 = r_551;
return r_552;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o17(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_135: u8;
let mut r_550: Tstd_Tuple2_47d36745;
let mut r_551: Tstd_Tuple2_47d36745;
t_135 = __nm_seq(&*{v_6.as_str()}, &*{"ref"});
if (t_135) != 0 {
r_550 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o18(t_0);
} else {
r_550 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o19(v_6, t_0);
}
r_551 = r_550;
return r_551;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o18(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_136: Tstd_Tuple2_9bdd9158;
let mut r_149: Tstd_Tuple2_47d36745;
let mut r_550: Tstd_Tuple2_47d36745;
t_136 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f(t_0.f_1);
{ let __nm_s = t_136.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
let mut v_137: i64;
let mut t_138: u8;
let mut r_146: Tstd_Tuple2_47d36745;
v_137 = __f0;
t_138 = (((v_137) >= ((0u64 as i64))) as u8);
if (t_138) != 0 {
let mut t_139: Big;
let mut t_140: u64;
let mut t_141: Tstrata_types_RecordId;
let mut t_142: Tstrata_types_Value;
let mut t_143: Tstrata_types_Expr;
let mut t_144: Tstrata_types_Result_51e0da99;
t_139 = __nm_bofs(((v_137) as i128));
if (((__nm_blt(t_139.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_139.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.primary", &*{"u64 out of range"});
} else {
}
t_140 = ((__nm_btos(t_139)) as u64);
t_141 = Tstrata_types_RecordId { f_0: t_140 };
t_142 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_141)) };
t_143 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_142)) };
t_144 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_143)) };
r_146 = Tstd_Tuple2_47d36745 { f_0: t_144, f_1: t_136.f_1 };
} else {
let mut t_145: Tstrata_types_Result_51e0da99;
t_145 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0();
r_146 = Tstd_Tuple2_47d36745 { f_0: t_145, f_1: t_136.f_1 };
}
r_149 = r_146;
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
let mut v_147: Arc<String>;
let mut t_148: Tstrata_types_Result_51e0da99;
v_147 = __f0;
t_148 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_147)) };
r_149 = Tstd_Tuple2_47d36745 { f_0: t_148, f_1: t_136.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_550 = r_149;
return r_550;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o19(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_150: u8;
let mut r_549: Tstd_Tuple2_47d36745;
let mut r_550: Tstd_Tuple2_47d36745;
t_150 = __nm_seq(&*{v_6.as_str()}, &*{"is_null"});
if (t_150) != 0 {
r_549 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o20(t_0);
} else {
r_549 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o21(v_6, t_0);
}
r_550 = r_549;
return r_550;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o2(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_9: u8;
let mut r_560: Tstd_Tuple2_47d36745;
let mut r_561: Tstd_Tuple2_47d36745;
t_9 = __nm_seq(&*{v_6.as_str()}, &*{"false"});
if (t_9) != 0 {
let mut t_10: Tstrata_types_Result_51e0da99;
t_10 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0();
r_560 = Tstd_Tuple2_47d36745 { f_0: t_10, f_1: t_0.f_1 };
} else {
r_560 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o3(v_6, t_0);
}
r_561 = r_560;
return r_561;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o20(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_151: Tstd_Tuple2_39acfd07;
let mut r_167: Tstd_Tuple2_47d36745;
let mut r_549: Tstd_Tuple2_47d36745;
t_151 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_151.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_153: Tstd_Tuple2_47d36745;
let mut r_164: Tstd_Tuple2_47d36745;
t_153 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_151.f_1);
{ let __nm_s = t_153.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_154: Tstrata_types_Expr;
let mut t_155: Tstd_Tuple2_39acfd07;
let mut r_161: Tstd_Tuple2_47d36745;
v_154 = __f0;
t_155 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_153.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_155.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_157: Tstrata_types_Expr;
let mut t_158: Tstrata_types_Result_51e0da99;
t_157 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_154)) };
t_158 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_157)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_158, f_1: t_155.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_159: Arc<String>;
let mut t_160: Tstrata_types_Result_51e0da99;
v_159 = __f0;
t_160 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_159)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_160, f_1: t_155.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_164 = r_161;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_162: Arc<String>;
let mut t_163: Tstrata_types_Result_51e0da99;
v_162 = __f0;
t_163 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_162)) };
r_164 = Tstd_Tuple2_47d36745 { f_0: t_163, f_1: t_153.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_167 = r_164;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_165: Arc<String>;
let mut t_166: Tstrata_types_Result_51e0da99;
v_165 = __f0;
t_166 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_165)) };
r_167 = Tstd_Tuple2_47d36745 { f_0: t_166, f_1: t_151.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_549 = r_167;
return r_549;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o21(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_168: u8;
let mut r_548: Tstd_Tuple2_47d36745;
let mut r_549: Tstd_Tuple2_47d36745;
t_168 = __nm_seq(&*{v_6.as_str()}, &*{"len"});
if (t_168) != 0 {
r_548 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o22(t_0);
} else {
r_548 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o23(v_6, t_0);
}
r_549 = r_548;
return r_549;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o22(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_169: Tstd_Tuple2_39acfd07;
let mut r_185: Tstd_Tuple2_47d36745;
let mut r_548: Tstd_Tuple2_47d36745;
t_169 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_169.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_171: Tstd_Tuple2_47d36745;
let mut r_182: Tstd_Tuple2_47d36745;
t_171 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_169.f_1);
{ let __nm_s = t_171.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_172: Tstrata_types_Expr;
let mut t_173: Tstd_Tuple2_39acfd07;
let mut r_179: Tstd_Tuple2_47d36745;
v_172 = __f0;
t_173 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_171.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_173.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_175: Tstrata_types_Expr;
let mut t_176: Tstrata_types_Result_51e0da99;
t_175 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_172)) };
t_176 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_175)) };
r_179 = Tstd_Tuple2_47d36745 { f_0: t_176, f_1: t_173.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_177: Arc<String>;
let mut t_178: Tstrata_types_Result_51e0da99;
v_177 = __f0;
t_178 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_177)) };
r_179 = Tstd_Tuple2_47d36745 { f_0: t_178, f_1: t_173.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_182 = r_179;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_180: Arc<String>;
let mut t_181: Tstrata_types_Result_51e0da99;
v_180 = __f0;
t_181 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_180)) };
r_182 = Tstd_Tuple2_47d36745 { f_0: t_181, f_1: t_171.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_185 = r_182;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_183: Arc<String>;
let mut t_184: Tstrata_types_Result_51e0da99;
v_183 = __f0;
t_184 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_183)) };
r_185 = Tstd_Tuple2_47d36745 { f_0: t_184, f_1: t_169.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_548 = r_185;
return r_548;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o23(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_186: u8;
let mut r_547: Tstd_Tuple2_47d36745;
let mut r_548: Tstd_Tuple2_47d36745;
t_186 = __nm_seq(&*{v_6.as_str()}, &*{"lower"});
if (t_186) != 0 {
r_547 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o24(t_0);
} else {
r_547 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o25(v_6, t_0);
}
r_548 = r_547;
return r_548;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o24(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_187: Tstd_Tuple2_39acfd07;
let mut r_203: Tstd_Tuple2_47d36745;
let mut r_547: Tstd_Tuple2_47d36745;
t_187 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_187.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_189: Tstd_Tuple2_47d36745;
let mut r_200: Tstd_Tuple2_47d36745;
t_189 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_187.f_1);
{ let __nm_s = t_189.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_190: Tstrata_types_Expr;
let mut t_191: Tstd_Tuple2_39acfd07;
let mut r_197: Tstd_Tuple2_47d36745;
v_190 = __f0;
t_191 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_189.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_191.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_193: Tstrata_types_Expr;
let mut t_194: Tstrata_types_Result_51e0da99;
t_193 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_190)) };
t_194 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_193)) };
r_197 = Tstd_Tuple2_47d36745 { f_0: t_194, f_1: t_191.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_195: Arc<String>;
let mut t_196: Tstrata_types_Result_51e0da99;
v_195 = __f0;
t_196 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_195)) };
r_197 = Tstd_Tuple2_47d36745 { f_0: t_196, f_1: t_191.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_200 = r_197;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_198: Arc<String>;
let mut t_199: Tstrata_types_Result_51e0da99;
v_198 = __f0;
t_199 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_198)) };
r_200 = Tstd_Tuple2_47d36745 { f_0: t_199, f_1: t_189.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_203 = r_200;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_201: Arc<String>;
let mut t_202: Tstrata_types_Result_51e0da99;
v_201 = __f0;
t_202 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_201)) };
r_203 = Tstd_Tuple2_47d36745 { f_0: t_202, f_1: t_187.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_547 = r_203;
return r_547;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o25(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_204: u8;
let mut r_546: Tstd_Tuple2_47d36745;
let mut r_547: Tstd_Tuple2_47d36745;
t_204 = __nm_seq(&*{v_6.as_str()}, &*{"contains"});
if (t_204) != 0 {
r_546 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o26(t_0);
} else {
r_546 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o27(v_6, t_0);
}
r_547 = r_546;
return r_547;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o26(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_205: Tstd_Tuple2_39acfd07;
let mut r_231: Tstd_Tuple2_47d36745;
let mut r_546: Tstd_Tuple2_47d36745;
t_205 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_205.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_207: Tstd_Tuple2_47d36745;
let mut r_228: Tstd_Tuple2_47d36745;
t_207 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_205.f_1);
{ let __nm_s = t_207.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_208: Tstrata_types_Expr;
let mut t_209: Tstd_Tuple2_39acfd07;
let mut r_225: Tstd_Tuple2_47d36745;
v_208 = __f0;
t_209 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_207.f_1, __nm_tfefbd9946477318f());
{ let __nm_s = t_209.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_211: Tstd_Tuple2_47d36745;
let mut r_222: Tstd_Tuple2_47d36745;
t_211 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_209.f_1);
{ let __nm_s = t_211.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_212: Tstrata_types_Expr;
let mut t_213: Tstd_Tuple2_39acfd07;
let mut r_219: Tstd_Tuple2_47d36745;
v_212 = __f0;
t_213 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_211.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_213.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_215: Tstrata_types_Expr;
let mut t_216: Tstrata_types_Result_51e0da99;
t_215 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_208, v_212)) };
t_216 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_215)) };
r_219 = Tstd_Tuple2_47d36745 { f_0: t_216, f_1: t_213.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_217: Arc<String>;
let mut t_218: Tstrata_types_Result_51e0da99;
v_217 = __f0;
t_218 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_217)) };
r_219 = Tstd_Tuple2_47d36745 { f_0: t_218, f_1: t_213.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_222 = r_219;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_220: Arc<String>;
let mut t_221: Tstrata_types_Result_51e0da99;
v_220 = __f0;
t_221 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_220)) };
r_222 = Tstd_Tuple2_47d36745 { f_0: t_221, f_1: t_211.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_225 = r_222;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_223: Arc<String>;
let mut t_224: Tstrata_types_Result_51e0da99;
v_223 = __f0;
t_224 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_223)) };
r_225 = Tstd_Tuple2_47d36745 { f_0: t_224, f_1: t_209.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_228 = r_225;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_226: Arc<String>;
let mut t_227: Tstrata_types_Result_51e0da99;
v_226 = __f0;
t_227 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_226)) };
r_228 = Tstd_Tuple2_47d36745 { f_0: t_227, f_1: t_207.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_231 = r_228;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_229: Arc<String>;
let mut t_230: Tstrata_types_Result_51e0da99;
v_229 = __f0;
t_230 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_229)) };
r_231 = Tstd_Tuple2_47d36745 { f_0: t_230, f_1: t_205.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_546 = r_231;
return r_546;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o27(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_232: u8;
let mut r_545: Tstd_Tuple2_47d36745;
let mut r_546: Tstd_Tuple2_47d36745;
t_232 = __nm_seq(&*{v_6.as_str()}, &*{"starts_with"});
if (t_232) != 0 {
r_545 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o28(t_0);
} else {
r_545 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o29(v_6, t_0);
}
r_546 = r_545;
return r_546;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o28(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_233: Tstd_Tuple2_39acfd07;
let mut r_259: Tstd_Tuple2_47d36745;
let mut r_545: Tstd_Tuple2_47d36745;
t_233 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_233.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_235: Tstd_Tuple2_47d36745;
let mut r_256: Tstd_Tuple2_47d36745;
t_235 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_233.f_1);
{ let __nm_s = t_235.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_236: Tstrata_types_Expr;
let mut t_237: Tstd_Tuple2_39acfd07;
let mut r_253: Tstd_Tuple2_47d36745;
v_236 = __f0;
t_237 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_235.f_1, __nm_tfefbd9946477318f());
{ let __nm_s = t_237.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_239: Tstd_Tuple2_47d36745;
let mut r_250: Tstd_Tuple2_47d36745;
t_239 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_237.f_1);
{ let __nm_s = t_239.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_240: Tstrata_types_Expr;
let mut t_241: Tstd_Tuple2_39acfd07;
let mut r_247: Tstd_Tuple2_47d36745;
v_240 = __f0;
t_241 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_239.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_241.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_243: Tstrata_types_Expr;
let mut t_244: Tstrata_types_Result_51e0da99;
t_243 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_236, v_240)) };
t_244 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_243)) };
r_247 = Tstd_Tuple2_47d36745 { f_0: t_244, f_1: t_241.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_245: Arc<String>;
let mut t_246: Tstrata_types_Result_51e0da99;
v_245 = __f0;
t_246 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_245)) };
r_247 = Tstd_Tuple2_47d36745 { f_0: t_246, f_1: t_241.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_250 = r_247;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_248: Arc<String>;
let mut t_249: Tstrata_types_Result_51e0da99;
v_248 = __f0;
t_249 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_248)) };
r_250 = Tstd_Tuple2_47d36745 { f_0: t_249, f_1: t_239.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_253 = r_250;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_251: Arc<String>;
let mut t_252: Tstrata_types_Result_51e0da99;
v_251 = __f0;
t_252 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_251)) };
r_253 = Tstd_Tuple2_47d36745 { f_0: t_252, f_1: t_237.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_256 = r_253;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_254: Arc<String>;
let mut t_255: Tstrata_types_Result_51e0da99;
v_254 = __f0;
t_255 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_254)) };
r_256 = Tstd_Tuple2_47d36745 { f_0: t_255, f_1: t_235.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_259 = r_256;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_257: Arc<String>;
let mut t_258: Tstrata_types_Result_51e0da99;
v_257 = __f0;
t_258 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_257)) };
r_259 = Tstd_Tuple2_47d36745 { f_0: t_258, f_1: t_233.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_545 = r_259;
return r_545;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o29(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_260: u8;
let mut r_544: Tstd_Tuple2_47d36745;
let mut r_545: Tstd_Tuple2_47d36745;
t_260 = __nm_seq(&*{v_6.as_str()}, &*{"is_slug"});
if (t_260) != 0 {
r_544 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o30(t_0);
} else {
r_544 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o31(v_6, t_0);
}
r_545 = r_544;
return r_545;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o3(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_11: u8;
let mut r_559: Tstd_Tuple2_47d36745;
let mut r_560: Tstd_Tuple2_47d36745;
t_11 = __nm_seq(&*{v_6.as_str()}, &*{"null"});
if (t_11) != 0 {
let mut t_12: Tstrata_types_Result_51e0da99;
t_12 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1();
r_559 = Tstd_Tuple2_47d36745 { f_0: t_12, f_1: t_0.f_1 };
} else {
r_559 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o4(v_6, t_0);
}
r_560 = r_559;
return r_560;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o30(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_261: Tstd_Tuple2_39acfd07;
let mut r_277: Tstd_Tuple2_47d36745;
let mut r_544: Tstd_Tuple2_47d36745;
t_261 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_261.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_263: Tstd_Tuple2_47d36745;
let mut r_274: Tstd_Tuple2_47d36745;
t_263 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_261.f_1);
{ let __nm_s = t_263.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_264: Tstrata_types_Expr;
let mut t_265: Tstd_Tuple2_39acfd07;
let mut r_271: Tstd_Tuple2_47d36745;
v_264 = __f0;
t_265 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_263.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_265.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_267: Tstrata_types_Expr;
let mut t_268: Tstrata_types_Result_51e0da99;
t_267 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_264)) };
t_268 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_267)) };
r_271 = Tstd_Tuple2_47d36745 { f_0: t_268, f_1: t_265.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_269: Arc<String>;
let mut t_270: Tstrata_types_Result_51e0da99;
v_269 = __f0;
t_270 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_269)) };
r_271 = Tstd_Tuple2_47d36745 { f_0: t_270, f_1: t_265.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_274 = r_271;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_272: Arc<String>;
let mut t_273: Tstrata_types_Result_51e0da99;
v_272 = __f0;
t_273 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_272)) };
r_274 = Tstd_Tuple2_47d36745 { f_0: t_273, f_1: t_263.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_277 = r_274;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_275: Arc<String>;
let mut t_276: Tstrata_types_Result_51e0da99;
v_275 = __f0;
t_276 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_275)) };
r_277 = Tstd_Tuple2_47d36745 { f_0: t_276, f_1: t_261.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_544 = r_277;
return r_544;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o31(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_278: u8;
let mut r_543: Tstd_Tuple2_47d36745;
let mut r_544: Tstd_Tuple2_47d36745;
t_278 = __nm_seq(&*{v_6.as_str()}, &*{"graphemes"});
if (t_278) != 0 {
r_543 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o32(t_0);
} else {
r_543 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o33(v_6, t_0);
}
r_544 = r_543;
return r_544;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o32(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_279: Tstd_Tuple2_39acfd07;
let mut r_295: Tstd_Tuple2_47d36745;
let mut r_543: Tstd_Tuple2_47d36745;
t_279 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_279.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_281: Tstd_Tuple2_47d36745;
let mut r_292: Tstd_Tuple2_47d36745;
t_281 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_279.f_1);
{ let __nm_s = t_281.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_282: Tstrata_types_Expr;
let mut t_283: Tstd_Tuple2_39acfd07;
let mut r_289: Tstd_Tuple2_47d36745;
v_282 = __f0;
t_283 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_281.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_283.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_285: Tstrata_types_Expr;
let mut t_286: Tstrata_types_Result_51e0da99;
t_285 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_282)) };
t_286 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_285)) };
r_289 = Tstd_Tuple2_47d36745 { f_0: t_286, f_1: t_283.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_287: Arc<String>;
let mut t_288: Tstrata_types_Result_51e0da99;
v_287 = __f0;
t_288 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_287)) };
r_289 = Tstd_Tuple2_47d36745 { f_0: t_288, f_1: t_283.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_292 = r_289;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_290: Arc<String>;
let mut t_291: Tstrata_types_Result_51e0da99;
v_290 = __f0;
t_291 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_290)) };
r_292 = Tstd_Tuple2_47d36745 { f_0: t_291, f_1: t_281.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_295 = r_292;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_293: Arc<String>;
let mut t_294: Tstrata_types_Result_51e0da99;
v_293 = __f0;
t_294 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_293)) };
r_295 = Tstd_Tuple2_47d36745 { f_0: t_294, f_1: t_279.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_543 = r_295;
return r_543;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o33(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_296: u8;
let mut r_542: Tstd_Tuple2_47d36745;
let mut r_543: Tstd_Tuple2_47d36745;
t_296 = __nm_seq(&*{v_6.as_str()}, &*{"is_emoji"});
if (t_296) != 0 {
r_542 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o34(t_0);
} else {
r_542 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o35(v_6, t_0);
}
r_543 = r_542;
return r_543;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o34(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_297: Tstd_Tuple2_39acfd07;
let mut r_313: Tstd_Tuple2_47d36745;
let mut r_542: Tstd_Tuple2_47d36745;
t_297 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_297.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_299: Tstd_Tuple2_47d36745;
let mut r_310: Tstd_Tuple2_47d36745;
t_299 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_297.f_1);
{ let __nm_s = t_299.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_300: Tstrata_types_Expr;
let mut t_301: Tstd_Tuple2_39acfd07;
let mut r_307: Tstd_Tuple2_47d36745;
v_300 = __f0;
t_301 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_299.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_301.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_303: Tstrata_types_Expr;
let mut t_304: Tstrata_types_Result_51e0da99;
t_303 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_300)) };
t_304 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_303)) };
r_307 = Tstd_Tuple2_47d36745 { f_0: t_304, f_1: t_301.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_305: Arc<String>;
let mut t_306: Tstrata_types_Result_51e0da99;
v_305 = __f0;
t_306 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_305)) };
r_307 = Tstd_Tuple2_47d36745 { f_0: t_306, f_1: t_301.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_310 = r_307;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_308: Arc<String>;
let mut t_309: Tstrata_types_Result_51e0da99;
v_308 = __f0;
t_309 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_308)) };
r_310 = Tstd_Tuple2_47d36745 { f_0: t_309, f_1: t_299.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_313 = r_310;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_311: Arc<String>;
let mut t_312: Tstrata_types_Result_51e0da99;
v_311 = __f0;
t_312 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_311)) };
r_313 = Tstd_Tuple2_47d36745 { f_0: t_312, f_1: t_297.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_542 = r_313;
return r_542;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o35(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_314: u8;
let mut r_541: Tstd_Tuple2_47d36745;
let mut r_542: Tstd_Tuple2_47d36745;
t_314 = __nm_seq(&*{v_6.as_str()}, &*{"ancestor_of"});
if (t_314) != 0 {
r_541 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o36(t_0);
} else {
r_541 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o37(v_6, t_0);
}
r_542 = r_541;
return r_542;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o36(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_315: Tstd_Tuple2_39acfd07;
let mut r_361: Tstd_Tuple2_47d36745;
let mut r_541: Tstd_Tuple2_47d36745;
t_315 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_315.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_317: Tstd_Tuple2_47d36745;
let mut r_358: Tstd_Tuple2_47d36745;
t_317 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_315.f_1);
{ let __nm_s = t_317.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_318: Tstrata_types_Expr;
let mut t_319: Tstd_Tuple2_39acfd07;
let mut r_355: Tstd_Tuple2_47d36745;
v_318 = __f0;
t_319 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_317.f_1, __nm_tfefbd9946477318f());
{ let __nm_s = t_319.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_321: Tstd_Tuple2_47d36745;
let mut r_352: Tstd_Tuple2_47d36745;
t_321 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_319.f_1);
{ let __nm_s = t_321.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_322: Tstrata_types_Expr;
let mut t_323: Tstd_Tuple2_39acfd07;
let mut r_349: Tstd_Tuple2_47d36745;
v_322 = __f0;
t_323 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_321.f_1, __nm_tfefbd9946477318f());
{ let __nm_s = t_323.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_325: Tstd_Tuple2_47d36745;
let mut r_346: Tstd_Tuple2_47d36745;
t_325 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_323.f_1);
{ let __nm_s = t_325.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_326: Tstrata_types_Expr;
let mut t_327: Tstd_Tuple2_39acfd07;
let mut r_343: Tstd_Tuple2_47d36745;
v_326 = __f0;
t_327 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_325.f_1, __nm_tfefbd9946477318f());
{ let __nm_s = t_327.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_329: Tstd_Tuple2_47d36745;
let mut r_340: Tstd_Tuple2_47d36745;
t_329 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_327.f_1);
{ let __nm_s = t_329.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_330: Tstrata_types_Expr;
let mut t_331: Tstd_Tuple2_39acfd07;
let mut r_337: Tstd_Tuple2_47d36745;
v_330 = __f0;
t_331 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_329.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_331.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_333: Tstrata_types_Expr;
let mut t_334: Tstrata_types_Result_51e0da99;
t_333 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_318, v_322, v_326, v_330)) };
t_334 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_333)) };
r_337 = Tstd_Tuple2_47d36745 { f_0: t_334, f_1: t_331.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_335: Arc<String>;
let mut t_336: Tstrata_types_Result_51e0da99;
v_335 = __f0;
t_336 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_335)) };
r_337 = Tstd_Tuple2_47d36745 { f_0: t_336, f_1: t_331.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_340 = r_337;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_338: Arc<String>;
let mut t_339: Tstrata_types_Result_51e0da99;
v_338 = __f0;
t_339 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_338)) };
r_340 = Tstd_Tuple2_47d36745 { f_0: t_339, f_1: t_329.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_343 = r_340;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_341: Arc<String>;
let mut t_342: Tstrata_types_Result_51e0da99;
v_341 = __f0;
t_342 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_341)) };
r_343 = Tstd_Tuple2_47d36745 { f_0: t_342, f_1: t_327.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_346 = r_343;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_344: Arc<String>;
let mut t_345: Tstrata_types_Result_51e0da99;
v_344 = __f0;
t_345 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_344)) };
r_346 = Tstd_Tuple2_47d36745 { f_0: t_345, f_1: t_325.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_349 = r_346;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_347: Arc<String>;
let mut t_348: Tstrata_types_Result_51e0da99;
v_347 = __f0;
t_348 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_347)) };
r_349 = Tstd_Tuple2_47d36745 { f_0: t_348, f_1: t_323.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_352 = r_349;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_350: Arc<String>;
let mut t_351: Tstrata_types_Result_51e0da99;
v_350 = __f0;
t_351 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_350)) };
r_352 = Tstd_Tuple2_47d36745 { f_0: t_351, f_1: t_321.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_355 = r_352;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_353: Arc<String>;
let mut t_354: Tstrata_types_Result_51e0da99;
v_353 = __f0;
t_354 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_353)) };
r_355 = Tstd_Tuple2_47d36745 { f_0: t_354, f_1: t_319.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_358 = r_355;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_356: Arc<String>;
let mut t_357: Tstrata_types_Result_51e0da99;
v_356 = __f0;
t_357 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_356)) };
r_358 = Tstd_Tuple2_47d36745 { f_0: t_357, f_1: t_317.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_361 = r_358;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_359: Arc<String>;
let mut t_360: Tstrata_types_Result_51e0da99;
v_359 = __f0;
t_360 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_359)) };
r_361 = Tstd_Tuple2_47d36745 { f_0: t_360, f_1: t_315.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_541 = r_361;
return r_541;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o37(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_362: u8;
let mut r_540: Tstd_Tuple2_47d36745;
let mut r_541: Tstd_Tuple2_47d36745;
t_362 = __nm_seq(&*{v_6.as_str()}, &*{"if"});
if (t_362) != 0 {
r_540 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o38(t_0);
} else {
r_540 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o39(v_6, t_0);
}
r_541 = r_540;
return r_541;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o38(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_363: Tstd_Tuple2_39acfd07;
let mut r_399: Tstd_Tuple2_47d36745;
let mut r_540: Tstd_Tuple2_47d36745;
t_363 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_363.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_365: Tstd_Tuple2_47d36745;
let mut r_396: Tstd_Tuple2_47d36745;
t_365 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_363.f_1);
{ let __nm_s = t_365.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_366: Tstrata_types_Expr;
let mut t_367: Tstd_Tuple2_39acfd07;
let mut r_393: Tstd_Tuple2_47d36745;
v_366 = __f0;
t_367 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_365.f_1, __nm_tfefbd9946477318f());
{ let __nm_s = t_367.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_369: Tstd_Tuple2_47d36745;
let mut r_390: Tstd_Tuple2_47d36745;
t_369 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_367.f_1);
{ let __nm_s = t_369.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_370: Tstrata_types_Expr;
let mut t_371: Tstd_Tuple2_39acfd07;
let mut r_387: Tstd_Tuple2_47d36745;
v_370 = __f0;
t_371 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_369.f_1, __nm_tfefbd9946477318f());
{ let __nm_s = t_371.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_373: Tstd_Tuple2_47d36745;
let mut r_384: Tstd_Tuple2_47d36745;
t_373 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_371.f_1);
{ let __nm_s = t_373.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_374: Tstrata_types_Expr;
let mut t_375: Tstd_Tuple2_39acfd07;
let mut r_381: Tstd_Tuple2_47d36745;
v_374 = __f0;
t_375 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_373.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_375.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_377: Tstrata_types_Expr;
let mut t_378: Tstrata_types_Result_51e0da99;
t_377 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_366, v_370, v_374)) };
t_378 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_377)) };
r_381 = Tstd_Tuple2_47d36745 { f_0: t_378, f_1: t_375.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_379: Arc<String>;
let mut t_380: Tstrata_types_Result_51e0da99;
v_379 = __f0;
t_380 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_379)) };
r_381 = Tstd_Tuple2_47d36745 { f_0: t_380, f_1: t_375.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_384 = r_381;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_382: Arc<String>;
let mut t_383: Tstrata_types_Result_51e0da99;
v_382 = __f0;
t_383 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_382)) };
r_384 = Tstd_Tuple2_47d36745 { f_0: t_383, f_1: t_373.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_387 = r_384;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_385: Arc<String>;
let mut t_386: Tstrata_types_Result_51e0da99;
v_385 = __f0;
t_386 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_385)) };
r_387 = Tstd_Tuple2_47d36745 { f_0: t_386, f_1: t_371.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_390 = r_387;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_388: Arc<String>;
let mut t_389: Tstrata_types_Result_51e0da99;
v_388 = __f0;
t_389 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_388)) };
r_390 = Tstd_Tuple2_47d36745 { f_0: t_389, f_1: t_369.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_393 = r_390;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_391: Arc<String>;
let mut t_392: Tstrata_types_Result_51e0da99;
v_391 = __f0;
t_392 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_391)) };
r_393 = Tstd_Tuple2_47d36745 { f_0: t_392, f_1: t_367.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_396 = r_393;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_394: Arc<String>;
let mut t_395: Tstrata_types_Result_51e0da99;
v_394 = __f0;
t_395 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_394)) };
r_396 = Tstd_Tuple2_47d36745 { f_0: t_395, f_1: t_365.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_399 = r_396;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_397: Arc<String>;
let mut t_398: Tstrata_types_Result_51e0da99;
v_397 = __f0;
t_398 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_397)) };
r_399 = Tstd_Tuple2_47d36745 { f_0: t_398, f_1: t_363.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_540 = r_399;
return r_540;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o39(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_400: u8;
let mut r_539: Tstd_Tuple2_47d36745;
let mut r_540: Tstd_Tuple2_47d36745;
t_400 = __nm_seq(&*{v_6.as_str()}, &*{"ms_between"});
if (t_400) != 0 {
r_539 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o40(t_0);
} else {
r_539 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o41(v_6, t_0);
}
r_540 = r_539;
return r_540;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o4(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_13: u8;
let mut r_558: Tstd_Tuple2_47d36745;
let mut r_559: Tstd_Tuple2_47d36745;
t_13 = __nm_seq(&*{v_6.as_str()}, &*{"param"});
if (t_13) != 0 {
r_558 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o5(t_0);
} else {
r_558 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o6(v_6, t_0);
}
r_559 = r_558;
return r_559;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o40(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_401: Tstd_Tuple2_39acfd07;
let mut r_427: Tstd_Tuple2_47d36745;
let mut r_539: Tstd_Tuple2_47d36745;
t_401 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_401.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_403: Tstd_Tuple2_47d36745;
let mut r_424: Tstd_Tuple2_47d36745;
t_403 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_401.f_1);
{ let __nm_s = t_403.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_404: Tstrata_types_Expr;
let mut t_405: Tstd_Tuple2_39acfd07;
let mut r_421: Tstd_Tuple2_47d36745;
v_404 = __f0;
t_405 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_403.f_1, __nm_tfefbd9946477318f());
{ let __nm_s = t_405.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_407: Tstd_Tuple2_47d36745;
let mut r_418: Tstd_Tuple2_47d36745;
t_407 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_405.f_1);
{ let __nm_s = t_407.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_408: Tstrata_types_Expr;
let mut t_409: Tstd_Tuple2_39acfd07;
let mut r_415: Tstd_Tuple2_47d36745;
v_408 = __f0;
t_409 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_407.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_409.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_411: Tstrata_types_Expr;
let mut t_412: Tstrata_types_Result_51e0da99;
t_411 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_404, v_408)) };
t_412 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_411)) };
r_415 = Tstd_Tuple2_47d36745 { f_0: t_412, f_1: t_409.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_413: Arc<String>;
let mut t_414: Tstrata_types_Result_51e0da99;
v_413 = __f0;
t_414 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_413)) };
r_415 = Tstd_Tuple2_47d36745 { f_0: t_414, f_1: t_409.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_418 = r_415;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_416: Arc<String>;
let mut t_417: Tstrata_types_Result_51e0da99;
v_416 = __f0;
t_417 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_416)) };
r_418 = Tstd_Tuple2_47d36745 { f_0: t_417, f_1: t_407.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_421 = r_418;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_419: Arc<String>;
let mut t_420: Tstrata_types_Result_51e0da99;
v_419 = __f0;
t_420 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_419)) };
r_421 = Tstd_Tuple2_47d36745 { f_0: t_420, f_1: t_405.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_424 = r_421;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_422: Arc<String>;
let mut t_423: Tstrata_types_Result_51e0da99;
v_422 = __f0;
t_423 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_422)) };
r_424 = Tstd_Tuple2_47d36745 { f_0: t_423, f_1: t_403.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_427 = r_424;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_425: Arc<String>;
let mut t_426: Tstrata_types_Result_51e0da99;
v_425 = __f0;
t_426 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_425)) };
r_427 = Tstd_Tuple2_47d36745 { f_0: t_426, f_1: t_401.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_539 = r_427;
return r_539;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o41(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_428: u8;
let mut r_538: Tstd_Tuple2_47d36745;
let mut r_539: Tstd_Tuple2_47d36745;
t_428 = __nm_seq(&*{v_6.as_str()}, &*{"days"});
if (t_428) != 0 {
r_538 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o42(t_0);
} else {
r_538 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o43(v_6, t_0);
}
r_539 = r_538;
return r_539;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o42(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_429: Tstd_Tuple2_39acfd07;
let mut r_446: Tstd_Tuple2_47d36745;
let mut r_538: Tstd_Tuple2_47d36745;
t_429 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_429.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_431: Tstd_Tuple2_47d36745;
let mut r_443: Tstd_Tuple2_47d36745;
t_431 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_429.f_1);
{ let __nm_s = t_431.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_432: Tstrata_types_Expr;
let mut t_433: Tstd_Tuple2_39acfd07;
let mut r_440: Tstd_Tuple2_47d36745;
v_432 = __f0;
t_433 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_431.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_433.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_435: Tstrata_types_DurationUnit;
let mut t_436: Tstrata_types_Expr;
let mut t_437: Tstrata_types_Result_51e0da99;
t_435 = __nm_cdb0e2a2fe664d05e();
t_436 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(t_435, v_432)) };
t_437 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_436)) };
r_440 = Tstd_Tuple2_47d36745 { f_0: t_437, f_1: t_433.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_438: Arc<String>;
let mut t_439: Tstrata_types_Result_51e0da99;
v_438 = __f0;
t_439 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_438)) };
r_440 = Tstd_Tuple2_47d36745 { f_0: t_439, f_1: t_433.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_443 = r_440;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_441: Arc<String>;
let mut t_442: Tstrata_types_Result_51e0da99;
v_441 = __f0;
t_442 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_441)) };
r_443 = Tstd_Tuple2_47d36745 { f_0: t_442, f_1: t_431.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_446 = r_443;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_444: Arc<String>;
let mut t_445: Tstrata_types_Result_51e0da99;
v_444 = __f0;
t_445 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_444)) };
r_446 = Tstd_Tuple2_47d36745 { f_0: t_445, f_1: t_429.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_538 = r_446;
return r_538;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o43(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_447: u8;
let mut r_537: Tstd_Tuple2_47d36745;
let mut r_538: Tstd_Tuple2_47d36745;
t_447 = __nm_seq(&*{v_6.as_str()}, &*{"hours"});
if (t_447) != 0 {
let mut t_448: Tstd_Tuple2_39acfd07;
let mut r_465: Tstd_Tuple2_47d36745;
t_448 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_448.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_450: Tstd_Tuple2_47d36745;
let mut r_462: Tstd_Tuple2_47d36745;
t_450 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_448.f_1);
{ let __nm_s = t_450.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_451: Tstrata_types_Expr;
let mut t_452: Tstd_Tuple2_39acfd07;
let mut r_459: Tstd_Tuple2_47d36745;
v_451 = __f0;
t_452 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_450.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_452.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_454: Tstrata_types_DurationUnit;
let mut t_455: Tstrata_types_Expr;
let mut t_456: Tstrata_types_Result_51e0da99;
t_454 = __nm_cf8dbd778168afe03();
t_455 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(t_454, v_451)) };
t_456 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_455)) };
r_459 = Tstd_Tuple2_47d36745 { f_0: t_456, f_1: t_452.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_457: Arc<String>;
let mut t_458: Tstrata_types_Result_51e0da99;
v_457 = __f0;
t_458 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_457)) };
r_459 = Tstd_Tuple2_47d36745 { f_0: t_458, f_1: t_452.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_462 = r_459;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_460: Arc<String>;
let mut t_461: Tstrata_types_Result_51e0da99;
v_460 = __f0;
t_461 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_460)) };
r_462 = Tstd_Tuple2_47d36745 { f_0: t_461, f_1: t_450.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_465 = r_462;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_463: Arc<String>;
let mut t_464: Tstrata_types_Result_51e0da99;
v_463 = __f0;
t_464 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_463)) };
r_465 = Tstd_Tuple2_47d36745 { f_0: t_464, f_1: t_448.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_537 = r_465;
} else {
let mut t_466: u8;
let mut r_536: Tstd_Tuple2_47d36745;
t_466 = __nm_seq(&*{v_6.as_str()}, &*{"minutes"});
if (t_466) != 0 {
let mut t_467: Tstd_Tuple2_39acfd07;
let mut r_484: Tstd_Tuple2_47d36745;
t_467 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_467.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_469: Tstd_Tuple2_47d36745;
let mut r_481: Tstd_Tuple2_47d36745;
t_469 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_467.f_1);
{ let __nm_s = t_469.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_470: Tstrata_types_Expr;
let mut t_471: Tstd_Tuple2_39acfd07;
let mut r_478: Tstd_Tuple2_47d36745;
v_470 = __f0;
t_471 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_469.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_471.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_473: Tstrata_types_DurationUnit;
let mut t_474: Tstrata_types_Expr;
let mut t_475: Tstrata_types_Result_51e0da99;
t_473 = __nm_c8c28abd90ca090e9();
t_474 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(t_473, v_470)) };
t_475 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_474)) };
r_478 = Tstd_Tuple2_47d36745 { f_0: t_475, f_1: t_471.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_476: Arc<String>;
let mut t_477: Tstrata_types_Result_51e0da99;
v_476 = __f0;
t_477 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_476)) };
r_478 = Tstd_Tuple2_47d36745 { f_0: t_477, f_1: t_471.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_481 = r_478;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_479: Arc<String>;
let mut t_480: Tstrata_types_Result_51e0da99;
v_479 = __f0;
t_480 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_479)) };
r_481 = Tstd_Tuple2_47d36745 { f_0: t_480, f_1: t_469.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_484 = r_481;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_482: Arc<String>;
let mut t_483: Tstrata_types_Result_51e0da99;
v_482 = __f0;
t_483 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_482)) };
r_484 = Tstd_Tuple2_47d36745 { f_0: t_483, f_1: t_467.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_536 = r_484;
} else {
let mut t_485: u8;
let mut r_535: Tstd_Tuple2_47d36745;
t_485 = __nm_seq(&*{v_6.as_str()}, &*{"concat"});
if (t_485) != 0 {
let mut t_486: Tstd_Tuple2_39acfd07;
let mut r_512: Tstd_Tuple2_47d36745;
t_486 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_486.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_488: Tstd_Tuple2_47d36745;
let mut r_509: Tstd_Tuple2_47d36745;
t_488 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_486.f_1);
{ let __nm_s = t_488.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_489: Tstrata_types_Expr;
let mut t_490: Tstd_Tuple2_39acfd07;
let mut r_506: Tstd_Tuple2_47d36745;
v_489 = __f0;
t_490 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_488.f_1, __nm_tfefbd9946477318f());
{ let __nm_s = t_490.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_492: Tstd_Tuple2_47d36745;
let mut r_503: Tstd_Tuple2_47d36745;
t_492 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_490.f_1);
{ let __nm_s = t_492.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_493: Tstrata_types_Expr;
let mut t_494: Tstd_Tuple2_39acfd07;
let mut r_500: Tstd_Tuple2_47d36745;
v_493 = __f0;
t_494 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_492.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_494.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_496: Tstrata_types_Expr;
let mut t_497: Tstrata_types_Result_51e0da99;
t_496 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_489, v_493)) };
t_497 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_496)) };
r_500 = Tstd_Tuple2_47d36745 { f_0: t_497, f_1: t_494.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_498: Arc<String>;
let mut t_499: Tstrata_types_Result_51e0da99;
v_498 = __f0;
t_499 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_498)) };
r_500 = Tstd_Tuple2_47d36745 { f_0: t_499, f_1: t_494.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_503 = r_500;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_501: Arc<String>;
let mut t_502: Tstrata_types_Result_51e0da99;
v_501 = __f0;
t_502 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_501)) };
r_503 = Tstd_Tuple2_47d36745 { f_0: t_502, f_1: t_492.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_506 = r_503;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_504: Arc<String>;
let mut t_505: Tstrata_types_Result_51e0da99;
v_504 = __f0;
t_505 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_504)) };
r_506 = Tstd_Tuple2_47d36745 { f_0: t_505, f_1: t_490.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_509 = r_506;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_507: Arc<String>;
let mut t_508: Tstrata_types_Result_51e0da99;
v_507 = __f0;
t_508 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_507)) };
r_509 = Tstd_Tuple2_47d36745 { f_0: t_508, f_1: t_488.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_512 = r_509;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_510: Arc<String>;
let mut t_511: Tstrata_types_Result_51e0da99;
v_510 = __f0;
t_511 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_510)) };
r_512 = Tstd_Tuple2_47d36745 { f_0: t_511, f_1: t_486.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_535 = r_512;
} else {
let mut t_513: u8;
let mut r_534: Tstd_Tuple2_47d36745;
t_513 = __nm_seq(&*{v_6.as_str()}, &*{"text"});
if (t_513) != 0 {
let mut t_514: Tstd_Tuple2_39acfd07;
let mut r_530: Tstd_Tuple2_47d36745;
t_514 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_514.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_516: Tstd_Tuple2_47d36745;
let mut r_527: Tstd_Tuple2_47d36745;
t_516 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_514.f_1);
{ let __nm_s = t_516.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_517: Tstrata_types_Expr;
let mut t_518: Tstd_Tuple2_39acfd07;
let mut r_524: Tstd_Tuple2_47d36745;
v_517 = __f0;
t_518 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_516.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_518.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_520: Tstrata_types_Expr;
let mut t_521: Tstrata_types_Result_51e0da99;
t_520 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C26(v_517)) };
t_521 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_520)) };
r_524 = Tstd_Tuple2_47d36745 { f_0: t_521, f_1: t_518.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_522: Arc<String>;
let mut t_523: Tstrata_types_Result_51e0da99;
v_522 = __f0;
t_523 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_522)) };
r_524 = Tstd_Tuple2_47d36745 { f_0: t_523, f_1: t_518.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_527 = r_524;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_525: Arc<String>;
let mut t_526: Tstrata_types_Result_51e0da99;
v_525 = __f0;
t_526 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_525)) };
r_527 = Tstd_Tuple2_47d36745 { f_0: t_526, f_1: t_516.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_530 = r_527;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_528: Arc<String>;
let mut t_529: Tstrata_types_Result_51e0da99;
v_528 = __f0;
t_529 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_528)) };
r_530 = Tstd_Tuple2_47d36745 { f_0: t_529, f_1: t_514.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_534 = r_530;
} else {
let mut t_531: Arc<String>;
let mut t_532: Arc<String>;
let mut t_533: Tstrata_types_Result_51e0da99;
t_531 = k_strata_kernel_debug_str_366768f8(v_6);
t_532 = __nm_cat(__nm_t6b59deff6fe838e5(), &*{t_531});
t_533 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_532)) };
r_534 = Tstd_Tuple2_47d36745 { f_0: t_533, f_1: t_0.f_1 };
}
r_535 = r_534;
}
r_536 = r_535;
}
r_537 = r_536;
}
r_538 = r_537;
return r_538;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o44(mut v_570: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_571: u8;
let mut r_590: Tstd_Tuple2_47d36745;
let mut r_591: Tstd_Tuple2_47d36745;
t_571 = __nm_seq(&*{v_570.as_str()}, &*{"("});
if (t_571) != 0 {
let mut t_572: Tstd_Tuple2_47d36745;
let mut r_582: Tstd_Tuple2_47d36745;
t_572 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_0.f_1);
{ let __nm_s = t_572.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_573: Tstrata_types_Expr;
let mut t_574: Tstd_Tuple2_39acfd07;
let mut r_579: Tstd_Tuple2_47d36745;
v_573 = __f0;
t_574 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_572.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_574.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_576: Tstrata_types_Result_51e0da99;
t_576 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_573)) };
r_579 = Tstd_Tuple2_47d36745 { f_0: t_576, f_1: t_574.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_577: Arc<String>;
let mut t_578: Tstrata_types_Result_51e0da99;
v_577 = __f0;
t_578 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_577)) };
r_579 = Tstd_Tuple2_47d36745 { f_0: t_578, f_1: t_574.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_582 = r_579;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_580: Arc<String>;
let mut t_581: Tstrata_types_Result_51e0da99;
v_580 = __f0;
t_581 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_580)) };
r_582 = Tstd_Tuple2_47d36745 { f_0: t_581, f_1: t_572.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_582;
} else {
let mut t_583: u8;
let mut r_589: Tstd_Tuple2_47d36745;
t_583 = __nm_seq(&*{v_570}, &*{"["});
if (t_583) != 0 {
let mut t_584: Arc<Vec<Tstrata_types_Value>>;
t_584 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab();
r_589 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u(t_584, t_0.f_1);
} else {
let mut t_585: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_586: Arc<String>;
let mut t_587: Arc<String>;
let mut t_588: Tstrata_types_Result_51e0da99;
t_585 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_586 = k_strata_kernel_debug_option_ebf99868_u(t_585, t_0.f_0);
t_587 = __nm_cat(__nm_tcd5b00ad18fbf70a(), &*{t_586});
t_588 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_587)) };
r_589 = Tstd_Tuple2_47d36745 { f_0: t_588, f_1: t_0.f_1 };
}
r_590 = r_589;
}
r_591 = r_590;
return r_591;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o5(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_14: Tstd_Tuple2_39acfd07;
let mut r_25: Tstd_Tuple2_47d36745;
let mut r_558: Tstd_Tuple2_47d36745;
t_14 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t3a586aaa070548f1());
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_16: Tstd_Tuple2_9214bf06;
let mut r_22: Tstd_Tuple2_47d36745;
t_16 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_14.f_1);
{ let __nm_s = t_16.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_17: Arc<String>;
let mut t_18: Tstrata_types_Expr;
let mut t_19: Tstrata_types_Result_51e0da99;
v_17 = __f0;
t_18 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(v_17)) };
t_19 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_18)) };
r_22 = Tstd_Tuple2_47d36745 { f_0: t_19, f_1: t_16.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_20: Arc<String>;
let mut t_21: Tstrata_types_Result_51e0da99;
v_20 = __f0;
t_21 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_20)) };
r_22 = Tstd_Tuple2_47d36745 { f_0: t_21, f_1: t_16.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_25 = r_22;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_23: Arc<String>;
let mut t_24: Tstrata_types_Result_51e0da99;
v_23 = __f0;
t_24 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_23)) };
r_25 = Tstd_Tuple2_47d36745 { f_0: t_24, f_1: t_14.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_558 = r_25;
return r_558;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o6(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_26: u8;
let mut r_557: Tstd_Tuple2_47d36745;
let mut r_558: Tstd_Tuple2_47d36745;
t_26 = __nm_seq(&*{v_6.as_str()}, &*{"now"});
if (t_26) != 0 {
let mut t_27: Tstrata_types_Result_51e0da99;
t_27 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a();
r_557 = Tstd_Tuple2_47d36745 { f_0: t_27, f_1: t_0.f_1 };
} else {
r_557 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o7(v_6, t_0);
}
r_558 = r_557;
return r_558;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o7(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_28: u8;
let mut r_556: Tstd_Tuple2_47d36745;
let mut r_557: Tstd_Tuple2_47d36745;
t_28 = __nm_seq(&*{v_6.as_str()}, &*{"principal"});
if (t_28) != 0 {
let mut t_29: Tstrata_types_Result_51e0da99;
t_29 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620();
r_556 = Tstd_Tuple2_47d36745 { f_0: t_29, f_1: t_0.f_1 };
} else {
r_556 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o8(v_6, t_0);
}
r_557 = r_556;
return r_557;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o8(mut v_6: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_30: u8;
let mut r_555: Tstd_Tuple2_47d36745;
let mut r_556: Tstd_Tuple2_47d36745;
t_30 = __nm_seq(&*{v_6.as_str()}, &*{"has_role"});
if (t_30) != 0 {
r_555 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o9(t_0);
} else {
r_555 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o10(v_6, t_0);
}
r_556 = r_555;
return r_556;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o9(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_31: Tstd_Tuple2_39acfd07;
let mut r_53: Tstd_Tuple2_47d36745;
let mut r_555: Tstd_Tuple2_47d36745;
t_31 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_t945abf4c7178574f());
{ let __nm_s = t_31.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_33: Tstd_Tuple2_9214bf06;
let mut r_50: Tstd_Tuple2_47d36745;
t_33 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_31.f_1);
{ let __nm_s = t_33.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_34: Arc<String>;
let mut t_35: Tstrata_types_Result_6609bc17;
let mut r_47: Tstd_Tuple2_47d36745;
v_34 = __f0;
t_35 = k_strata_kernel_model_RoleId_new_e9c8ab63(v_34);
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
let mut v_36: Tstrata_types_RoleId;
let mut t_37: Tstd_Tuple2_39acfd07;
let mut r_43: Tstd_Tuple2_47d36745;
v_36 = __f0;
t_37 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_33.f_1, __nm_tb4f9541a15355ccd());
{ let __nm_s = t_37.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_39: Tstrata_types_Expr;
let mut t_40: Tstrata_types_Result_51e0da99;
t_39 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C6(v_36)) };
t_40 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_39)) };
r_43 = Tstd_Tuple2_47d36745 { f_0: t_40, f_1: t_37.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_41: Arc<String>;
let mut t_42: Tstrata_types_Result_51e0da99;
v_41 = __f0;
t_42 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_41)) };
r_43 = Tstd_Tuple2_47d36745 { f_0: t_42, f_1: t_37.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_43;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
let mut v_44: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_45: Arc<String>;
let mut t_46: Tstrata_types_Result_51e0da99;
v_44 = __f0;
t_45 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_44);
t_46 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_45)) };
r_47 = Tstd_Tuple2_47d36745 { f_0: t_46, f_1: t_33.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_47;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_48: Arc<String>;
let mut t_49: Tstrata_types_Result_51e0da99;
v_48 = __f0;
t_49 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_48)) };
r_50 = Tstd_Tuple2_47d36745 { f_0: t_49, f_1: t_33.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_50;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_51: Arc<String>;
let mut t_52: Tstrata_types_Result_51e0da99;
v_51 = __f0;
t_52 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_51)) };
r_53 = Tstd_Tuple2_47d36745 { f_0: t_52, f_1: t_31.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_555 = r_53;
return r_555;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_99b29a62(mut a0: i64) -> Tstrata_types_Result_bbb79185 {
let mut x_0: Big;
let mut t_1: i64;
let mut x_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_7: Tstrata_types_Result_bbb79185;
x_0 = __nm_bofs(((a0) as i128));
t_1 = k_strata_kernel_model_core_tenant_rule_lan_a8ad84eb(0u8);
x_2 = __nm_bofs(((t_1) as i128));
t_3 = __nm_bneg(x_2.clone());
t_4 = __nm_ble(t_3, x_0.clone());
t_5 = __nm_ble(x_0, x_2);
t_6 = ((t_4) & (t_5));
if (t_6) != 0 {
r_7 = Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C0(a0)) };
} else {
r_7 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368();
}
return r_7;
}

fn k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368__nm_init() -> Tstrata_types_Result_bbb79185 {
let mut t_0: Tstrata_types_EvalError;
t_0 = Tstrata_types_EvalError { f_0: __nm_t2279f79158ea7472() };
return Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368() -> Tstrata_types_Result_bbb79185 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368, k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_9b46794f(mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_bf59562b {
let mut r_50: Tstrata_types_Result_bf59562b;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
let mut r_7: Tstrata_types_Result_bf59562b;
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_3: Arc<String>;
v_3 = __f0;
r_7 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_3)) };
}
_ => {
r_7 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
}
}
r_50 = r_7;
}
_ => {
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
}
}
return r_50;
}

fn k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_te88e93ef3437097d())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9, k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u(mut a0: Arc<Vec<Tstrata_types_Value>>, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.primary/loop0");
let mut t_0: Tstd_Tuple2_ba8de39a;
let mut r_269: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a1, __nm_tb6de26b1bbd9d889());
if (t_0.f_0) != 0 {
let mut t_1: Tstrata_types_Value;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Result_51e0da99;
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(a0)) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_1)) };
t_3 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_2)) };
r_269 = Tstd_Tuple2_47d36745 { f_0: t_3, f_1: t_0.f_1 };
} else {
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_268: Tstd_Tuple2_47d36745;
let mut tcp_a0: Arc<Vec<Tstrata_types_Value>>;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser;
t_4 = Big::S(0i64);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_blt(t_4, t_5);
if (t_6) != 0 {
let mut t_7: Tstd_Tuple2_39acfd07;
let mut r_139: Tstd_Tuple2_47d36745;
t_7 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, __nm_tfefbd9946477318f());
{ let __nm_s = t_7.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_9: Tstd_Tuple2_47d36745;
let mut r_136: Tstd_Tuple2_47d36745;
t_9 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(t_7.f_1);
{ let __nm_s = t_9.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_10: Tstrata_types_Expr;
let mut r_133: Tstd_Tuple2_47d36745;
v_10 = __f0;
{ let __nm_s = v_10.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_11: Tstrata_types_Value;
let mut t_12: Arc<Vec<Tstrata_types_Value>>;
v_11 = __f0.clone();
t_12 = { let mut __t = a0; let __v = v_11; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.primary/loop0", &mut __t, __v); __t };
tcp_a0 = t_12;
tcp_a1 = t_9.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Tstrata_types_Result_51e0da99;
t_15 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_10);
t_16 = __nm_cat(__nm_t126d2274a3efba6e(), &*{t_15});
t_17 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_16)) };
r_133 = Tstd_Tuple2_47d36745 { f_0: t_17, f_1: t_9.f_1 };
}
}
}
r_136 = r_133;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_134: Arc<String>;
let mut t_135: Tstrata_types_Result_51e0da99;
v_134 = __f0;
t_135 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_134)) };
r_136 = Tstd_Tuple2_47d36745 { f_0: t_135, f_1: t_9.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_139 = r_136;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_137: Arc<String>;
let mut t_138: Tstrata_types_Result_51e0da99;
v_137 = __f0;
t_138 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_137)) };
r_139 = Tstd_Tuple2_47d36745 { f_0: t_138, f_1: t_7.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_268 = r_139;
} else {
let mut t_140: Tstd_Tuple2_47d36745;
let mut r_267: Tstd_Tuple2_47d36745;
t_140 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(t_0.f_1);
{ let __nm_s = t_140.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_141: Tstrata_types_Expr;
let mut r_264: Tstd_Tuple2_47d36745;
v_141 = __f0;
{ let __nm_s = v_141.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_142: Tstrata_types_Value;
let mut t_143: Arc<Vec<Tstrata_types_Value>>;
v_142 = __f0.clone();
t_143 = { let mut __t = a0; let __v = v_142; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.primary/loop0", &mut __t, __v); __t };
tcp_a0 = t_143;
tcp_a1 = t_140.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Tstrata_types_Result_51e0da99;
t_146 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_141);
t_147 = __nm_cat(__nm_t126d2274a3efba6e(), &*{t_146});
t_148 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_147)) };
r_264 = Tstd_Tuple2_47d36745 { f_0: t_148, f_1: t_140.f_1 };
}
}
}
r_267 = r_264;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_265: Arc<String>;
let mut t_266: Tstrata_types_Result_51e0da99;
v_265 = __f0;
t_266 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_265)) };
r_267 = Tstd_Tuple2_47d36745 { f_0: t_266, f_1: t_140.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_268 = r_267;
}
r_269 = r_268;
}
return r_269;
}
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_a02415b7(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_47d36745;
let mut r_6: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_8d466fb3(a0);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_1: Tstrata_types_Expr;
let mut t_2: Arc<Vec<Tstrata_types_Expr>>;
let mut t_3: Arc<Vec<Tstrata_types_Expr>>;
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7_k0ae801b9();
t_3 = { let mut __t = t_2; let __v = v_1; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_0", &mut __t, __v); __t };
r_6 = k_strata_kernel_model_core_tenant_rule_lan_b8bf4ea6_u(t_3, t_0.f_1);
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_4: Arc<String>;
let mut t_5: Tstrata_types_Result_51e0da99;
v_4 = __f0;
t_5 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_4)) };
r_6 = Tstd_Tuple2_47d36745 { f_0: t_5, f_1: t_0.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_model_core_tenant_rule_lan_a02415b7_k0ae801b9__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_a02415b7_k0ae801b9() -> Arc<Vec<Tstrata_types_Expr>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_a02415b7_k0ae801b9, k_strata_kernel_model_core_tenant_rule_lan_a02415b7_k0ae801b9__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_ba8de39a;
let mut r_8: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(a0, __nm_te3ca256e584378cb());
if (t_0.f_0) != 0 {
let mut t_1: Tstd_Tuple2_47d36745;
let mut r_7: Tstd_Tuple2_47d36745;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(t_0.f_1);
{ let __nm_s = t_1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Result_51e0da99;
v_2 = __f0;
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_2)) };
t_4 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_3)) };
r_7 = Tstd_Tuple2_47d36745 { f_0: t_4, f_1: t_1.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Tstrata_types_Result_51e0da99;
v_5 = __f0;
t_6 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_5)) };
r_7 = Tstd_Tuple2_47d36745 { f_0: t_6, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
} else {
r_8 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1(t_0.f_1);
}
return r_8;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_a8ad84eb(mut a0: u8) -> i64 {
return (9007199254740991u64 as i64);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_aa42b699_u(mut a0: Arc<Vec<u32>>, mut a1: Big, mut a2: Big) -> Big {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop1");
let mut t_0: u8;
let mut r_7: Big;
t_0 = __nm_blt(a2.clone(), a1.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut t_2: u32;
let mut t_3: u8;
let mut r_6: Big;
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_1, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop1", &*{"array: out of bounds"});
} else {
}
t_2 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_3 = k_std_char_is_ascii_digit_17c11b4a(t_2);
if (t_3) != 0 {
let mut t_4: Big;
let mut t_5: Big;
let mut tcp_a0: Arc<Vec<u32>>;
let mut tcp_a1: Big;
let mut tcp_a2: Big;
t_4 = Big::S(1i64);
t_5 = __nm_badd(a2, t_4);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_6 = a2;
}
r_7 = r_6;
} else {
r_7 = a2;
}
return r_7;
}
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ab6e16ed_u(mut a0: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_1/loop0");
let mut t_0: Tstd_Tuple2_ba8de39a;
let mut r_14: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(a1, __nm_t5260650a9abd9bde());
if (t_0.f_0) != 0 {
let mut t_1: Tstd_Tuple2_47d36745;
let mut r_6: Tstd_Tuple2_47d36745;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(t_0.f_1);
{ let __nm_s = t_1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_2: Tstrata_types_Expr;
let mut t_3: Arc<Vec<Tstrata_types_Expr>>;
let mut tcp_a0: Arc<Vec<Tstrata_types_Expr>>;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser;
v_2 = __f0;
t_3 = { let mut __t = a0; let __v = v_2; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_1/loop0", &mut __t, __v); __t };
tcp_a0 = t_3;
tcp_a1 = t_1.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_4: Arc<String>;
let mut t_5: Tstrata_types_Result_51e0da99;
v_4 = __f0;
t_5 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_4)) };
r_6 = Tstd_Tuple2_47d36745 { f_0: t_5, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_6;
} else {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_12: Tstrata_types_Expr;
let mut t_13: Tstrata_types_Result_51e0da99;
t_7 = __nm_bofu((((a0.len() as u64)) as u128));
t_8 = Big::S(1i64);
t_9 = __nm_beq(t_7, t_8);
if (t_9) != 0 {
let mut t_10: Big;
let mut t_11: Big;
t_10 = Big::S(0i64);
t_11 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_10.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.level_1/loop0", &*{"array: out of bounds"});
} else {
}
r_12 = {a0}[__nm_ix(((__nm_btos(t_10)) as u64))].clone();
} else {
r_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(a0)) };
}
t_13 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(r_12)) };
r_14 = Tstd_Tuple2_47d36745 { f_0: t_13, f_1: t_0.f_1 };
}
return r_14;
}
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_b643c33d(mut a0: u32) -> u8 {
return k_std_char_is_emoji_modifier_base_30ed1578(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_b8bf4ea6_u(mut a0: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_0/loop0");
let mut t_0: Tstd_Tuple2_ba8de39a;
let mut r_14: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(a1, __nm_t7067a6eec88c27b9());
if (t_0.f_0) != 0 {
let mut t_1: Tstd_Tuple2_47d36745;
let mut r_6: Tstd_Tuple2_47d36745;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_8d466fb3(t_0.f_1);
{ let __nm_s = t_1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_2: Tstrata_types_Expr;
let mut t_3: Arc<Vec<Tstrata_types_Expr>>;
let mut tcp_a0: Arc<Vec<Tstrata_types_Expr>>;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser;
v_2 = __f0;
t_3 = { let mut __t = a0; let __v = v_2; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_0/loop0", &mut __t, __v); __t };
tcp_a0 = t_3;
tcp_a1 = t_1.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_4: Arc<String>;
let mut t_5: Tstrata_types_Result_51e0da99;
v_4 = __f0;
t_5 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_4)) };
r_6 = Tstd_Tuple2_47d36745 { f_0: t_5, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_6;
} else {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_12: Tstrata_types_Expr;
let mut t_13: Tstrata_types_Result_51e0da99;
t_7 = __nm_bofu((((a0.len() as u64)) as u128));
t_8 = Big::S(1i64);
t_9 = __nm_beq(t_7, t_8);
if (t_9) != 0 {
let mut t_10: Big;
let mut t_11: Big;
t_10 = Big::S(0i64);
t_11 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_10.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.level_0/loop0", &*{"array: out of bounds"});
} else {
}
r_12 = {a0}[__nm_ix(((__nm_btos(t_10)) as u64))].clone();
} else {
r_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(a0)) };
}
t_13 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(r_12)) };
r_14 = Tstd_Tuple2_47d36745 { f_0: t_13, f_1: t_0.f_1 };
}
return r_14;
}
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_bb09982c(mut a0: Tstd_Option_960e8fd3) -> Tstrata_types_Result_bbb79185 {
let mut r_1: Tstrata_types_Result_bbb79185;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_1 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982();
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_0: i64;
v_0 = __f0;
r_1 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982__nm_init() -> Tstrata_types_Result_bbb79185 {
let mut t_0: Tstrata_types_EvalError;
t_0 = Tstrata_types_EvalError { f_0: __nm_t2279f79158ea7472() };
return Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982() -> Tstrata_types_Result_bbb79185 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982, k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_bbe06315(mut a0: Tstrata_types_Scope) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = __nm_ta79dc0c08fc9336b();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = __nm_tdc08fd4b33c93f1e();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = __nm_t258a1e4b80338236();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_4/loop0");
let mut t_0: Tstd_Tuple2_ba8de39a;
let mut r_18: Tstd_Tuple2_47d36745;
let mut tcp_a0: Tstrata_types_Expr;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a1, __nm_tbeebe9748c706a7f());
if (t_0.f_0) != 0 {
let mut t_1: Tstd_Tuple2_47d36745;
let mut r_7: Tstd_Tuple2_47d36745;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_87621417(t_0.f_1);
{ let __nm_s = t_1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_ArithOp;
let mut t_4: Tstrata_types_Expr;
v_2 = __f0;
t_3 = __nm_ce6ff510cfa3a156e();
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(t_3, a0, v_2)) };
tcp_a0 = t_4;
tcp_a1 = t_1.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Tstrata_types_Result_51e0da99;
v_5 = __f0;
t_6 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_5)) };
r_7 = Tstd_Tuple2_47d36745 { f_0: t_6, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_18 = r_7;
} else {
let mut t_8: Tstd_Tuple2_ba8de39a;
let mut r_17: Tstd_Tuple2_47d36745;
t_8 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_0.f_1, __nm_t3b8cd80840d11ba8());
if (t_8.f_0) != 0 {
let mut t_9: Tstd_Tuple2_47d36745;
let mut r_15: Tstd_Tuple2_47d36745;
t_9 = k_strata_kernel_model_core_tenant_rule_lan_87621417(t_8.f_1);
{ let __nm_s = t_9.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_10: Tstrata_types_Expr;
let mut t_11: Tstrata_types_ArithOp;
let mut t_12: Tstrata_types_Expr;
v_10 = __f0;
t_11 = __nm_c6926578c5ab37e5d();
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(t_11, a0, v_10)) };
tcp_a0 = t_12;
tcp_a1 = t_9.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_13: Arc<String>;
let mut t_14: Tstrata_types_Result_51e0da99;
v_13 = __f0;
t_14 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_13)) };
r_15 = Tstd_Tuple2_47d36745 { f_0: t_14, f_1: t_9.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
} else {
let mut t_16: Tstrata_types_Result_51e0da99;
t_16 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a0)) };
r_17 = Tstd_Tuple2_47d36745 { f_0: t_16, f_1: t_8.f_1 };
}
r_18 = r_17;
}
return r_18;
}
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c52634fa(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Option_2ae9e396 {
let mut t_0: Big;
let mut t_1: u8;
let mut r_4: Tstd_Option_2ae9e396;
t_0 = __nm_bofu((((a0.f_0.len() as u64)) as u128));
t_1 = __nm_blt(a0.f_1.clone(), t_0);
if (t_1) != 0 {
let mut t_2: Big;
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Token;
t_2 = __nm_bofu((((a0.f_0.len() as u64)) as u128));
if (((__nm_blt(a0.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_2, a0.f_1.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.peek", &*{"array: out of bounds"});
} else {
}
t_3 = {a0.f_0}[__nm_ix(((__nm_btos(a0.f_1)) as u64))].clone();
r_4 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C1(t_3)) };
} else {
r_4 = __nm_cb0f03186d8901f17();
}
return r_4;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value) -> Tstrata_types_Result_f9bc265d {
let mut r_6: u8;
let mut r_26: Tstrata_types_Result_f9bc265d;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
if (r_6) != 0 {
r_26 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474();
} else {
let mut r_13: u8;
let mut r_25: Tstrata_types_Result_f9bc265d;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_13 = 1u8;
}
_ => {
r_13 = 0u8;
}
}
}
if (r_13) != 0 {
r_25 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474();
} else {
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut t_17: u8;
let mut r_24: Tstrata_types_Result_f9bc265d;
t_14 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a0.clone());
t_15 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a1.clone());
t_16 = __nm_seq(&*{t_14}, &*{t_15});
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Tstrata_types_EvalError;
t_18 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a0);
t_19 = __nm_cat(__nm_te075a63141d4228c(), &*{t_18});
t_20 = __nm_cat(t_19, &*{" with a "});
t_21 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a1);
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = Tstrata_types_EvalError { f_0: t_22 };
r_24 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_23)) };
} else {
r_24 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551();
}
r_25 = r_24;
}
r_26 = r_25;
}
return r_26;
}

fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551__nm_init() -> Tstrata_types_Result_f9bc265d {
return Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(1u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551() -> Tstrata_types_Result_f9bc265d { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551, k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474__nm_init() -> Tstrata_types_Result_f9bc265d {
return Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(0u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474() -> Tstrata_types_Result_f9bc265d { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474, k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(mut a0: Tstrata_types_Expr) -> Arc<String> {
let mut r_164: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
v_0 = __f0;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(v_0, __nm_t3776096e9733584b());
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_1: Tstrata_types_Scope;
let mut v_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_1 = __f0;
v_2 = __f1;
t_3 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315(v_1);
t_4 = __nm_cat(t_3, &*{"."});
r_164 = __nm_cat(t_4, &*{v_2});
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_5: Tstrata_types_Scope;
let mut v_6: Arc<String>;
let mut v_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
t_8 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315(v_5);
t_9 = __nm_cat(t_8, &*{"."});
t_10 = __nm_cat(t_9, &*{v_6});
t_11 = __nm_cat(t_10, &*{"."});
r_164 = __nm_cat(t_11, &*{v_7});
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_12: Arc<String>;
v_12 = __f0;
r_164 = __nm_cat(__nm_tb9e0216f5f77d9cd(), &*{v_12});
}
__nm_Tstrata_types_Expr::C4 => {
r_164 = __nm_t9fa5a261ab02946c();
}
__nm_Tstrata_types_Expr::C5 => {
r_164 = __nm_tc53076276e0c0460();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_13: Tstrata_types_RoleId;
let mut t_14: Arc<String>;
v_13 = __f0;
t_14 = __nm_cat(__nm_ta1c644921e38110b(), &*{v_13.f_0});
r_164 = __nm_cat(t_14, &*{")"});
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_15: Tstrata_types_Expr;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
v_15 = __f0;
t_16 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_15);
t_17 = __nm_cat(__nm_t7b7e6b232f3ae025(), &*{t_16});
r_164 = __nm_cat(t_17, &*{")"});
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_18: Arc<Vec<Tstrata_types_Expr>>;
v_18 = __f0;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(v_18, __nm_t5260650a9abd9bde(), __nm_t604a7d77e9238547(), __nm_t3776096e9733584b());
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_19: Arc<Vec<Tstrata_types_Expr>>;
v_19 = __f0;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(v_19, __nm_t7067a6eec88c27b9(), __nm_tb4fa2cc3b3605c12(), __nm_t3776096e9733584b());
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_20: Tstrata_types_CmpOp;
let mut v_21: Tstrata_types_Expr;
let mut v_22: Tstrata_types_Expr;
v_20 = __f0;
v_21 = __f1;
v_22 = __f2;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o0(v_20, v_21, v_22);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_54: Tstrata_types_Expr;
let mut v_55: Tstrata_types_Expr;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
v_54 = __f0;
v_55 = __f1;
t_56 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_54);
t_57 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_56});
t_58 = __nm_cat(t_57, &*{" in "});
t_59 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_55);
t_60 = __nm_cat(t_58, &*{t_59});
r_164 = __nm_cat(t_60, &*{")"});
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_61: Tstrata_types_Expr;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
v_61 = __f0;
t_62 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_61);
t_63 = __nm_cat(__nm_t7d2744876416b8ae(), &*{t_62});
r_164 = __nm_cat(t_63, &*{")"});
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_64: Tstrata_types_Expr;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
v_64 = __f0;
t_65 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_64);
t_66 = __nm_cat(__nm_tf1328dece72f67ae(), &*{t_65});
r_164 = __nm_cat(t_66, &*{")"});
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_67: Tstrata_types_Expr;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
v_67 = __f0;
t_68 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_67);
t_69 = __nm_cat(__nm_t77ad6e5353d9880e(), &*{t_68});
r_164 = __nm_cat(t_69, &*{")"});
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_70: Tstrata_types_Expr;
let mut v_71: Tstrata_types_Expr;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
v_70 = __f0;
v_71 = __f1;
t_72 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_70);
t_73 = __nm_cat(__nm_t5cb69644eea3cb65(), &*{t_72});
t_74 = __nm_cat(t_73, &*{", "});
t_75 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_71);
t_76 = __nm_cat(t_74, &*{t_75});
r_164 = __nm_cat(t_76, &*{")"});
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_77: Tstrata_types_Expr;
let mut v_78: Tstrata_types_Expr;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
v_77 = __f0;
v_78 = __f1;
t_79 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_77);
t_80 = __nm_cat(__nm_t20cda1a2a283c406(), &*{t_79});
t_81 = __nm_cat(t_80, &*{", "});
t_82 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_78);
t_83 = __nm_cat(t_81, &*{t_82});
r_164 = __nm_cat(t_83, &*{")"});
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_84: Tstrata_types_Expr;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
v_84 = __f0;
t_85 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_84);
t_86 = __nm_cat(__nm_t60265979e9b68a26(), &*{t_85});
r_164 = __nm_cat(t_86, &*{")"});
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_87: Tstrata_types_Expr;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
v_87 = __f0;
t_88 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_87);
t_89 = __nm_cat(__nm_t5360e10c02f30dc2(), &*{t_88});
r_164 = __nm_cat(t_89, &*{")"});
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_90: Tstrata_types_Expr;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
v_90 = __f0;
t_91 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_90);
t_92 = __nm_cat(__nm_td908d1a805aa0d75(), &*{t_91});
r_164 = __nm_cat(t_92, &*{")"});
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_93: Tstrata_types_Expr;
let mut v_94: Tstrata_types_Expr;
let mut v_95: Tstrata_types_Expr;
let mut v_96: Tstrata_types_Expr;
v_93 = __f0;
v_94 = __f1;
v_95 = __f2;
v_96 = __f3;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o1(v_93, v_94, v_95, v_96);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_108: Tstrata_types_Expr;
let mut v_109: Tstrata_types_Expr;
let mut v_110: Tstrata_types_Expr;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
v_108 = __f0;
v_109 = __f1;
v_110 = __f2;
t_111 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_108);
t_112 = __nm_cat(__nm_t3a17d52cd659c0ac(), &*{t_111});
t_113 = __nm_cat(t_112, &*{", "});
t_114 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_109);
t_115 = __nm_cat(t_113, &*{t_114});
t_116 = __nm_cat(t_115, &*{", "});
t_117 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_110);
t_118 = __nm_cat(t_116, &*{t_117});
r_164 = __nm_cat(t_118, &*{")"});
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_119: Tstrata_types_ArithOp;
let mut v_120: Tstrata_types_Expr;
let mut v_121: Tstrata_types_Expr;
v_119 = __f0;
v_120 = __f1;
v_121 = __f2;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o2(v_119, v_120, v_121);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_138: Tstrata_types_Expr;
let mut v_139: Tstrata_types_Expr;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
v_138 = __f0;
v_139 = __f1;
t_140 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_138);
t_141 = __nm_cat(__nm_t8e18b6d102b7559f(), &*{t_140});
t_142 = __nm_cat(t_141, &*{", "});
t_143 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_139);
t_144 = __nm_cat(t_142, &*{t_143});
r_164 = __nm_cat(t_144, &*{")"});
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_145: Tstrata_types_DurationUnit;
let mut v_146: Tstrata_types_Expr;
v_145 = __f0;
v_146 = __f1;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o3(v_145, v_146);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_154: Tstrata_types_Expr;
let mut v_155: Tstrata_types_Expr;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
v_154 = __f0;
v_155 = __f1;
t_156 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_154);
t_157 = __nm_cat(__nm_t79790f7b5ae47301(), &*{t_156});
t_158 = __nm_cat(t_157, &*{", "});
t_159 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_155);
t_160 = __nm_cat(t_158, &*{t_159});
r_164 = __nm_cat(t_160, &*{")"});
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_161: Tstrata_types_Expr;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
v_161 = __f0;
t_162 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_161);
t_163 = __nm_cat(__nm_t995e708dbd48dbac(), &*{t_162});
r_164 = __nm_cat(t_163, &*{")"});
}
_ => {
__nm_trap();
}
}
}
return r_164;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o0(mut v_20: Tstrata_types_CmpOp, mut v_21: Tstrata_types_Expr, mut v_22: Tstrata_types_Expr) -> Arc<String> {
let mut r_53: Arc<String>;
let mut r_164: Arc<String>;
{ let __nm_s = v_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
t_23 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_21);
t_24 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_23});
t_25 = __nm_cat(t_24, &*{" == "});
t_26 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_27 = __nm_cat(t_25, &*{t_26});
r_53 = __nm_cat(t_27, &*{")"});
}
__nm_Tstrata_types_CmpOp::C1 => {
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
t_28 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_21);
t_29 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_28});
t_30 = __nm_cat(t_29, &*{" != "});
t_31 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_32 = __nm_cat(t_30, &*{t_31});
r_53 = __nm_cat(t_32, &*{")"});
}
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
t_33 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_21);
t_34 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_33});
t_35 = __nm_cat(t_34, &*{" < "});
t_36 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_37 = __nm_cat(t_35, &*{t_36});
r_53 = __nm_cat(t_37, &*{")"});
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
t_38 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_21);
t_39 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_38});
t_40 = __nm_cat(t_39, &*{" <= "});
t_41 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_42 = __nm_cat(t_40, &*{t_41});
r_53 = __nm_cat(t_42, &*{")"});
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
t_43 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_21);
t_44 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_43});
t_45 = __nm_cat(t_44, &*{" > "});
t_46 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_47 = __nm_cat(t_45, &*{t_46});
r_53 = __nm_cat(t_47, &*{")"});
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
t_48 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_21);
t_49 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_48});
t_50 = __nm_cat(t_49, &*{" >= "});
t_51 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_52 = __nm_cat(t_50, &*{t_51});
r_53 = __nm_cat(t_52, &*{")"});
}
_ => {
__nm_trap();
}
}
}
r_164 = r_53;
return r_164;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o1(mut v_93: Tstrata_types_Expr, mut v_94: Tstrata_types_Expr, mut v_95: Tstrata_types_Expr, mut v_96: Tstrata_types_Expr) -> Arc<String> {
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut r_164: Arc<String>;
t_97 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_93);
t_98 = __nm_cat(__nm_tc03d9f88b4b8fd69(), &*{t_97});
t_99 = __nm_cat(t_98, &*{", "});
t_100 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_94);
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = __nm_cat(t_101, &*{", "});
t_103 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_95);
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = __nm_cat(t_104, &*{", "});
t_106 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_96);
t_107 = __nm_cat(t_105, &*{t_106});
r_164 = __nm_cat(t_107, &*{")"});
return r_164;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o2(mut v_119: Tstrata_types_ArithOp, mut v_120: Tstrata_types_Expr, mut v_121: Tstrata_types_Expr) -> Arc<String> {
let mut r_137: Arc<String>;
let mut r_164: Arc<String>;
{ let __nm_s = v_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
t_122 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_120);
t_123 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_122});
t_124 = __nm_cat(t_123, &*{" + "});
t_125 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_121);
t_126 = __nm_cat(t_124, &*{t_125});
r_137 = __nm_cat(t_126, &*{")"});
}
__nm_Tstrata_types_ArithOp::C1 => {
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
t_127 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_120);
t_128 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_127});
t_129 = __nm_cat(t_128, &*{" - "});
t_130 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_121);
t_131 = __nm_cat(t_129, &*{t_130});
r_137 = __nm_cat(t_131, &*{")"});
}
__nm_Tstrata_types_ArithOp::C2 => {
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
t_132 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_120);
t_133 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_132});
t_134 = __nm_cat(t_133, &*{" * "});
t_135 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_121);
t_136 = __nm_cat(t_134, &*{t_135});
r_137 = __nm_cat(t_136, &*{")"});
}
_ => {
__nm_trap();
}
}
}
r_164 = r_137;
return r_164;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o3(mut v_145: Tstrata_types_DurationUnit, mut v_146: Tstrata_types_Expr) -> Arc<String> {
let mut r_153: Arc<String>;
let mut r_164: Arc<String>;
{ let __nm_s = v_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
t_147 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_146);
t_148 = __nm_cat(__nm_t1e384b53d9f9f063(), &*{t_147});
r_153 = __nm_cat(t_148, &*{")"});
}
__nm_Tstrata_types_DurationUnit::C1 => {
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
t_149 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_146);
t_150 = __nm_cat(__nm_t385bf7f3e66b4eba(), &*{t_149});
r_153 = __nm_cat(t_150, &*{")"});
}
__nm_Tstrata_types_DurationUnit::C2 => {
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
t_151 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_146);
t_152 = __nm_cat(__nm_taf8b082d79710d8e(), &*{t_151});
r_153 = __nm_cat(t_152, &*{")"});
}
_ => {
__nm_trap();
}
}
}
r_164 = r_153;
return r_164;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut r_590: Tstrata_types_Result_5281cd8e;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
let mut t_1: Tstrata_types_Shape;
v_0 = __f0;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_78636de6(v_0);
r_590 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_1)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_2: Tstrata_types_Scope;
let mut v_3: Arc<String>;
let mut t_4: Tstd_Option_ac72a09a;
let mut t_5: Tstrata_types_Result_5281cd8e;
let mut r_8: Tstrata_types_Result_5281cd8e;
v_2 = __f0;
v_3 = __f1;
t_4 = __nm_ce976b50b3a22bcf2();
t_5 = k_strata_kernel_model_core_tenant_rule_lan_0a42b42b_u(a1, t_4, v_2, v_3);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_6: Tstrata_types_Shape;
v_6 = __f0;
r_8 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_6)) };
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_7: Arc<String>;
v_7 = __f0;
r_8 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_7)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_9: Tstrata_types_Scope;
let mut v_10: Arc<String>;
let mut v_11: Arc<String>;
v_9 = __f0;
v_10 = __f1;
v_11 = __f2;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o0(a1, v_10, v_9, v_11);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_21: Arc<String>;
let mut t_22: u8;
let mut t_23: u8;
let mut r_25: Tstrata_types_Result_5281cd8e;
v_21 = __f0;
t_22 = (&*(a1.f_3))(v_21.clone());
t_23 = ((t_22) ^ (1u8));
if (t_23) != 0 {
let mut t_24: Arc<String>;
t_24 = __nm_cat(__nm_t513d116cad0cd4f3(), &*{v_21});
r_25 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_24)) };
} else {
r_25 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9();
}
r_590 = r_25;
}
__nm_Tstrata_types_Expr::C4 => {
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920();
}
__nm_Tstrata_types_Expr::C5 => {
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_26: Tstrata_types_RoleId;
let mut t_27: u8;
let mut t_28: u8;
let mut r_30: Tstrata_types_Result_5281cd8e;
v_26 = __f0;
t_27 = (&*(a1.f_4))(v_26.f_0.clone());
t_28 = ((t_27) ^ (1u8));
if (t_28) != 0 {
let mut t_29: Arc<String>;
t_29 = __nm_cat(__nm_tb5ba4a5ffaf0c601(), &*{v_26.f_0});
r_30 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_29)) };
} else {
r_30 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
r_590 = r_30;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_31: Tstrata_types_Expr;
v_31 = __f0;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o1(v_31, a1);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_41: Arc<Vec<Tstrata_types_Expr>>;
v_41 = __f0;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o2(v_41, a1);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_59: Arc<Vec<Tstrata_types_Expr>>;
v_59 = __f0;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o3(v_59, a1);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_77: Tstrata_types_CmpOp;
let mut v_78: Tstrata_types_Expr;
let mut v_79: Tstrata_types_Expr;
v_77 = __f0;
v_78 = __f1;
v_79 = __f2;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o4(v_77, v_78, a1, v_79);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_265: Tstrata_types_Expr;
let mut v_266: Tstrata_types_Expr;
v_265 = __f0;
v_266 = __f1;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o5(v_265, a1, v_266);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_280: Tstrata_types_Expr;
let mut t_281: Tstrata_types_Result_5281cd8e;
let mut r_284: Tstrata_types_Result_5281cd8e;
v_280 = __f0;
t_281 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_280, a1);
{ let __nm_s = t_281;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
r_284 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_283: Arc<String>;
v_283 = __f0;
r_284 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_283)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_284;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_285: Tstrata_types_Expr;
v_285 = __f0;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o6(v_285, a1);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_295: Tstrata_types_Expr;
v_295 = __f0;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o7(v_295, a1);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_305: Tstrata_types_Expr;
let mut v_306: Tstrata_types_Expr;
v_305 = __f0;
v_306 = __f1;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o8(v_305, a1, v_306);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_328: Tstrata_types_Expr;
let mut v_329: Tstrata_types_Expr;
v_328 = __f0;
v_329 = __f1;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o9(v_328, a1, v_329);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_348: Tstrata_types_Expr;
v_348 = __f0;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o10(v_348, a1);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_358: Tstrata_types_Expr;
v_358 = __f0;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o11(v_358, a1);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_368: Tstrata_types_Expr;
v_368 = __f0;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o12(v_368, a1);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_378: Tstrata_types_Expr;
let mut v_379: Tstrata_types_Expr;
let mut v_380: Tstrata_types_Expr;
let mut v_381: Tstrata_types_Expr;
v_378 = __f0;
v_379 = __f1;
v_380 = __f2;
v_381 = __f3;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o13(v_378, a1, v_379, v_380, v_381);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_413: Tstrata_types_Expr;
let mut v_414: Tstrata_types_Expr;
let mut v_415: Tstrata_types_Expr;
v_413 = __f0;
v_414 = __f1;
v_415 = __f2;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o14(v_413, a1, v_414, v_415);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_452: Tstrata_types_ArithOp;
let mut v_453: Tstrata_types_Expr;
let mut v_454: Tstrata_types_Expr;
v_452 = __f0;
v_453 = __f1;
v_454 = __f2;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o15(v_452, v_453, a1, v_454);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_510: Tstrata_types_Expr;
let mut v_511: Tstrata_types_Expr;
v_510 = __f0;
v_511 = __f1;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o16(v_510, a1, v_511);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_530: Tstrata_types_DurationUnit;
let mut v_531: Tstrata_types_Expr;
v_530 = __f0;
v_531 = __f1;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o17(v_530, v_531, a1);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_560: Tstrata_types_Expr;
let mut v_561: Tstrata_types_Expr;
v_560 = __f0;
v_561 = __f1;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o18(v_560, a1, v_561);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_580: Tstrata_types_Expr;
v_580 = __f0;
r_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o19(v_580, a1);
}
_ => {
__nm_trap();
}
}
}
return r_590;
}

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9__nm_init() -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_cc01e2d1470e37137();
return Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9() -> Tstrata_types_Result_5281cd8e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
let mut t_2: Arc<Vec<Tstrata_types_Shape>>;
let mut t_3: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = __nm_c3c38e3731f53ecd3();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_3 = __nm_ca4031d6280991d54();
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a() -> Arc<Vec<Tstrata_types_Shape>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
let mut t_2: Arc<Vec<Tstrata_types_Shape>>;
let mut t_3: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = __nm_c0d1130738e181488();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_3 = __nm_c36c1606ce0a834a8();
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0() -> Arc<Vec<Tstrata_types_Shape>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920__nm_init() -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_ca4031d6280991d54();
return Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920() -> Tstrata_types_Result_5281cd8e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9__nm_init() -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_c0d1130738e181488();
return Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9() -> Tstrata_types_Result_5281cd8e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k57fdc359__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
let mut t_2: Arc<Vec<Tstrata_types_Shape>>;
let mut t_3: Tstrata_types_Shape;
let mut t_4: Arc<Vec<Tstrata_types_Shape>>;
let mut t_5: Tstrata_types_Shape;
let mut t_6: Arc<Vec<Tstrata_types_Shape>>;
let mut t_7: Tstrata_types_Shape;
let mut t_8: Arc<Vec<Tstrata_types_Shape>>;
let mut t_9: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = __nm_c3c38e3731f53ecd3();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_3 = __nm_ca4031d6280991d54();
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_5 = __nm_c849d5159edbca3dc();
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_7 = __nm_ca9fda66cd665eaa2();
t_8 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_9 = __nm_c0d1130738e181488();
return { let mut __t = t_8; let __v = t_9; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k57fdc359() -> Arc<Vec<Tstrata_types_Shape>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k57fdc359, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k57fdc359__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44__nm_init() -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_ca9fda66cd665eaa2();
return Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44() -> Tstrata_types_Result_5281cd8e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = __nm_c0d1130738e181488();
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be() -> Arc<Vec<Tstrata_types_Shape>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = __nm_c36c1606ce0a834a8();
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794() -> Arc<Vec<Tstrata_types_Shape>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = __nm_ca4031d6280991d54();
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9() -> Arc<Vec<Tstrata_types_Shape>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
let mut t_2: Arc<Vec<Tstrata_types_Shape>>;
let mut t_3: Tstrata_types_Shape;
let mut t_4: Arc<Vec<Tstrata_types_Shape>>;
let mut t_5: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = __nm_c3c38e3731f53ecd3();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_3 = __nm_ca4031d6280991d54();
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_5 = __nm_c0d1130738e181488();
return { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090() -> Arc<Vec<Tstrata_types_Shape>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2__nm_init() -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_c3c38e3731f53ecd3();
return Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2() -> Tstrata_types_Result_5281cd8e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = __nm_ca9fda66cd665eaa2();
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f() -> Arc<Vec<Tstrata_types_Shape>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = __nm_c849d5159edbca3dc();
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3() -> Arc<Vec<Tstrata_types_Shape>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = __nm_c3c38e3731f53ecd3();
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd() -> Arc<Vec<Tstrata_types_Shape>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd, k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o0(mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_10: Arc<String>, mut v_9: Tstrata_types_Scope, mut v_11: Arc<String>) -> Tstrata_types_Result_5281cd8e {
let mut t_12: Tstrata_types_Result_6525f067;
let mut r_20: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_12 = (&*(a1.f_1.clone()))(v_10.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_14: Tstd_Option_ac72a09a;
let mut t_15: Tstrata_types_Result_5281cd8e;
let mut r_18: Tstrata_types_Result_5281cd8e;
t_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_10)) };
t_15 = k_strata_kernel_model_core_tenant_rule_lan_0a42b42b_u(a1, t_14, v_9, v_11);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_16: Tstrata_types_Shape;
v_16 = __f0;
r_18 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_16)) };
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_17: Arc<String>;
v_17 = __f0;
r_18 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_17)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_18;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_19: Arc<String>;
v_19 = __f0;
r_20 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_19)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_20;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o1(mut v_31: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_32: Tstrata_types_Result_5281cd8e;
let mut r_40: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_32 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_31, a1);
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_33: Tstrata_types_Shape;
let mut t_34: Arc<Vec<Tstrata_types_Shape>>;
let mut t_35: Tstrata_types_Result_6525f067;
let mut r_38: Tstrata_types_Result_5281cd8e;
v_33 = __f0;
t_34 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f();
t_35 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_33, t_34, __nm_te3ca256e584378cb());
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_38 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_37: Arc<String>;
v_37 = __f0;
r_38 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_37)) };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_38;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_39: Arc<String>;
v_39 = __f0;
r_40 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_39)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_40;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o10(mut v_348: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_349: Tstrata_types_Result_5281cd8e;
let mut r_357: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_349 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_348, a1);
{ let __nm_s = t_349;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_350: Tstrata_types_Shape;
let mut t_351: Arc<Vec<Tstrata_types_Shape>>;
let mut t_352: Tstrata_types_Result_6525f067;
let mut r_355: Tstrata_types_Result_5281cd8e;
v_350 = __f0;
t_351 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_352 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_350, t_351, __nm_t525b8a727ecb8f16());
{ let __nm_s = t_352;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_355 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_354: Arc<String>;
v_354 = __f0;
r_355 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_354)) };
}
_ => {
__nm_trap();
}
}
}
r_357 = r_355;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_356: Arc<String>;
v_356 = __f0;
r_357 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_356)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_357;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o11(mut v_358: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_359: Tstrata_types_Result_5281cd8e;
let mut r_367: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_359 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_358, a1);
{ let __nm_s = t_359;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_360: Tstrata_types_Shape;
let mut t_361: Arc<Vec<Tstrata_types_Shape>>;
let mut t_362: Tstrata_types_Result_6525f067;
let mut r_365: Tstrata_types_Result_5281cd8e;
v_360 = __f0;
t_361 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_362 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_360, t_361, __nm_tc010e61e87718a88());
{ let __nm_s = t_362;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_365 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_364: Arc<String>;
v_364 = __f0;
r_365 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_364)) };
}
_ => {
__nm_trap();
}
}
}
r_367 = r_365;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_366: Arc<String>;
v_366 = __f0;
r_367 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_366)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_367;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o12(mut v_368: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_369: Tstrata_types_Result_5281cd8e;
let mut r_377: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_369 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_368, a1);
{ let __nm_s = t_369;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_370: Tstrata_types_Shape;
let mut t_371: Arc<Vec<Tstrata_types_Shape>>;
let mut t_372: Tstrata_types_Result_6525f067;
let mut r_375: Tstrata_types_Result_5281cd8e;
v_370 = __f0;
t_371 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_372 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_370, t_371, __nm_t79aef6c576b4c77a());
{ let __nm_s = t_372;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_375 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_374: Arc<String>;
v_374 = __f0;
r_375 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_374)) };
}
_ => {
__nm_trap();
}
}
}
r_377 = r_375;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_376: Arc<String>;
v_376 = __f0;
r_377 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_376)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_377;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o13(mut v_378: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_379: Tstrata_types_Expr, mut v_380: Tstrata_types_Expr, mut v_381: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_382: Tstrata_types_Result_5281cd8e;
let mut r_412: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_382 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_378, a1.clone());
{ let __nm_s = t_382;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_383: Tstrata_types_Shape;
let mut t_384: Arc<Vec<Tstrata_types_Shape>>;
let mut t_385: Tstrata_types_Result_6525f067;
let mut r_410: Tstrata_types_Result_5281cd8e;
v_383 = __f0;
t_384 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3();
t_385 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_383, t_384, __nm_t7b97bd8aec032247());
{ let __nm_s = t_385;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_387: Tstrata_types_Result_5281cd8e;
let mut r_408: Tstrata_types_Result_5281cd8e;
t_387 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_379, a1.clone());
{ let __nm_s = t_387;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_388: Tstrata_types_Shape;
let mut t_389: Arc<Vec<Tstrata_types_Shape>>;
let mut t_390: Tstrata_types_Result_6525f067;
let mut r_406: Tstrata_types_Result_5281cd8e;
v_388 = __f0;
t_389 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3();
t_390 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_388, t_389, __nm_t7b97bd8aec032247());
{ let __nm_s = t_390;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_392: Tstrata_types_Result_bf59562b;
let mut r_404: Tstrata_types_Result_5281cd8e;
t_392 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_380);
{ let __nm_s = t_392;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_393: Arc<String>;
let mut t_394: Tstrata_types_Result_bf59562b;
let mut r_402: Tstrata_types_Result_5281cd8e;
v_393 = __f0;
t_394 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_381);
{ let __nm_s = t_394;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_395: Arc<String>;
let mut t_396: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>;
let mut t_397: Tstrata_types_Result_6525f067;
let mut r_400: Tstrata_types_Result_5281cd8e;
v_395 = __f0;
t_396 = (&*(a1.f_2))(v_393);
t_397 = (&*(t_396))(v_395);
{ let __nm_s = t_397;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_400 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_399: Arc<String>;
v_399 = __f0;
r_400 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_399)) };
}
_ => {
__nm_trap();
}
}
}
r_402 = r_400;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_401: Arc<String>;
v_401 = __f0;
r_402 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_401)) };
}
_ => {
__nm_trap();
}
}
}
r_404 = r_402;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_403: Arc<String>;
v_403 = __f0;
r_404 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_403)) };
}
_ => {
__nm_trap();
}
}
}
r_406 = r_404;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_405: Arc<String>;
v_405 = __f0;
r_406 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_405)) };
}
_ => {
__nm_trap();
}
}
}
r_408 = r_406;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_407: Arc<String>;
v_407 = __f0;
r_408 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_407)) };
}
_ => {
__nm_trap();
}
}
}
r_410 = r_408;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_409: Arc<String>;
v_409 = __f0;
r_410 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_409)) };
}
_ => {
__nm_trap();
}
}
}
r_412 = r_410;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_411: Arc<String>;
v_411 = __f0;
r_412 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_411)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_412;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o14(mut v_413: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_414: Tstrata_types_Expr, mut v_415: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_416: Tstrata_types_Result_5281cd8e;
let mut r_451: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_416 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_413, a1.clone());
{ let __nm_s = t_416;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_417: Tstrata_types_Shape;
let mut t_418: Arc<Vec<Tstrata_types_Shape>>;
let mut t_419: Tstrata_types_Result_6525f067;
let mut r_449: Tstrata_types_Result_5281cd8e;
v_417 = __f0;
t_418 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f();
t_419 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_417, t_418, __nm_t4ead36615eb69424());
{ let __nm_s = t_419;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_421: Tstrata_types_Result_5281cd8e;
let mut r_447: Tstrata_types_Result_5281cd8e;
t_421 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_414, a1.clone());
{ let __nm_s = t_421;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_422: Tstrata_types_Shape;
let mut t_423: Tstrata_types_Result_5281cd8e;
let mut r_445: Tstrata_types_Result_5281cd8e;
v_422 = __f0;
t_423 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_415, a1);
{ let __nm_s = t_423;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_424: Tstrata_types_Shape;
let mut t_425: Tstrata_types_Shape;
let mut t_426: u8;
let mut t_427: u8;
let mut t_428: Tstrata_types_Shape;
let mut t_429: u8;
let mut t_430: u8;
let mut t_431: u8;
let mut t_432: u8;
let mut t_433: u8;
let mut t_434: u8;
let mut r_443: Tstrata_types_Result_5281cd8e;
v_424 = __f0;
t_425 = __nm_cc01e2d1470e37137();
t_426 = k_strata_types_Shape_eq_003b5d33_u(v_422.clone(), t_425);
t_427 = ((t_426) ^ (1u8));
t_428 = __nm_cc01e2d1470e37137();
t_429 = k_strata_types_Shape_eq_003b5d33_u(v_424.clone(), t_428);
t_430 = ((t_429) ^ (1u8));
t_431 = ((t_427) & (t_430));
t_432 = k_strata_types_Shape_eq_003b5d33_u(v_422.clone(), v_424.clone());
t_433 = ((t_432) ^ (1u8));
t_434 = ((t_431) & (t_433));
if (t_434) != 0 {
let mut t_435: Arc<String>;
let mut t_436: Arc<String>;
let mut t_437: Arc<String>;
let mut t_438: Arc<String>;
let mut t_439: Arc<String>;
t_435 = k_strata_kernel_debug_types_Shape_d236c0b5(v_422);
t_436 = __nm_cat(__nm_tdbf819a6f7a481a8(), &*{t_435});
t_437 = __nm_cat(t_436, &*{" and "});
t_438 = k_strata_kernel_debug_types_Shape_d236c0b5(v_424);
t_439 = __nm_cat(t_437, &*{t_438});
r_443 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_439)) };
} else {
let mut t_440: Tstrata_types_Shape;
let mut t_441: u8;
let mut r_442: Tstrata_types_Result_5281cd8e;
t_440 = __nm_cc01e2d1470e37137();
t_441 = k_strata_types_Shape_eq_003b5d33_u(v_422.clone(), t_440);
if (t_441) != 0 {
r_442 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_424)) };
} else {
r_442 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_422)) };
}
r_443 = r_442;
}
r_445 = r_443;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_444: Arc<String>;
v_444 = __f0;
r_445 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_444)) };
}
_ => {
__nm_trap();
}
}
}
r_447 = r_445;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_446: Arc<String>;
v_446 = __f0;
r_447 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_446)) };
}
_ => {
__nm_trap();
}
}
}
r_449 = r_447;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_448: Arc<String>;
v_448 = __f0;
r_449 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_448)) };
}
_ => {
__nm_trap();
}
}
}
r_451 = r_449;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_450: Arc<String>;
v_450 = __f0;
r_451 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_450)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_451;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o15(mut v_452: Tstrata_types_ArithOp, mut v_453: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_454: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut r_509: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
{ let __nm_s = v_452;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
let mut t_455: Tstrata_types_Result_5281cd8e;
let mut r_472: Tstrata_types_Result_5281cd8e;
t_455 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_453, a1.clone());
{ let __nm_s = t_455;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_456: Tstrata_types_Shape;
let mut t_457: Arc<Vec<Tstrata_types_Shape>>;
let mut t_458: Tstrata_types_Result_6525f067;
let mut r_470: Tstrata_types_Result_5281cd8e;
v_456 = __f0;
t_457 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a();
t_458 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_456.clone(), t_457, __nm_tbeebe9748c706a7f());
{ let __nm_s = t_458;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_460: Tstrata_types_Result_5281cd8e;
let mut r_468: Tstrata_types_Result_5281cd8e;
t_460 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_454, a1);
{ let __nm_s = t_460;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_461: Tstrata_types_Shape;
let mut t_462: Arc<Vec<Tstrata_types_Shape>>;
let mut t_463: Tstrata_types_Result_6525f067;
let mut r_466: Tstrata_types_Result_5281cd8e;
v_461 = __f0;
t_462 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_463 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_461, t_462, __nm_tbeebe9748c706a7f());
{ let __nm_s = t_463;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_466 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_456)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_465: Arc<String>;
v_465 = __f0;
r_466 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_465)) };
}
_ => {
__nm_trap();
}
}
}
r_468 = r_466;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_467: Arc<String>;
v_467 = __f0;
r_468 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_467)) };
}
_ => {
__nm_trap();
}
}
}
r_470 = r_468;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_469: Arc<String>;
v_469 = __f0;
r_470 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_469)) };
}
_ => {
__nm_trap();
}
}
}
r_472 = r_470;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_471: Arc<String>;
v_471 = __f0;
r_472 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_471)) };
}
_ => {
__nm_trap();
}
}
}
r_509 = r_472;
}
__nm_Tstrata_types_ArithOp::C1 => {
let mut t_473: Tstrata_types_Result_5281cd8e;
let mut r_490: Tstrata_types_Result_5281cd8e;
t_473 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_453, a1.clone());
{ let __nm_s = t_473;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_474: Tstrata_types_Shape;
let mut t_475: Arc<Vec<Tstrata_types_Shape>>;
let mut t_476: Tstrata_types_Result_6525f067;
let mut r_488: Tstrata_types_Result_5281cd8e;
v_474 = __f0;
t_475 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a();
t_476 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_474.clone(), t_475, __nm_t3b8cd80840d11ba8());
{ let __nm_s = t_476;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_478: Tstrata_types_Result_5281cd8e;
let mut r_486: Tstrata_types_Result_5281cd8e;
t_478 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_454, a1);
{ let __nm_s = t_478;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_479: Tstrata_types_Shape;
let mut t_480: Arc<Vec<Tstrata_types_Shape>>;
let mut t_481: Tstrata_types_Result_6525f067;
let mut r_484: Tstrata_types_Result_5281cd8e;
v_479 = __f0;
t_480 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_481 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_479, t_480, __nm_t3b8cd80840d11ba8());
{ let __nm_s = t_481;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_484 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_474)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_483: Arc<String>;
v_483 = __f0;
r_484 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_483)) };
}
_ => {
__nm_trap();
}
}
}
r_486 = r_484;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_485: Arc<String>;
v_485 = __f0;
r_486 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_485)) };
}
_ => {
__nm_trap();
}
}
}
r_488 = r_486;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_487: Arc<String>;
v_487 = __f0;
r_488 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_487)) };
}
_ => {
__nm_trap();
}
}
}
r_490 = r_488;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_489: Arc<String>;
v_489 = __f0;
r_490 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_489)) };
}
_ => {
__nm_trap();
}
}
}
r_509 = r_490;
}
__nm_Tstrata_types_ArithOp::C2 => {
let mut t_491: Tstrata_types_Result_5281cd8e;
let mut r_508: Tstrata_types_Result_5281cd8e;
t_491 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_453, a1.clone());
{ let __nm_s = t_491;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_492: Tstrata_types_Shape;
let mut t_493: Arc<Vec<Tstrata_types_Shape>>;
let mut t_494: Tstrata_types_Result_6525f067;
let mut r_506: Tstrata_types_Result_5281cd8e;
v_492 = __f0;
t_493 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_494 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_492, t_493, __nm_tb9da67b8d20cad93());
{ let __nm_s = t_494;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_496: Tstrata_types_Result_5281cd8e;
let mut r_504: Tstrata_types_Result_5281cd8e;
t_496 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_454, a1);
{ let __nm_s = t_496;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_497: Tstrata_types_Shape;
let mut t_498: Arc<Vec<Tstrata_types_Shape>>;
let mut t_499: Tstrata_types_Result_6525f067;
let mut r_502: Tstrata_types_Result_5281cd8e;
v_497 = __f0;
t_498 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_499 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_497, t_498, __nm_tb9da67b8d20cad93());
{ let __nm_s = t_499;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_502 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_501: Arc<String>;
v_501 = __f0;
r_502 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_501)) };
}
_ => {
__nm_trap();
}
}
}
r_504 = r_502;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_503: Arc<String>;
v_503 = __f0;
r_504 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_503)) };
}
_ => {
__nm_trap();
}
}
}
r_506 = r_504;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_505: Arc<String>;
v_505 = __f0;
r_506 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_505)) };
}
_ => {
__nm_trap();
}
}
}
r_508 = r_506;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_507: Arc<String>;
v_507 = __f0;
r_508 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_507)) };
}
_ => {
__nm_trap();
}
}
}
r_509 = r_508;
}
_ => {
__nm_trap();
}
}
}
r_590 = r_509;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o16(mut v_510: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_511: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_512: Tstrata_types_Result_5281cd8e;
let mut r_529: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_512 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_510, a1.clone());
{ let __nm_s = t_512;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_513: Tstrata_types_Shape;
let mut t_514: Arc<Vec<Tstrata_types_Shape>>;
let mut t_515: Tstrata_types_Result_6525f067;
let mut r_527: Tstrata_types_Result_5281cd8e;
v_513 = __f0;
t_514 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9();
t_515 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_513, t_514, __nm_t0975288d0e7b577e());
{ let __nm_s = t_515;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_517: Tstrata_types_Result_5281cd8e;
let mut r_525: Tstrata_types_Result_5281cd8e;
t_517 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_511, a1);
{ let __nm_s = t_517;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_518: Tstrata_types_Shape;
let mut t_519: Arc<Vec<Tstrata_types_Shape>>;
let mut t_520: Tstrata_types_Result_6525f067;
let mut r_523: Tstrata_types_Result_5281cd8e;
v_518 = __f0;
t_519 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9();
t_520 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_518, t_519, __nm_t0975288d0e7b577e());
{ let __nm_s = t_520;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_523 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_522: Arc<String>;
v_522 = __f0;
r_523 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_522)) };
}
_ => {
__nm_trap();
}
}
}
r_525 = r_523;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_524: Arc<String>;
v_524 = __f0;
r_525 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_524)) };
}
_ => {
__nm_trap();
}
}
}
r_527 = r_525;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_526: Arc<String>;
v_526 = __f0;
r_527 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_526)) };
}
_ => {
__nm_trap();
}
}
}
r_529 = r_527;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_528: Arc<String>;
v_528 = __f0;
r_529 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_528)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_529;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o17(mut v_530: Tstrata_types_DurationUnit, mut v_531: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut r_559: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
{ let __nm_s = v_530;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
let mut t_532: Tstrata_types_Result_5281cd8e;
let mut r_540: Tstrata_types_Result_5281cd8e;
t_532 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_531, a1);
{ let __nm_s = t_532;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_533: Tstrata_types_Shape;
let mut t_534: Arc<Vec<Tstrata_types_Shape>>;
let mut t_535: Tstrata_types_Result_6525f067;
let mut r_538: Tstrata_types_Result_5281cd8e;
v_533 = __f0;
t_534 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_535 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_533, t_534, __nm_teb79b8839102eddf());
{ let __nm_s = t_535;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_538 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_537: Arc<String>;
v_537 = __f0;
r_538 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_537)) };
}
_ => {
__nm_trap();
}
}
}
r_540 = r_538;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_539: Arc<String>;
v_539 = __f0;
r_540 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_539)) };
}
_ => {
__nm_trap();
}
}
}
r_559 = r_540;
}
__nm_Tstrata_types_DurationUnit::C1 => {
let mut t_541: Tstrata_types_Result_5281cd8e;
let mut r_549: Tstrata_types_Result_5281cd8e;
t_541 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_531, a1);
{ let __nm_s = t_541;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_542: Tstrata_types_Shape;
let mut t_543: Arc<Vec<Tstrata_types_Shape>>;
let mut t_544: Tstrata_types_Result_6525f067;
let mut r_547: Tstrata_types_Result_5281cd8e;
v_542 = __f0;
t_543 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_544 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_542, t_543, __nm_tfcf780d655761898());
{ let __nm_s = t_544;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_547 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_546: Arc<String>;
v_546 = __f0;
r_547 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_546)) };
}
_ => {
__nm_trap();
}
}
}
r_549 = r_547;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_548: Arc<String>;
v_548 = __f0;
r_549 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_548)) };
}
_ => {
__nm_trap();
}
}
}
r_559 = r_549;
}
__nm_Tstrata_types_DurationUnit::C2 => {
let mut t_550: Tstrata_types_Result_5281cd8e;
let mut r_558: Tstrata_types_Result_5281cd8e;
t_550 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_531, a1);
{ let __nm_s = t_550;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_551: Tstrata_types_Shape;
let mut t_552: Arc<Vec<Tstrata_types_Shape>>;
let mut t_553: Tstrata_types_Result_6525f067;
let mut r_556: Tstrata_types_Result_5281cd8e;
v_551 = __f0;
t_552 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_553 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_551, t_552, __nm_t016f98a9635c7c33());
{ let __nm_s = t_553;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_556 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_555: Arc<String>;
v_555 = __f0;
r_556 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_555)) };
}
_ => {
__nm_trap();
}
}
}
r_558 = r_556;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_557: Arc<String>;
v_557 = __f0;
r_558 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_557)) };
}
_ => {
__nm_trap();
}
}
}
r_559 = r_558;
}
_ => {
__nm_trap();
}
}
}
r_590 = r_559;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o18(mut v_560: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_561: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_562: Tstrata_types_Result_5281cd8e;
let mut r_579: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_562 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_560, a1.clone());
{ let __nm_s = t_562;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_563: Tstrata_types_Shape;
let mut t_564: Arc<Vec<Tstrata_types_Shape>>;
let mut t_565: Tstrata_types_Result_6525f067;
let mut r_577: Tstrata_types_Result_5281cd8e;
v_563 = __f0;
t_564 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_565 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_563, t_564, __nm_t5ecffb9a4a99476b());
{ let __nm_s = t_565;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_567: Tstrata_types_Result_5281cd8e;
let mut r_575: Tstrata_types_Result_5281cd8e;
t_567 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_561, a1);
{ let __nm_s = t_567;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_568: Tstrata_types_Shape;
let mut t_569: Arc<Vec<Tstrata_types_Shape>>;
let mut t_570: Tstrata_types_Result_6525f067;
let mut r_573: Tstrata_types_Result_5281cd8e;
v_568 = __f0;
t_569 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_570 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_568, t_569, __nm_t5ecffb9a4a99476b());
{ let __nm_s = t_570;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_573 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_572: Arc<String>;
v_572 = __f0;
r_573 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_572)) };
}
_ => {
__nm_trap();
}
}
}
r_575 = r_573;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_574: Arc<String>;
v_574 = __f0;
r_575 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_574)) };
}
_ => {
__nm_trap();
}
}
}
r_577 = r_575;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_576: Arc<String>;
v_576 = __f0;
r_577 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_576)) };
}
_ => {
__nm_trap();
}
}
}
r_579 = r_577;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_578: Arc<String>;
v_578 = __f0;
r_579 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_578)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_579;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o19(mut v_580: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_581: Tstrata_types_Result_5281cd8e;
let mut r_589: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_581 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_580, a1);
{ let __nm_s = t_581;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_582: Tstrata_types_Shape;
let mut t_583: Arc<Vec<Tstrata_types_Shape>>;
let mut t_584: Tstrata_types_Result_6525f067;
let mut r_587: Tstrata_types_Result_5281cd8e;
v_582 = __f0;
t_583 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k57fdc359();
t_584 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_582, t_583, __nm_t147bb94a94d87089());
{ let __nm_s = t_584;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_587 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_586: Arc<String>;
v_586 = __f0;
r_587 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_586)) };
}
_ => {
__nm_trap();
}
}
}
r_589 = r_587;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_588: Arc<String>;
v_588 = __f0;
r_589 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_588)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_589;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o2(mut v_41: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_42: Tstrata_types_Result_6525f067;
let mut t_43: Tstrata_types_Result_6525f067;
let mut t_45: u64;
let mut t_46: u64;
let mut r_58: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_42 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6();
t_43 = t_42;
t_45 = 0u64;
t_46 = (v_41.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.check");
let mut t_44: Tstrata_types_Expr;
let mut r_55: Tstrata_types_Result_6525f067;
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = v_41[__nm_ix(t_45)].clone();
{ let __nm_s = t_43.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_49: Tstrata_types_Result_5281cd8e;
let mut r_53: Tstrata_types_Result_6525f067;
t_49 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_44, a1.clone());
{ let __nm_s = t_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_50: Tstrata_types_Shape;
let mut t_51: Arc<Vec<Tstrata_types_Shape>>;
v_50 = __f0;
t_51 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f();
r_53 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_50, t_51, __nm_t4745d70ea658f83f());
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_52: Arc<String>;
v_52 = __f0;
r_53 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_52)) };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_55 = t_43;
}
_ => {
__nm_trap();
}
}
}
t_43 = r_55;
t_45 = (t_45).wrapping_add(1u64);
}
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_58 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_57: Arc<String>;
v_57 = __f0;
r_58 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_57)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_58;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o3(mut v_59: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_60: Tstrata_types_Result_6525f067;
let mut t_61: Tstrata_types_Result_6525f067;
let mut t_63: u64;
let mut t_64: u64;
let mut r_76: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_60 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6();
t_61 = t_60;
t_63 = 0u64;
t_64 = (v_59.len() as u64);
'l_L_65: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.check");
let mut t_62: Tstrata_types_Expr;
let mut r_73: Tstrata_types_Result_6525f067;
if ((((t_63) >= (t_64)) as u8)) != 0 {
break 'l_L_65;
} else {
}
t_62 = v_59[__nm_ix(t_63)].clone();
{ let __nm_s = t_61.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_5281cd8e;
let mut r_71: Tstrata_types_Result_6525f067;
t_67 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_62, a1.clone());
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_68: Tstrata_types_Shape;
let mut t_69: Arc<Vec<Tstrata_types_Shape>>;
v_68 = __f0;
t_69 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f();
r_71 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_68, t_69, __nm_t4745d70ea658f83f());
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_70: Arc<String>;
v_70 = __f0;
r_71 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_73 = t_61;
}
_ => {
__nm_trap();
}
}
}
t_61 = r_73;
t_63 = (t_63).wrapping_add(1u64);
}
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_76 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_75: Arc<String>;
v_75 = __f0;
r_76 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_76;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o4(mut v_77: Tstrata_types_CmpOp, mut v_78: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_79: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut r_264: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
{ let __nm_s = v_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
let mut t_80: Tstrata_types_Result_5281cd8e;
let mut r_103: Tstrata_types_Result_5281cd8e;
t_80 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_78, a1.clone());
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_81: Tstrata_types_Shape;
let mut t_82: Tstrata_types_Result_5281cd8e;
let mut r_101: Tstrata_types_Result_5281cd8e;
v_81 = __f0;
t_82 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_79, a1);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_83: Tstrata_types_Shape;
let mut t_84: Tstrata_types_Shape;
let mut t_85: u8;
let mut t_86: u8;
let mut t_87: Tstrata_types_Shape;
let mut t_88: u8;
let mut t_89: u8;
let mut t_90: u8;
let mut t_91: u8;
let mut t_92: u8;
let mut t_93: u8;
let mut r_99: Tstrata_types_Result_5281cd8e;
v_83 = __f0;
t_84 = __nm_cc01e2d1470e37137();
t_85 = k_strata_types_Shape_eq_003b5d33_u(v_81.clone(), t_84);
t_86 = ((t_85) ^ (1u8));
t_87 = __nm_cc01e2d1470e37137();
t_88 = k_strata_types_Shape_eq_003b5d33_u(v_83.clone(), t_87);
t_89 = ((t_88) ^ (1u8));
t_90 = ((t_86) & (t_89));
t_91 = k_strata_types_Shape_eq_003b5d33_u(v_81.clone(), v_83.clone());
t_92 = ((t_91) ^ (1u8));
t_93 = ((t_90) & (t_92));
if (t_93) != 0 {
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
t_94 = k_strata_kernel_debug_types_Shape_d236c0b5(v_81);
t_95 = __nm_cat(__nm_tac64e6ddd81ce5da(), &*{t_94});
t_96 = __nm_cat(t_95, &*{" with "});
t_97 = k_strata_kernel_debug_types_Shape_d236c0b5(v_83);
t_98 = __nm_cat(t_96, &*{t_97});
r_99 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_98)) };
} else {
r_99 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_100: Arc<String>;
v_100 = __f0;
r_101 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_100)) };
}
_ => {
__nm_trap();
}
}
}
r_103 = r_101;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_102: Arc<String>;
v_102 = __f0;
r_103 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_102)) };
}
_ => {
__nm_trap();
}
}
}
r_264 = r_103;
}
__nm_Tstrata_types_CmpOp::C1 => {
let mut t_104: Tstrata_types_Result_5281cd8e;
let mut r_127: Tstrata_types_Result_5281cd8e;
t_104 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_78, a1.clone());
{ let __nm_s = t_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_105: Tstrata_types_Shape;
let mut t_106: Tstrata_types_Result_5281cd8e;
let mut r_125: Tstrata_types_Result_5281cd8e;
v_105 = __f0;
t_106 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_79, a1);
{ let __nm_s = t_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_107: Tstrata_types_Shape;
let mut t_108: Tstrata_types_Shape;
let mut t_109: u8;
let mut t_110: u8;
let mut t_111: Tstrata_types_Shape;
let mut t_112: u8;
let mut t_113: u8;
let mut t_114: u8;
let mut t_115: u8;
let mut t_116: u8;
let mut t_117: u8;
let mut r_123: Tstrata_types_Result_5281cd8e;
v_107 = __f0;
t_108 = __nm_cc01e2d1470e37137();
t_109 = k_strata_types_Shape_eq_003b5d33_u(v_105.clone(), t_108);
t_110 = ((t_109) ^ (1u8));
t_111 = __nm_cc01e2d1470e37137();
t_112 = k_strata_types_Shape_eq_003b5d33_u(v_107.clone(), t_111);
t_113 = ((t_112) ^ (1u8));
t_114 = ((t_110) & (t_113));
t_115 = k_strata_types_Shape_eq_003b5d33_u(v_105.clone(), v_107.clone());
t_116 = ((t_115) ^ (1u8));
t_117 = ((t_114) & (t_116));
if (t_117) != 0 {
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
t_118 = k_strata_kernel_debug_types_Shape_d236c0b5(v_105);
t_119 = __nm_cat(__nm_tac64e6ddd81ce5da(), &*{t_118});
t_120 = __nm_cat(t_119, &*{" with "});
t_121 = k_strata_kernel_debug_types_Shape_d236c0b5(v_107);
t_122 = __nm_cat(t_120, &*{t_121});
r_123 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_122)) };
} else {
r_123 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
r_125 = r_123;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_124: Arc<String>;
v_124 = __f0;
r_125 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_124)) };
}
_ => {
__nm_trap();
}
}
}
r_127 = r_125;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_126: Arc<String>;
v_126 = __f0;
r_127 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_126)) };
}
_ => {
__nm_trap();
}
}
}
r_264 = r_127;
}
_ => {
let mut t_128: Tstrata_types_Result_5281cd8e;
let mut r_161: Tstrata_types_Result_5281cd8e;
t_128 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_78, a1.clone());
{ let __nm_s = t_128;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_129: Tstrata_types_Shape;
let mut t_130: Tstrata_types_Result_5281cd8e;
let mut r_159: Tstrata_types_Result_5281cd8e;
v_129 = __f0;
t_130 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_79, a1);
{ let __nm_s = t_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_131: Tstrata_types_Shape;
let mut t_132: Tstrata_types_Shape;
let mut t_133: u8;
let mut t_134: u8;
let mut t_135: Tstrata_types_Shape;
let mut t_136: u8;
let mut t_137: u8;
let mut t_138: u8;
let mut t_139: u8;
let mut t_140: u8;
let mut t_141: u8;
let mut r_157: Tstrata_types_Result_5281cd8e;
v_131 = __f0;
t_132 = __nm_cc01e2d1470e37137();
t_133 = k_strata_types_Shape_eq_003b5d33_u(v_129.clone(), t_132);
t_134 = ((t_133) ^ (1u8));
t_135 = __nm_cc01e2d1470e37137();
t_136 = k_strata_types_Shape_eq_003b5d33_u(v_131.clone(), t_135);
t_137 = ((t_136) ^ (1u8));
t_138 = ((t_134) & (t_137));
t_139 = k_strata_types_Shape_eq_003b5d33_u(v_129.clone(), v_131.clone());
t_140 = ((t_139) ^ (1u8));
t_141 = ((t_138) & (t_140));
if (t_141) != 0 {
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
t_142 = k_strata_kernel_debug_types_Shape_d236c0b5(v_129);
t_143 = __nm_cat(__nm_tac64e6ddd81ce5da(), &*{t_142});
t_144 = __nm_cat(t_143, &*{" with "});
t_145 = k_strata_kernel_debug_types_Shape_d236c0b5(v_131);
t_146 = __nm_cat(t_144, &*{t_145});
r_157 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_146)) };
} else {
let mut t_147: Arc<Vec<Tstrata_types_Shape>>;
let mut t_148: Tstrata_types_Result_6525f067;
let mut r_156: Tstrata_types_Result_5281cd8e;
t_147 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090();
t_148 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_129, t_147, __nm_t85b8a7c4413c1b38());
{ let __nm_s = t_148;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_150: Arc<Vec<Tstrata_types_Shape>>;
let mut t_151: Tstrata_types_Result_6525f067;
let mut r_154: Tstrata_types_Result_5281cd8e;
t_150 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090();
t_151 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_131, t_150, __nm_t85b8a7c4413c1b38());
{ let __nm_s = t_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_154 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_153: Arc<String>;
v_153 = __f0;
r_154 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_153)) };
}
_ => {
__nm_trap();
}
}
}
r_156 = r_154;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_155: Arc<String>;
v_155 = __f0;
r_156 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_155)) };
}
_ => {
__nm_trap();
}
}
}
r_157 = r_156;
}
r_159 = r_157;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_158: Arc<String>;
v_158 = __f0;
r_159 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_158)) };
}
_ => {
__nm_trap();
}
}
}
r_161 = r_159;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_160: Arc<String>;
v_160 = __f0;
r_161 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_160)) };
}
_ => {
__nm_trap();
}
}
}
r_264 = r_161;
}
}
}
r_590 = r_264;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o5(mut v_265: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_266: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_267: Tstrata_types_Result_5281cd8e;
let mut r_279: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_267 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_265, a1.clone());
{ let __nm_s = t_267;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut t_269: Tstrata_types_Result_5281cd8e;
let mut r_277: Tstrata_types_Result_5281cd8e;
t_269 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_266, a1);
{ let __nm_s = t_269;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_270: Tstrata_types_Shape;
let mut t_271: Arc<Vec<Tstrata_types_Shape>>;
let mut t_272: Tstrata_types_Result_6525f067;
let mut r_275: Tstrata_types_Result_5281cd8e;
v_270 = __f0;
t_271 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794();
t_272 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_270, t_271, __nm_t7e15593219a5c010());
{ let __nm_s = t_272;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_275 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_274: Arc<String>;
v_274 = __f0;
r_275 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_274)) };
}
_ => {
__nm_trap();
}
}
}
r_277 = r_275;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_276: Arc<String>;
v_276 = __f0;
r_277 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_276)) };
}
_ => {
__nm_trap();
}
}
}
r_279 = r_277;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_278: Arc<String>;
v_278 = __f0;
r_279 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_278)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_279;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o6(mut v_285: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_286: Tstrata_types_Result_5281cd8e;
let mut r_294: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_286 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_285, a1);
{ let __nm_s = t_286;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_287: Tstrata_types_Shape;
let mut t_288: Arc<Vec<Tstrata_types_Shape>>;
let mut t_289: Tstrata_types_Result_6525f067;
let mut r_292: Tstrata_types_Result_5281cd8e;
v_287 = __f0;
t_288 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0();
t_289 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_287, t_288, __nm_tdaa18e78549b2fe7());
{ let __nm_s = t_289;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_292 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_291: Arc<String>;
v_291 = __f0;
r_292 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_291)) };
}
_ => {
__nm_trap();
}
}
}
r_294 = r_292;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_293: Arc<String>;
v_293 = __f0;
r_294 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_293)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_294;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o7(mut v_295: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_296: Tstrata_types_Result_5281cd8e;
let mut r_304: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_296 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_295, a1);
{ let __nm_s = t_296;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_297: Tstrata_types_Shape;
let mut t_298: Arc<Vec<Tstrata_types_Shape>>;
let mut t_299: Tstrata_types_Result_6525f067;
let mut r_302: Tstrata_types_Result_5281cd8e;
v_297 = __f0;
t_298 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_299 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_297, t_298, __nm_t36dcc78845bf56a2());
{ let __nm_s = t_299;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_302 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_301: Arc<String>;
v_301 = __f0;
r_302 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_301)) };
}
_ => {
__nm_trap();
}
}
}
r_304 = r_302;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_303: Arc<String>;
v_303 = __f0;
r_304 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_303)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_304;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o8(mut v_305: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_306: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_307: Tstrata_types_Result_5281cd8e;
let mut r_327: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_307 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_305, a1.clone());
{ let __nm_s = t_307;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_308: Tstrata_types_Shape;
let mut t_309: Tstrata_types_Result_5281cd8e;
let mut r_325: Tstrata_types_Result_5281cd8e;
v_308 = __f0;
t_309 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_306, a1);
{ let __nm_s = t_309;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_310: Tstrata_types_Shape;
let mut t_311: Arc<Vec<Tstrata_types_Shape>>;
let mut t_312: Tstrata_types_Result_6525f067;
let mut r_323: Tstrata_types_Result_5281cd8e;
v_310 = __f0;
t_311 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0();
t_312 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_308.clone(), t_311, __nm_t4baf4c15162fbb2b());
{ let __nm_s = t_312;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_314: Tstrata_types_Shape;
let mut t_315: u8;
let mut r_321: Tstrata_types_Result_5281cd8e;
t_314 = __nm_c0d1130738e181488();
t_315 = k_strata_types_Shape_eq_003b5d33_u(v_308, t_314);
if (t_315) != 0 {
let mut t_316: Arc<Vec<Tstrata_types_Shape>>;
let mut t_317: Tstrata_types_Result_6525f067;
let mut r_320: Tstrata_types_Result_5281cd8e;
t_316 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_317 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_310, t_316, __nm_t4baf4c15162fbb2b());
{ let __nm_s = t_317;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_320 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_319: Arc<String>;
v_319 = __f0;
r_320 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_319)) };
}
_ => {
__nm_trap();
}
}
}
r_321 = r_320;
} else {
r_321 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
r_323 = r_321;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_322: Arc<String>;
v_322 = __f0;
r_323 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_322)) };
}
_ => {
__nm_trap();
}
}
}
r_325 = r_323;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_324: Arc<String>;
v_324 = __f0;
r_325 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_324)) };
}
_ => {
__nm_trap();
}
}
}
r_327 = r_325;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_326: Arc<String>;
v_326 = __f0;
r_327 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_326)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_327;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o9(mut v_328: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_329: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_330: Tstrata_types_Result_5281cd8e;
let mut r_347: Tstrata_types_Result_5281cd8e;
let mut r_590: Tstrata_types_Result_5281cd8e;
t_330 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_328, a1.clone());
{ let __nm_s = t_330;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_331: Tstrata_types_Shape;
let mut t_332: Arc<Vec<Tstrata_types_Shape>>;
let mut t_333: Tstrata_types_Result_6525f067;
let mut r_345: Tstrata_types_Result_5281cd8e;
v_331 = __f0;
t_332 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_333 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_331, t_332, __nm_tf8052105d22ab7c5());
{ let __nm_s = t_333;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_335: Tstrata_types_Result_5281cd8e;
let mut r_343: Tstrata_types_Result_5281cd8e;
t_335 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_329, a1);
{ let __nm_s = t_335;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_336: Tstrata_types_Shape;
let mut t_337: Arc<Vec<Tstrata_types_Shape>>;
let mut t_338: Tstrata_types_Result_6525f067;
let mut r_341: Tstrata_types_Result_5281cd8e;
v_336 = __f0;
t_337 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_338 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_336, t_337, __nm_tf8052105d22ab7c5());
{ let __nm_s = t_338;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_341 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_340: Arc<String>;
v_340 = __f0;
r_341 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_340)) };
}
_ => {
__nm_trap();
}
}
}
r_343 = r_341;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_342: Arc<String>;
v_342 = __f0;
r_343 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_342)) };
}
_ => {
__nm_trap();
}
}
}
r_345 = r_343;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_344: Arc<String>;
v_344 = __f0;
r_345 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_344)) };
}
_ => {
__nm_trap();
}
}
}
r_347 = r_345;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_346: Arc<String>;
v_346 = __f0;
r_347 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_346)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_347;
return r_590;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(mut a0: Tstrata_types_Scope, mut a1: Arc<String>) -> Tstd_Option_4876a7a4 {
let mut r_30: Tstd_Option_4876a7a4;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
_ => {
let mut t_0: u8;
let mut r_9: Tstd_Option_4876a7a4;
t_0 = __nm_seq(&*{a1.as_str()}, &*{"$id"});
if (t_0) != 0 {
r_9 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e();
} else {
let mut t_1: u8;
let mut r_8: Tstd_Option_4876a7a4;
t_1 = __nm_seq(&*{a1.as_str()}, &*{"$version"});
if (t_1) != 0 {
r_8 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece();
} else {
let mut t_2: u8;
let mut r_7: Tstd_Option_4876a7a4;
t_2 = __nm_seq(&*{a1.as_str()}, &*{"$created_by"});
if (t_2) != 0 {
r_7 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d();
} else {
let mut t_3: u8;
let mut r_6: Tstd_Option_4876a7a4;
t_3 = __nm_seq(&*{a1.as_str()}, &*{"$created_at"});
if (t_3) != 0 {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504();
} else {
let mut t_4: u8;
let mut r_5: Tstd_Option_4876a7a4;
t_4 = __nm_seq(&*{a1}, &*{"$updated_at"});
if (t_4) != 0 {
r_5 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504();
} else {
r_5 = __nm_c0b211b0b6b0d61b4();
}
r_6 = r_5;
}
r_7 = r_6;
}
r_8 = r_7;
}
r_9 = r_8;
}
r_30 = r_9;
}
}
}
return r_30;
}

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_c849d5159edbca3dc();
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e() -> Tstd_Option_4876a7a4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e, k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_c3c38e3731f53ecd3();
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece() -> Tstd_Option_4876a7a4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece, k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_ca4031d6280991d54();
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504() -> Tstd_Option_4876a7a4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504, k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_c0d1130738e181488();
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d() -> Tstd_Option_4876a7a4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d, k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u(mut a0: Arc<Vec<u32>>, mut a1: Big, mut a2: Big, mut a3: Arc<String>) -> Tstrata_types_Result_30827ff8 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2");
let mut t_0: u8;
let mut r_58: Tstrata_types_Result_30827ff8;
t_0 = __nm_blt(a2.clone(), a1.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut x_2: u32;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_57: Tstrata_types_Result_30827ff8;
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_1, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &*{"array: out of bounds"});
} else {
}
x_2 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_3 = k_std_char_code_b1b749bb(x_2);
t_4 = Big::S(39i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
let mut t_6: Tstd_Tuple2_95bd9b77;
t_6 = Tstd_Tuple2_95bd9b77 { f_0: a2, f_1: a3 };
r_57 = Tstrata_types_Result_30827ff8 { v: Arc::new(__nm_Tstrata_types_Result_30827ff8::C0(t_6)) };
} else {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_56: Tstrata_types_Result_30827ff8;
let mut tcp_a0: Arc<Vec<u32>>;
let mut tcp_a1: Big;
let mut tcp_a2: Big;
let mut tcp_a3: Arc<String>;
t_7 = k_std_char_code_b1b749bb(x_2);
t_8 = Big::S(92i64);
t_9 = __nm_beq(t_7, t_8);
if (t_9) != 0 {
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: u8;
let mut r_48: Tstrata_types_Result_30827ff8;
t_10 = Big::S(1i64);
t_11 = __nm_badd(a2.clone(), t_10);
t_12 = __nm_ble(a1.clone(), t_11);
if (t_12) != 0 {
r_48 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b();
} else {
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: Big;
let mut x_16: u32;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u8;
let mut r_47: Tstrata_types_Result_30827ff8;
t_13 = Big::S(1i64);
t_14 = __nm_badd(a2.clone(), t_13);
t_15 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (__nm_ble(t_15, t_14.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &*{"array: out of bounds"});
} else {
}
x_16 = a0[__nm_ix(((__nm_btos(t_14)) as u64))].clone();
t_17 = k_std_char_code_b1b749bb(x_16);
t_18 = Big::S(110i64);
t_19 = __nm_beq(t_17, t_18);
if (t_19) != 0 {
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: Arc<Vec<Big>>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
t_20 = Big::S(1i64);
t_21 = __nm_badd(a2, t_20);
t_22 = Big::S(1i64);
t_23 = __nm_badd(t_21, t_22);
t_24 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kbebb6e9c();
t_25 = k_std_unicode_encode_7dd1ca56(t_24);
t_26 = __nm_cat(a3, &*{t_25});
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_23;
tcp_a3 = t_26;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: u8;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u8;
let mut t_33: u8;
let mut r_46: Tstrata_types_Result_30827ff8;
t_27 = k_std_char_code_b1b749bb(x_16);
t_28 = Big::S(39i64);
t_29 = __nm_beq(t_27, t_28);
t_30 = k_std_char_code_b1b749bb(x_16);
t_31 = Big::S(92i64);
t_32 = __nm_beq(t_30, t_31);
t_33 = ((t_29) | (t_32));
if (t_33) != 0 {
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Arc<Vec<Big>>;
let mut t_39: Big;
let mut t_40: Arc<Vec<Big>>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
t_34 = Big::S(1i64);
t_35 = __nm_badd(a2, t_34);
t_36 = Big::S(1i64);
t_37 = __nm_badd(t_35, t_36);
t_38 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012();
t_39 = k_std_char_code_b1b749bb(x_16);
t_40 = { let mut __t = t_38; let __v = t_39; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &mut __t, __v); __t };
t_41 = k_std_unicode_encode_7dd1ca56(t_40);
t_42 = __nm_cat(a3, &*{t_41});
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_37;
tcp_a3 = t_42;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
t_43 = k_strata_kernel_debug_char_094ea685(x_16);
t_44 = __nm_cat(__nm_tf8763beb3c5d0bbc(), &*{t_43});
t_45 = __nm_cat(t_44, &*{")"});
r_46 = Tstrata_types_Result_30827ff8 { v: Arc::new(__nm_Tstrata_types_Result_30827ff8::C1(t_45)) };
}
r_47 = r_46;
}
r_48 = r_47;
}
r_56 = r_48;
} else {
let mut t_49: Big;
let mut t_50: Big;
let mut t_51: Arc<Vec<Big>>;
let mut t_52: Big;
let mut t_53: Arc<Vec<Big>>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
t_49 = Big::S(1i64);
t_50 = __nm_badd(a2, t_49);
t_51 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012();
t_52 = k_std_char_code_b1b749bb(x_2);
t_53 = { let mut __t = t_51; let __v = t_52; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &mut __t, __v); __t };
t_54 = k_std_unicode_encode_7dd1ca56(t_53);
t_55 = __nm_cat(a3, &*{t_54});
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_50;
tcp_a3 = t_55;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
r_57 = r_56;
}
r_58 = r_57;
} else {
r_58 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k58d031dd();
}
return r_58;
}
}

fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k58d031dd__nm_init() -> Tstrata_types_Result_30827ff8 {
return Tstrata_types_Result_30827ff8 { v: Arc::new(__nm_Tstrata_types_Result_30827ff8::C1(__nm_t50b2d6e700a2b18a())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k58d031dd() -> Tstrata_types_Result_30827ff8 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k58d031dd, k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k58d031dd__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012, k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b__nm_init() -> Tstrata_types_Result_30827ff8 {
return Tstrata_types_Result_30827ff8 { v: Arc::new(__nm_Tstrata_types_Result_30827ff8::C1(__nm_t90bf7c5e860b5af5())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b() -> Tstrata_types_Result_30827ff8 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b, k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kbebb6e9c__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(10i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kbebb6e9c() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kbebb6e9c, k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kbebb6e9c__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut r_6: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = __nm_t77413b11a83af426();
}
__nm_Tstrata_types_Value::C1(__f0) => {
r_6 = __nm_t370f94ec1a1f27dc();
}
__nm_Tstrata_types_Value::C2(__f0) => {
r_6 = __nm_t9dc9fd89e92834aa();
}
__nm_Tstrata_types_Value::C3(__f0) => {
r_6 = __nm_ta59d23c59408040f();
}
__nm_Tstrata_types_Value::C4(__f0) => {
r_6 = __nm_t74fc3d2cefeeff3c();
}
__nm_Tstrata_types_Value::C5(__f0) => {
r_6 = __nm_tc4522a444aceff5b();
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_6 = __nm_td0d85b739f0d7558();
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_5/loop0");
let mut t_0: Tstd_Tuple2_ba8de39a;
let mut r_9: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a1, __nm_tb9da67b8d20cad93());
if (t_0.f_0) != 0 {
let mut t_1: Tstd_Tuple2_47d36745;
let mut r_7: Tstd_Tuple2_47d36745;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(t_0.f_1);
{ let __nm_s = t_1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_ArithOp;
let mut t_4: Tstrata_types_Expr;
let mut tcp_a0: Tstrata_types_Expr;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser;
v_2 = __f0;
t_3 = __nm_c113757257a8e0f77();
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(t_3, a0, v_2)) };
tcp_a0 = t_4;
tcp_a1 = t_1.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Tstrata_types_Result_51e0da99;
v_5 = __f0;
t_6 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_5)) };
r_7 = Tstd_Tuple2_47d36745 { f_0: t_6, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_9 = r_7;
} else {
let mut t_8: Tstrata_types_Result_51e0da99;
t_8 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a0)) };
r_9 = Tstd_Tuple2_47d36745 { f_0: t_8, f_1: t_0.f_1 };
}
return r_9;
}
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_47d36745;
let mut r_74: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(a0);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_1: Tstrata_types_Expr;
let mut t_2: Tstd_Tuple2_ba8de39a;
let mut r_71: Tstd_Tuple2_47d36745;
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_0.f_1, __nm_t96e15df6c9abf5b2());
if (t_2.f_0) != 0 {
let mut t_3: Tstd_Tuple2_47d36745;
let mut r_10: Tstd_Tuple2_47d36745;
t_3 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_2.f_1);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_CmpOp;
let mut t_6: Tstrata_types_Expr;
let mut t_7: Tstrata_types_Result_51e0da99;
v_4 = __f0;
t_5 = __nm_c39be7b67c33bbd00();
t_6 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_5, v_1, v_4)) };
t_7 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_6)) };
r_10 = Tstd_Tuple2_47d36745 { f_0: t_7, f_1: t_3.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Tstrata_types_Result_51e0da99;
v_8 = __f0;
t_9 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_8)) };
r_10 = Tstd_Tuple2_47d36745 { f_0: t_9, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_10;
} else {
let mut t_11: Tstd_Tuple2_ba8de39a;
let mut r_70: Tstd_Tuple2_47d36745;
t_11 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_2.f_1, __nm_te0d3970848af2c8f());
if (t_11.f_0) != 0 {
let mut t_12: Tstd_Tuple2_47d36745;
let mut r_19: Tstd_Tuple2_47d36745;
t_12 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_11.f_1);
{ let __nm_s = t_12.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_13: Tstrata_types_Expr;
let mut t_14: Tstrata_types_CmpOp;
let mut t_15: Tstrata_types_Expr;
let mut t_16: Tstrata_types_Result_51e0da99;
v_13 = __f0;
t_14 = __nm_c948c4bcc47824dab();
t_15 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_14, v_1, v_13)) };
t_16 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_15)) };
r_19 = Tstd_Tuple2_47d36745 { f_0: t_16, f_1: t_12.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_17: Arc<String>;
let mut t_18: Tstrata_types_Result_51e0da99;
v_17 = __f0;
t_18 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_17)) };
r_19 = Tstd_Tuple2_47d36745 { f_0: t_18, f_1: t_12.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_19;
} else {
let mut t_20: Tstd_Tuple2_ba8de39a;
let mut r_69: Tstd_Tuple2_47d36745;
t_20 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_11.f_1, __nm_tdba3d76f3f80c081());
if (t_20.f_0) != 0 {
let mut t_21: Tstd_Tuple2_47d36745;
let mut r_28: Tstd_Tuple2_47d36745;
t_21 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_20.f_1);
{ let __nm_s = t_21.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_22: Tstrata_types_Expr;
let mut t_23: Tstrata_types_CmpOp;
let mut t_24: Tstrata_types_Expr;
let mut t_25: Tstrata_types_Result_51e0da99;
v_22 = __f0;
t_23 = __nm_c4dc67e8346867aff();
t_24 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_23, v_1, v_22)) };
t_25 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_24)) };
r_28 = Tstd_Tuple2_47d36745 { f_0: t_25, f_1: t_21.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_26: Arc<String>;
let mut t_27: Tstrata_types_Result_51e0da99;
v_26 = __f0;
t_27 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_26)) };
r_28 = Tstd_Tuple2_47d36745 { f_0: t_27, f_1: t_21.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_28;
} else {
let mut t_29: Tstd_Tuple2_ba8de39a;
let mut r_68: Tstd_Tuple2_47d36745;
t_29 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_20.f_1, __nm_t05cc837e9fc34708());
if (t_29.f_0) != 0 {
let mut t_30: Tstd_Tuple2_47d36745;
let mut r_37: Tstd_Tuple2_47d36745;
t_30 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_29.f_1);
{ let __nm_s = t_30.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_31: Tstrata_types_Expr;
let mut t_32: Tstrata_types_CmpOp;
let mut t_33: Tstrata_types_Expr;
let mut t_34: Tstrata_types_Result_51e0da99;
v_31 = __f0;
t_32 = __nm_c079952335442a15b();
t_33 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_32, v_1, v_31)) };
t_34 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_33)) };
r_37 = Tstd_Tuple2_47d36745 { f_0: t_34, f_1: t_30.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_35: Arc<String>;
let mut t_36: Tstrata_types_Result_51e0da99;
v_35 = __f0;
t_36 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_35)) };
r_37 = Tstd_Tuple2_47d36745 { f_0: t_36, f_1: t_30.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_37;
} else {
let mut t_38: Tstd_Tuple2_ba8de39a;
let mut r_67: Tstd_Tuple2_47d36745;
t_38 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_29.f_1, __nm_te9f83fe3f6e96991());
if (t_38.f_0) != 0 {
let mut t_39: Tstd_Tuple2_47d36745;
let mut r_46: Tstd_Tuple2_47d36745;
t_39 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_38.f_1);
{ let __nm_s = t_39.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_40: Tstrata_types_Expr;
let mut t_41: Tstrata_types_CmpOp;
let mut t_42: Tstrata_types_Expr;
let mut t_43: Tstrata_types_Result_51e0da99;
v_40 = __f0;
t_41 = __nm_cd97ee056c543aca5();
t_42 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_41, v_1, v_40)) };
t_43 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_42)) };
r_46 = Tstd_Tuple2_47d36745 { f_0: t_43, f_1: t_39.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_44: Arc<String>;
let mut t_45: Tstrata_types_Result_51e0da99;
v_44 = __f0;
t_45 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_44)) };
r_46 = Tstd_Tuple2_47d36745 { f_0: t_45, f_1: t_39.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_67 = r_46;
} else {
let mut t_47: Tstd_Tuple2_ba8de39a;
let mut r_66: Tstd_Tuple2_47d36745;
t_47 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_38.f_1, __nm_t685ef9a1d43ac480());
if (t_47.f_0) != 0 {
let mut t_48: Tstd_Tuple2_47d36745;
let mut r_55: Tstd_Tuple2_47d36745;
t_48 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_47.f_1);
{ let __nm_s = t_48.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_49: Tstrata_types_Expr;
let mut t_50: Tstrata_types_CmpOp;
let mut t_51: Tstrata_types_Expr;
let mut t_52: Tstrata_types_Result_51e0da99;
v_49 = __f0;
t_50 = __nm_c4d585f84faff0289();
t_51 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_50, v_1, v_49)) };
t_52 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_51)) };
r_55 = Tstd_Tuple2_47d36745 { f_0: t_52, f_1: t_48.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_53: Arc<String>;
let mut t_54: Tstrata_types_Result_51e0da99;
v_53 = __f0;
t_54 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_53)) };
r_55 = Tstd_Tuple2_47d36745 { f_0: t_54, f_1: t_48.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_55;
} else {
let mut t_56: Tstd_Tuple2_ba8de39a;
let mut r_65: Tstd_Tuple2_47d36745;
t_56 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(t_47.f_1, __nm_t7e15593219a5c010());
if (t_56.f_0) != 0 {
let mut t_57: Tstd_Tuple2_47d36745;
let mut r_63: Tstd_Tuple2_47d36745;
t_57 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_56.f_1);
{ let __nm_s = t_57.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_58: Tstrata_types_Expr;
let mut t_59: Tstrata_types_Expr;
let mut t_60: Tstrata_types_Result_51e0da99;
v_58 = __f0;
t_59 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_1, v_58)) };
t_60 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_59)) };
r_63 = Tstd_Tuple2_47d36745 { f_0: t_60, f_1: t_57.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_61: Arc<String>;
let mut t_62: Tstrata_types_Result_51e0da99;
v_61 = __f0;
t_62 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_61)) };
r_63 = Tstd_Tuple2_47d36745 { f_0: t_62, f_1: t_57.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_63;
} else {
let mut t_64: Tstrata_types_Result_51e0da99;
t_64 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_1)) };
r_65 = Tstd_Tuple2_47d36745 { f_0: t_64, f_1: t_56.f_1 };
}
r_66 = r_65;
}
r_67 = r_66;
}
r_68 = r_67;
}
r_69 = r_68;
}
r_70 = r_69;
}
r_71 = r_70;
}
r_74 = r_71;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_72: Arc<String>;
let mut t_73: Tstrata_types_Result_51e0da99;
v_72 = __f0;
t_73 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_72)) };
r_74 = Tstd_Tuple2_47d36745 { f_0: t_73, f_1: t_0.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_74;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value, mut a2: Arc<dyn Fn(Tstd_Ordering) -> u8>) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Result_f9bc265d;
let mut r_72: Tstrata_types_Result_862bda5f;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_1: u8;
let mut r_70: Tstrata_types_Result_862bda5f;
v_1 = __f0;
if (v_1) != 0 {
let mut r_69: Tstrata_types_Result_862bda5f;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_5: i64;
let mut r_24: Tstrata_types_Result_862bda5f;
v_5 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_9: i64;
let mut t_10: u8;
let mut r_13: Tstd_Ordering;
let mut t_14: u8;
let mut t_15: Tstrata_types_Value;
v_9 = __f0;
t_10 = (((v_5) < (v_9)) as u8);
if (t_10) != 0 {
r_13 = __nm_c4406cf77e749bec8();
} else {
let mut t_11: u8;
let mut r_12: Tstd_Ordering;
t_11 = (((v_5) == (v_9)) as u8);
if (t_11) != 0 {
r_12 = __nm_cd61bfcc30a3c7c2a();
} else {
r_12 = __nm_c63b58db0ea682dc4();
}
r_13 = r_12;
}
t_14 = (&*(a2))(r_13);
t_15 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_14)) };
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_15)) };
}
_ => {
let mut t_6: Tstrata_types_EvalError;
t_6 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t85b8a7c4413c1b38(), a0);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_6)) };
}
}
}
r_69 = r_24;
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_25: Arc<String>;
let mut r_44: Tstrata_types_Result_862bda5f;
v_25 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_31: Arc<String>;
let mut t_32: u8;
let mut r_35: Tstd_Ordering;
let mut t_36: u8;
let mut t_37: Tstrata_types_Value;
v_31 = __f0;
t_32 = __nm_slt(&*{v_25.as_str()}, &*{v_31.as_str()});
if (t_32) != 0 {
r_35 = __nm_c4406cf77e749bec8();
} else {
let mut t_33: u8;
let mut r_34: Tstd_Ordering;
t_33 = __nm_seq(&*{v_25}, &*{v_31});
if (t_33) != 0 {
r_34 = __nm_cd61bfcc30a3c7c2a();
} else {
r_34 = __nm_c63b58db0ea682dc4();
}
r_35 = r_34;
}
t_36 = (&*(a2))(r_35);
t_37 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_36)) };
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_37)) };
}
_ => {
let mut t_26: Tstrata_types_EvalError;
t_26 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t85b8a7c4413c1b38(), a0);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_26)) };
}
}
}
r_69 = r_44;
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_45: i64;
let mut r_64: Tstrata_types_Result_862bda5f;
v_45 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_53: i64;
let mut t_54: u8;
let mut r_57: Tstd_Ordering;
let mut t_58: u8;
let mut t_59: Tstrata_types_Value;
v_53 = __f0;
t_54 = (((v_45) < (v_53)) as u8);
if (t_54) != 0 {
r_57 = __nm_c4406cf77e749bec8();
} else {
let mut t_55: u8;
let mut r_56: Tstd_Ordering;
t_55 = (((v_45) == (v_53)) as u8);
if (t_55) != 0 {
r_56 = __nm_cd61bfcc30a3c7c2a();
} else {
r_56 = __nm_c63b58db0ea682dc4();
}
r_57 = r_56;
}
t_58 = (&*(a2))(r_57);
t_59 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_58)) };
r_64 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_59)) };
}
_ => {
let mut t_46: Tstrata_types_EvalError;
t_46 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t85b8a7c4413c1b38(), a0);
r_64 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_46)) };
}
}
}
r_69 = r_64;
}
_ => {
let mut t_2: Tstrata_types_EvalError;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t85b8a7c4413c1b38(), a0);
r_69 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_2)) };
}
}
}
r_70 = r_69;
} else {
r_70 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7();
}
r_72 = r_70;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_71: Tstrata_types_EvalError;
v_71 = __f0;
r_72 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_71)) };
}
_ => {
__nm_trap();
}
}
}
return r_72;
}

fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7, k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc8bafc(mut a0: u8) -> Big {
return Big::S(4096i64);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f44d439f(mut a0: u32) -> u8 {
return k_std_char_is_emoji_modifier_680df2aa(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(mut a0: Tstrata_types_Value, mut a1: Arc<String>) -> Arc<String> {
let mut r_53: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_53 = __nm_cat(a1, &*{"null"});
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_0: u8;
let mut r_1: Arc<String>;
v_0 = __f0;
if (v_0) != 0 {
r_1 = __nm_t604a7d77e9238547();
} else {
r_1 = __nm_tb4fa2cc3b3605c12();
}
r_53 = __nm_cat(a1, &*{r_1});
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_2: i64;
let mut t_3: Big;
let mut t_4: Arc<String>;
v_2 = __f0;
t_3 = __nm_bofs(((v_2) as i128));
t_4 = __nm_bdec(t_3);
r_53 = __nm_cat(a1, &*{t_4});
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<Vec<u32>>;
let mut t_8: Arc<String>;
let mut t_10: u64;
let mut t_11: u64;
let mut t_26: Arc<String>;
v_5 = __f0;
t_6 = __nm_cat(a1, &*{"'"});
t_7 = k_std_str_chars_34ebed42(v_5);
t_8 = __nm_t3776096e9733584b();
t_10 = 0u64;
t_11 = (t_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.write_value");
let mut t_9: u32;
let mut x_13: Big;
let mut t_14: Big;
let mut t_15: u8;
let mut r_25: Arc<String>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_7[__nm_ix(t_10)].clone();
x_13 = k_std_char_code_b1b749bb(t_9);
t_14 = Big::S(39i64);
t_15 = __nm_beq(x_13.clone(), t_14);
if (t_15) != 0 {
r_25 = __nm_t5048edee0aab0de5();
} else {
let mut t_16: Big;
let mut t_17: u8;
let mut r_24: Arc<String>;
t_16 = Big::S(92i64);
t_17 = __nm_beq(x_13.clone(), t_16);
if (t_17) != 0 {
r_24 = __nm_t15cf6f3eb0b2d6d0();
} else {
let mut t_18: Big;
let mut t_19: u8;
let mut r_23: Arc<String>;
t_18 = Big::S(10i64);
t_19 = __nm_beq(x_13, t_18);
if (t_19) != 0 {
r_23 = __nm_tf7b28048d9c03414();
} else {
let mut t_20: Arc<Vec<Big>>;
let mut t_21: Big;
let mut t_22: Arc<Vec<Big>>;
t_20 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09();
t_21 = k_std_char_code_b1b749bb(t_9);
t_22 = { let mut __t = t_20; let __v = t_21; __nm_push("strata.kernel.model_core.tenant_rule_language.write_value", &mut __t, __v); __t };
r_23 = k_std_unicode_encode_7dd1ca56(t_22);
}
r_24 = r_23;
}
r_25 = r_24;
}
t_8 = __nm_cat(t_8, &*{r_25});
t_10 = (t_10).wrapping_add(1u64);
}
t_26 = __nm_cat(t_6, &*{t_8});
r_53 = __nm_cat(t_26, &*{"'"});
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_27: i64;
let mut t_28: Arc<String>;
let mut t_29: Big;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
v_27 = __f0;
t_28 = __nm_cat(a1, &*{"time("});
t_29 = __nm_bofs(((v_27) as i128));
t_30 = __nm_bdec(t_29);
t_31 = __nm_cat(t_28, &*{t_30});
r_53 = __nm_cat(t_31, &*{")"});
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_32: Tstrata_types_RecordId;
let mut t_33: Arc<String>;
let mut t_34: Big;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
v_32 = __f0;
t_33 = __nm_cat(a1, &*{"ref("});
t_34 = __nm_bofu(((v_32.f_0) as u128));
t_35 = __nm_bdec(t_34);
t_36 = __nm_cat(t_33, &*{t_35});
r_53 = __nm_cat(t_36, &*{")"});
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_37: Arc<Vec<Tstrata_types_Value>>;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Arc<Vec<Big>>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_44: u64;
let mut t_45: u64;
v_37 = __f0;
t_38 = Big::S(0i64);
t_39 = __nm_bofu((((v_37.len() as u64)) as u128));
t_40 = k_std_array_range_b5e8a0dd_u(t_38, t_39);
t_41 = __nm_cat(a1, &*{"["});
t_42 = t_41;
t_44 = 0u64;
t_45 = (t_40.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.write_value");
let mut t_43: Big;
let mut t_47: Big;
let mut t_48: Tstrata_types_Value;
let mut t_49: Big;
let mut t_50: u8;
let mut r_51: Arc<String>;
let mut t_52: Arc<String>;
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = t_40[__nm_ix(t_44)].clone();
t_47 = __nm_bofu((((v_37.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_ble(t_47, t_43.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.write_value", &*{"array: out of bounds"});
} else {
}
t_48 = v_37[__nm_ix(((__nm_btos(t_43.clone())) as u64))].clone();
t_49 = Big::S(0i64);
t_50 = __nm_beq(t_43, t_49);
if (t_50) != 0 {
r_51 = __nm_t3776096e9733584b();
} else {
r_51 = __nm_t5903b5e6bc15b8ed();
}
t_52 = __nm_cat(t_42, &*{r_51});
t_42 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(t_48, t_52);
t_44 = (t_44).wrapping_add(1u64);
}
r_53 = __nm_cat(t_42, &*{"]"});
}
_ => {
__nm_trap();
}
}
}
return r_53;
}

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09, k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_f87ea597(mut a0: Arc<String>) -> i64 {
let mut t_0: Big;
t_0 = k_std_str_grapheme_count_2b5b6d92(a0);
if (((__nm_blt(t_0.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.graphemes", &*{"i64 out of range"});
} else {
}
return ((__nm_btos(t_0)) as i64);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_fe32428b(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_9214bf06 {
let mut x_0: Tstd_Tuple2_97668a25;
let mut r_24: Tstd_Tuple2_9214bf06;
x_0 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b(a0);
{ let __nm_s = x_0.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_Result_bf59562b;
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_2 = k_strata_kernel_debug_option_ebf99868_u(t_1, x_0.f_0);
t_3 = __nm_cat(__nm_tc232d4ef6267bdac(), &*{t_2});
t_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_3)) };
r_24 = Tstd_Tuple2_9214bf06 { f_0: t_4, f_1: x_0.f_1 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_5: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut r_23: Tstd_Tuple2_9214bf06;
v_5 = __f0.clone();
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
let mut v_6: Arc<String>;
let mut t_7: Tstrata_types_Result_bf59562b;
v_6 = __f0;
t_7 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_6)) };
r_23 = Tstd_Tuple2_9214bf06 { f_0: t_7, f_1: x_0.f_1 };
}
_ => {
let mut t_9: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_types_Result_bf59562b;
t_9 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_ebf99868_u(t_9, x_0.f_0);
t_11 = __nm_cat(__nm_tc232d4ef6267bdac(), &*{t_10});
t_12 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_11)) };
r_23 = Tstd_Tuple2_9214bf06 { f_0: t_12, f_1: x_0.f_1 };
}
}
}
r_24 = r_23;
}
_ => {
__nm_trap();
}
}
}
return r_24;
}

struct __nm_Ks {
__nm_c053eefea213274eb: std::cell::RefCell<Option<Tstrata_types_Value>>,
__nm_c079952335442a15b: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c0b211b0b6b0d61b4: std::cell::RefCell<Option<Tstd_Option_4876a7a4>>,
__nm_c0d1130738e181488: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_c113757257a8e0f77: std::cell::RefCell<Option<Tstrata_types_ArithOp>>,
__nm_c1b702981a87e507f: std::cell::RefCell<Option<Tstd_Option_960e8fd3>>,
__nm_c3009ab5c1d86c946: std::cell::RefCell<Option<Tstrata_types_Scope>>,
__nm_c36c1606ce0a834a8: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_c39be7b67c33bbd00: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c3c38e3731f53ecd3: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_c4406cf77e749bec8: std::cell::RefCell<Option<Tstd_Ordering>>,
__nm_c4d585f84faff0289: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c4dc67e8346867aff: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c63b58db0ea682dc4: std::cell::RefCell<Option<Tstd_Ordering>>,
__nm_c6926578c5ab37e5d: std::cell::RefCell<Option<Tstrata_types_ArithOp>>,
__nm_c759e092d0fd62cce: std::cell::RefCell<Option<Tstrata_types_Scope>>,
__nm_c849d5159edbca3dc: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_c8980303cc5222626: std::cell::RefCell<Option<Tstrata_types_Expr>>,
__nm_c8c28abd90ca090e9: std::cell::RefCell<Option<Tstrata_types_DurationUnit>>,
__nm_c948c4bcc47824dab: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_ca4031d6280991d54: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_ca9fda66cd665eaa2: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_cb0f03186d8901f17: std::cell::RefCell<Option<Tstd_Option_2ae9e396>>,
__nm_cbb0a8aa7379e001d: std::cell::RefCell<Option<Tstd_Option_59b01493>>,
__nm_cc01e2d1470e37137: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_cd61bfcc30a3c7c2a: std::cell::RefCell<Option<Tstd_Ordering>>,
__nm_cd73a0f4de3d891cc: std::cell::RefCell<Option<Tstrata_types_Expr>>,
__nm_cd97ee056c543aca5: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_cdb0e2a2fe664d05e: std::cell::RefCell<Option<Tstrata_types_DurationUnit>>,
__nm_ce3e8b2ff318e336f: std::cell::RefCell<Option<Tstrata_types_Scope>>,
__nm_ce6ff510cfa3a156e: std::cell::RefCell<Option<Tstrata_types_ArithOp>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_cf8dbd778168afe03: std::cell::RefCell<Option<Tstrata_types_DurationUnit>>,
__nm_t016f98a9635c7c33: std::cell::RefCell<Option<Arc<String>>>,
__nm_t020220ccbf0b0aaa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t026ddbcdf94bb9e5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t030393d72718b642: std::cell::RefCell<Option<Arc<String>>>,
__nm_t05cc837e9fc34708: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0975288d0e7b577e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0ab7e99f85fffc71: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0bcdd6f9ef392993: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0e826d759e6f6fb5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t126d2274a3efba6e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t130e7d4eb3e32b63: std::cell::RefCell<Option<Arc<String>>>,
__nm_t135da9184abdfef6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t147bb94a94d87089: std::cell::RefCell<Option<Arc<String>>>,
__nm_t15cf6f3eb0b2d6d0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t16e5e07391663283: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1a2bf721f2bbc389: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1abab328af9ee2af: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1cbe2c3134e0ac8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1e384b53d9f9f063: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1e4c5332e54ceae0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t20cda1a2a283c406: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2200ad70f62629a5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2279f79158ea7472: std::cell::RefCell<Option<Arc<String>>>,
__nm_t258a1e4b80338236: std::cell::RefCell<Option<Arc<String>>>,
__nm_t330d018e85c070ac: std::cell::RefCell<Option<Arc<String>>>,
__nm_t33788065f57c5828: std::cell::RefCell<Option<Arc<String>>>,
__nm_t342967f5872e9640: std::cell::RefCell<Option<Arc<String>>>,
__nm_t35f5a9d53ca7f267: std::cell::RefCell<Option<Arc<String>>>,
__nm_t36dcc78845bf56a2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t370f94ec1a1f27dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t385bf7f3e66b4eba: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3a17d52cd659c0ac: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3a586aaa070548f1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3b140fd6ebd8fd73: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3b8cd80840d11ba8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3c5aeb5c0a86ceb8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3dfa92cf0770a7a6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t431f77e4d2b517de: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4321983836e4199f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4456975ac489300d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t446930593e60b237: std::cell::RefCell<Option<Arc<String>>>,
__nm_t468ea366965c92ea: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4745d70ea658f83f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4baf4c15162fbb2b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4cfe04af4dda8281: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4ead36615eb69424: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4eb0277629bec949: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4ebf50e7eadbafe6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5048edee0aab0de5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t50b2d6e700a2b18a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t513d116cad0cd4f3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t525b8a727ecb8f16: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5260650a9abd9bde: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5360e10c02f30dc2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5534a739d9d20f7f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t57595963b7e36b7f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5903b5e6bc15b8ed: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5caba1b6f875b78d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5cb69644eea3cb65: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5cb79b34cf139381: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5ecffb9a4a99476b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t60265979e9b68a26: std::cell::RefCell<Option<Arc<String>>>,
__nm_t604a7d77e9238547: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6288ef56f7273a52: std::cell::RefCell<Option<Arc<String>>>,
__nm_t66c7111d2390bf01: std::cell::RefCell<Option<Arc<String>>>,
__nm_t685ef9a1d43ac480: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6b16b525440c66c1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6b3a51fd8ac7a6d4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6b59deff6fe838e5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6b942daf902a27a5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6ddef9ab3676c4a7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7067a6eec88c27b9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t72837e700429d137: std::cell::RefCell<Option<Arc<String>>>,
__nm_t72abdabd1ba9e6aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t73c39676df36e7a3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t74fc3d2cefeeff3c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t77413b11a83af426: std::cell::RefCell<Option<Arc<String>>>,
__nm_t77ad6e5353d9880e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t79790f7b5ae47301: std::cell::RefCell<Option<Arc<String>>>,
__nm_t79aef6c576b4c77a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7b7e6b232f3ae025: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7b97bd8aec032247: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7d2744876416b8ae: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7e15593219a5c010: std::cell::RefCell<Option<Arc<String>>>,
__nm_t835ee9e2a8ddc9b9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t83ffbce60b62dd64: std::cell::RefCell<Option<Arc<String>>>,
__nm_t850a0a475d52a7e7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t85b8a7c4413c1b38: std::cell::RefCell<Option<Arc<String>>>,
__nm_t89d60fc329ef21b7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8a53c05961107e0d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8e18b6d102b7559f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8f06b0a6aa62807b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t90bf7c5e860b5af5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t914e0fcb24e8fba3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9230f6337ef9df60: std::cell::RefCell<Option<Arc<String>>>,
__nm_t945abf4c7178574f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t96e15df6c9abf5b2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t975caf8125214109: std::cell::RefCell<Option<Arc<String>>>,
__nm_t98cfe54bf85303f8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t995e708dbd48dbac: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9dc9fd89e92834aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9fa1d5441754496e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9fa5a261ab02946c: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta1c644921e38110b: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta59d23c59408040f: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta79dc0c08fc9336b: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta7ce2e9ba5625416: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta80dca30531fbe90: std::cell::RefCell<Option<Arc<String>>>,
__nm_tab52609e76b500d8: std::cell::RefCell<Option<Arc<String>>>,
__nm_tac64e6ddd81ce5da: std::cell::RefCell<Option<Arc<String>>>,
__nm_taf8b082d79710d8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb0e594b20600194f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb4f9541a15355ccd: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb4fa2cc3b3605c12: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb5ba4a5ffaf0c601: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb6de26b1bbd9d889: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb74ae04d17863114: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb774f43c919cd362: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb91ea74054fa0b9a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb9da67b8d20cad93: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb9e0216f5f77d9cd: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbb2fcd486f632f1f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbeebe9748c706a7f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc004e1c1c6dfe911: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc010e61e87718a88: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc03d9f88b4b8fd69: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc232d4ef6267bdac: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc3dd9d8ca95ff476: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc4522a444aceff5b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc514fc8ce804aafe: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc53076276e0c0460: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc5cdababc933a5f6: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc68c3812d6b485ba: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc9fd31b056361b36: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcd1baad4935da9c5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcd5b00ad18fbf70a: std::cell::RefCell<Option<Arc<String>>>,
__nm_td0d85b739f0d7558: std::cell::RefCell<Option<Arc<String>>>,
__nm_td124620b3dfc6828: std::cell::RefCell<Option<Arc<String>>>,
__nm_td2461949191865b0: std::cell::RefCell<Option<Arc<String>>>,
__nm_td908d1a805aa0d75: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdaa18e78549b2fe7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdb37e21d694f3b64: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdba3d76f3f80c081: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdbd301b66a566134: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdbf819a6f7a481a8: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdc08fd4b33c93f1e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdfdce6c0c526971a: std::cell::RefCell<Option<Arc<String>>>,
__nm_te075a63141d4228c: std::cell::RefCell<Option<Arc<String>>>,
__nm_te0d3970848af2c8f: std::cell::RefCell<Option<Arc<String>>>,
__nm_te14a0e7367e5f154: std::cell::RefCell<Option<Arc<String>>>,
__nm_te3ca256e584378cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_te46c69f6326f4773: std::cell::RefCell<Option<Arc<String>>>,
__nm_te88e93ef3437097d: std::cell::RefCell<Option<Arc<String>>>,
__nm_te8c3a8eaa31e378d: std::cell::RefCell<Option<Arc<String>>>,
__nm_te9f83fe3f6e96991: std::cell::RefCell<Option<Arc<String>>>,
__nm_teb79b8839102eddf: std::cell::RefCell<Option<Arc<String>>>,
__nm_tec3df30ee95e84a0: std::cell::RefCell<Option<Arc<String>>>,
__nm_tee8acb5c673f209e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf1328dece72f67ae: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf4e1a7f171f8b89a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf7b28048d9c03414: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf8052105d22ab7c5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf8763beb3c5d0bbc: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfcf780d655761898: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfd9f6e5e83b957eb: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfefbd9946477318f: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_char_094ea685_k2e9a0998: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_kernel_debug_str_366768f8_k27edc633: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_model_core_tenant_rule_lan_34350459_k0f9d5bf4: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983: std::cell::RefCell<Option<Arc<Vec<u32>>>>,
k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d: std::cell::RefCell<Option<Tstd_Tuple2_ae8f356c>>,
k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957: std::cell::RefCell<Option<Tstrata_types_Value>>,
k_strata_kernel_model_core_tenant_rule_lan_3dcb459a_k4cd7cc54: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>>>,
k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0cb3817c: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0e2d6b57: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1343f97c: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k34339f08: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k38f6c5b0: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k44e32010: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4699560f: std::cell::RefCell<Option<Big>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k50acb3b9: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k73fa2007: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kad21edd6: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb5e57070: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc24aa311: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc7992ee8: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kcddaf27a: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kd2d56434: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke190c19d: std::cell::RefCell<Option<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee: std::cell::RefCell<Option<Big>>,
k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_model_core_tenant_rule_lan_8d466fb3_kb661ee3f: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Expr>>>>,
k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0: std::cell::RefCell<Option<Tstrata_types_Result_51e0da99>>,
k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440: std::cell::RefCell<Option<Tstrata_types_Result_51e0da99>>,
k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620: std::cell::RefCell<Option<Tstrata_types_Result_51e0da99>>,
k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1: std::cell::RefCell<Option<Tstrata_types_Result_51e0da99>>,
k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0: std::cell::RefCell<Option<Tstrata_types_Result_51e0da99>>,
k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Value>>>>,
k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a: std::cell::RefCell<Option<Tstrata_types_Result_51e0da99>>,
k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368: std::cell::RefCell<Option<Tstrata_types_Result_bbb79185>>,
k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_model_core_tenant_rule_lan_a02415b7_k0ae801b9: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Expr>>>>,
k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982: std::cell::RefCell<Option<Tstrata_types_Result_bbb79185>>,
k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551: std::cell::RefCell<Option<Tstrata_types_Result_f9bc265d>>,
k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474: std::cell::RefCell<Option<Tstrata_types_Result_f9bc265d>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9: std::cell::RefCell<Option<Tstrata_types_Result_5281cd8e>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Shape>>>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Shape>>>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920: std::cell::RefCell<Option<Tstrata_types_Result_5281cd8e>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9: std::cell::RefCell<Option<Tstrata_types_Result_5281cd8e>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k57fdc359: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Shape>>>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44: std::cell::RefCell<Option<Tstrata_types_Result_5281cd8e>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Shape>>>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Shape>>>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Shape>>>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Shape>>>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2: std::cell::RefCell<Option<Tstrata_types_Result_5281cd8e>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Shape>>>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Shape>>>>,
k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Shape>>>>,
k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e: std::cell::RefCell<Option<Tstd_Option_4876a7a4>>,
k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece: std::cell::RefCell<Option<Tstd_Option_4876a7a4>>,
k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504: std::cell::RefCell<Option<Tstd_Option_4876a7a4>>,
k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d: std::cell::RefCell<Option<Tstd_Option_4876a7a4>>,
k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k58d031dd: std::cell::RefCell<Option<Tstrata_types_Result_30827ff8>>,
k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b: std::cell::RefCell<Option<Tstrata_types_Result_30827ff8>>,
k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kbebb6e9c: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c053eefea213274eb: std::cell::RefCell::new(None), __nm_c079952335442a15b: std::cell::RefCell::new(None), __nm_c0b211b0b6b0d61b4: std::cell::RefCell::new(None), __nm_c0d1130738e181488: std::cell::RefCell::new(None), __nm_c113757257a8e0f77: std::cell::RefCell::new(None), __nm_c1b702981a87e507f: std::cell::RefCell::new(None), __nm_c3009ab5c1d86c946: std::cell::RefCell::new(None), __nm_c36c1606ce0a834a8: std::cell::RefCell::new(None), __nm_c39be7b67c33bbd00: std::cell::RefCell::new(None), __nm_c3c38e3731f53ecd3: std::cell::RefCell::new(None), __nm_c4406cf77e749bec8: std::cell::RefCell::new(None), __nm_c4d585f84faff0289: std::cell::RefCell::new(None), __nm_c4dc67e8346867aff: std::cell::RefCell::new(None), __nm_c63b58db0ea682dc4: std::cell::RefCell::new(None), __nm_c6926578c5ab37e5d: std::cell::RefCell::new(None), __nm_c759e092d0fd62cce: std::cell::RefCell::new(None), __nm_c849d5159edbca3dc: std::cell::RefCell::new(None), __nm_c8980303cc5222626: std::cell::RefCell::new(None), __nm_c8c28abd90ca090e9: std::cell::RefCell::new(None), __nm_c948c4bcc47824dab: std::cell::RefCell::new(None), __nm_ca4031d6280991d54: std::cell::RefCell::new(None), __nm_ca9fda66cd665eaa2: std::cell::RefCell::new(None), __nm_cb0f03186d8901f17: std::cell::RefCell::new(None), __nm_cbb0a8aa7379e001d: std::cell::RefCell::new(None), __nm_cc01e2d1470e37137: std::cell::RefCell::new(None), __nm_cd61bfcc30a3c7c2a: std::cell::RefCell::new(None), __nm_cd73a0f4de3d891cc: std::cell::RefCell::new(None), __nm_cd97ee056c543aca5: std::cell::RefCell::new(None), __nm_cdb0e2a2fe664d05e: std::cell::RefCell::new(None), __nm_ce3e8b2ff318e336f: std::cell::RefCell::new(None), __nm_ce6ff510cfa3a156e: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_cf8dbd778168afe03: std::cell::RefCell::new(None), __nm_t016f98a9635c7c33: std::cell::RefCell::new(None), __nm_t020220ccbf0b0aaa: std::cell::RefCell::new(None), __nm_t026ddbcdf94bb9e5: std::cell::RefCell::new(None), __nm_t030393d72718b642: std::cell::RefCell::new(None), __nm_t05cc837e9fc34708: std::cell::RefCell::new(None), __nm_t0975288d0e7b577e: std::cell::RefCell::new(None), __nm_t0ab7e99f85fffc71: std::cell::RefCell::new(None), __nm_t0bcdd6f9ef392993: std::cell::RefCell::new(None), __nm_t0e826d759e6f6fb5: std::cell::RefCell::new(None), __nm_t126d2274a3efba6e: std::cell::RefCell::new(None), __nm_t130e7d4eb3e32b63: std::cell::RefCell::new(None), __nm_t135da9184abdfef6: std::cell::RefCell::new(None), __nm_t147bb94a94d87089: std::cell::RefCell::new(None), __nm_t15cf6f3eb0b2d6d0: std::cell::RefCell::new(None), __nm_t16e5e07391663283: std::cell::RefCell::new(None), __nm_t1a2bf721f2bbc389: std::cell::RefCell::new(None), __nm_t1abab328af9ee2af: std::cell::RefCell::new(None), __nm_t1cbe2c3134e0ac8e: std::cell::RefCell::new(None), __nm_t1e384b53d9f9f063: std::cell::RefCell::new(None), __nm_t1e4c5332e54ceae0: std::cell::RefCell::new(None), __nm_t20cda1a2a283c406: std::cell::RefCell::new(None), __nm_t2200ad70f62629a5: std::cell::RefCell::new(None), __nm_t2279f79158ea7472: std::cell::RefCell::new(None), __nm_t258a1e4b80338236: std::cell::RefCell::new(None), __nm_t330d018e85c070ac: std::cell::RefCell::new(None), __nm_t33788065f57c5828: std::cell::RefCell::new(None), __nm_t342967f5872e9640: std::cell::RefCell::new(None), __nm_t35f5a9d53ca7f267: std::cell::RefCell::new(None), __nm_t36dcc78845bf56a2: std::cell::RefCell::new(None), __nm_t370f94ec1a1f27dc: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t385bf7f3e66b4eba: std::cell::RefCell::new(None), __nm_t3a17d52cd659c0ac: std::cell::RefCell::new(None), __nm_t3a586aaa070548f1: std::cell::RefCell::new(None), __nm_t3b140fd6ebd8fd73: std::cell::RefCell::new(None), __nm_t3b8cd80840d11ba8: std::cell::RefCell::new(None), __nm_t3c5aeb5c0a86ceb8: std::cell::RefCell::new(None), __nm_t3dfa92cf0770a7a6: std::cell::RefCell::new(None), __nm_t431f77e4d2b517de: std::cell::RefCell::new(None), __nm_t4321983836e4199f: std::cell::RefCell::new(None), __nm_t4456975ac489300d: std::cell::RefCell::new(None), __nm_t446930593e60b237: std::cell::RefCell::new(None), __nm_t468ea366965c92ea: std::cell::RefCell::new(None), __nm_t4745d70ea658f83f: std::cell::RefCell::new(None), __nm_t4baf4c15162fbb2b: std::cell::RefCell::new(None), __nm_t4cfe04af4dda8281: std::cell::RefCell::new(None), __nm_t4ead36615eb69424: std::cell::RefCell::new(None), __nm_t4eb0277629bec949: std::cell::RefCell::new(None), __nm_t4ebf50e7eadbafe6: std::cell::RefCell::new(None), __nm_t5048edee0aab0de5: std::cell::RefCell::new(None), __nm_t50b2d6e700a2b18a: std::cell::RefCell::new(None), __nm_t513d116cad0cd4f3: std::cell::RefCell::new(None), __nm_t525b8a727ecb8f16: std::cell::RefCell::new(None), __nm_t5260650a9abd9bde: std::cell::RefCell::new(None), __nm_t5360e10c02f30dc2: std::cell::RefCell::new(None), __nm_t5534a739d9d20f7f: std::cell::RefCell::new(None), __nm_t57595963b7e36b7f: std::cell::RefCell::new(None), __nm_t5903b5e6bc15b8ed: std::cell::RefCell::new(None), __nm_t5caba1b6f875b78d: std::cell::RefCell::new(None), __nm_t5cb69644eea3cb65: std::cell::RefCell::new(None), __nm_t5cb79b34cf139381: std::cell::RefCell::new(None), __nm_t5ecffb9a4a99476b: std::cell::RefCell::new(None), __nm_t60265979e9b68a26: std::cell::RefCell::new(None), __nm_t604a7d77e9238547: std::cell::RefCell::new(None), __nm_t6288ef56f7273a52: std::cell::RefCell::new(None), __nm_t66c7111d2390bf01: std::cell::RefCell::new(None), __nm_t685ef9a1d43ac480: std::cell::RefCell::new(None), __nm_t6b16b525440c66c1: std::cell::RefCell::new(None), __nm_t6b3a51fd8ac7a6d4: std::cell::RefCell::new(None), __nm_t6b59deff6fe838e5: std::cell::RefCell::new(None), __nm_t6b942daf902a27a5: std::cell::RefCell::new(None), __nm_t6ddef9ab3676c4a7: std::cell::RefCell::new(None), __nm_t7067a6eec88c27b9: std::cell::RefCell::new(None), __nm_t72837e700429d137: std::cell::RefCell::new(None), __nm_t72abdabd1ba9e6aa: std::cell::RefCell::new(None), __nm_t73c39676df36e7a3: std::cell::RefCell::new(None), __nm_t74fc3d2cefeeff3c: std::cell::RefCell::new(None), __nm_t77413b11a83af426: std::cell::RefCell::new(None), __nm_t77ad6e5353d9880e: std::cell::RefCell::new(None), __nm_t79790f7b5ae47301: std::cell::RefCell::new(None), __nm_t79aef6c576b4c77a: std::cell::RefCell::new(None), __nm_t7b7e6b232f3ae025: std::cell::RefCell::new(None), __nm_t7b97bd8aec032247: std::cell::RefCell::new(None), __nm_t7d2744876416b8ae: std::cell::RefCell::new(None), __nm_t7e15593219a5c010: std::cell::RefCell::new(None), __nm_t835ee9e2a8ddc9b9: std::cell::RefCell::new(None), __nm_t83ffbce60b62dd64: std::cell::RefCell::new(None), __nm_t850a0a475d52a7e7: std::cell::RefCell::new(None), __nm_t85b8a7c4413c1b38: std::cell::RefCell::new(None), __nm_t89d60fc329ef21b7: std::cell::RefCell::new(None), __nm_t8a53c05961107e0d: std::cell::RefCell::new(None), __nm_t8e18b6d102b7559f: std::cell::RefCell::new(None), __nm_t8f06b0a6aa62807b: std::cell::RefCell::new(None), __nm_t90bf7c5e860b5af5: std::cell::RefCell::new(None), __nm_t914e0fcb24e8fba3: std::cell::RefCell::new(None), __nm_t9230f6337ef9df60: std::cell::RefCell::new(None), __nm_t945abf4c7178574f: std::cell::RefCell::new(None), __nm_t96e15df6c9abf5b2: std::cell::RefCell::new(None), __nm_t975caf8125214109: std::cell::RefCell::new(None), __nm_t98cfe54bf85303f8: std::cell::RefCell::new(None), __nm_t995e708dbd48dbac: std::cell::RefCell::new(None), __nm_t9dc9fd89e92834aa: std::cell::RefCell::new(None), __nm_t9fa1d5441754496e: std::cell::RefCell::new(None), __nm_t9fa5a261ab02946c: std::cell::RefCell::new(None), __nm_ta1c644921e38110b: std::cell::RefCell::new(None), __nm_ta59d23c59408040f: std::cell::RefCell::new(None), __nm_ta79dc0c08fc9336b: std::cell::RefCell::new(None), __nm_ta7ce2e9ba5625416: std::cell::RefCell::new(None), __nm_ta80dca30531fbe90: std::cell::RefCell::new(None), __nm_tab52609e76b500d8: std::cell::RefCell::new(None), __nm_tac64e6ddd81ce5da: std::cell::RefCell::new(None), __nm_taf8b082d79710d8e: std::cell::RefCell::new(None), __nm_tb0e594b20600194f: std::cell::RefCell::new(None), __nm_tb4f9541a15355ccd: std::cell::RefCell::new(None), __nm_tb4fa2cc3b3605c12: std::cell::RefCell::new(None), __nm_tb5ba4a5ffaf0c601: std::cell::RefCell::new(None), __nm_tb6de26b1bbd9d889: std::cell::RefCell::new(None), __nm_tb74ae04d17863114: std::cell::RefCell::new(None), __nm_tb774f43c919cd362: std::cell::RefCell::new(None), __nm_tb91ea74054fa0b9a: std::cell::RefCell::new(None), __nm_tb9da67b8d20cad93: std::cell::RefCell::new(None), __nm_tb9e0216f5f77d9cd: std::cell::RefCell::new(None), __nm_tbb2fcd486f632f1f: std::cell::RefCell::new(None), __nm_tbeebe9748c706a7f: std::cell::RefCell::new(None), __nm_tc004e1c1c6dfe911: std::cell::RefCell::new(None), __nm_tc010e61e87718a88: std::cell::RefCell::new(None), __nm_tc03d9f88b4b8fd69: std::cell::RefCell::new(None), __nm_tc232d4ef6267bdac: std::cell::RefCell::new(None), __nm_tc3dd9d8ca95ff476: std::cell::RefCell::new(None), __nm_tc4522a444aceff5b: std::cell::RefCell::new(None), __nm_tc514fc8ce804aafe: std::cell::RefCell::new(None), __nm_tc53076276e0c0460: std::cell::RefCell::new(None), __nm_tc5cdababc933a5f6: std::cell::RefCell::new(None), __nm_tc68c3812d6b485ba: std::cell::RefCell::new(None), __nm_tc9fd31b056361b36: std::cell::RefCell::new(None), __nm_tcd1baad4935da9c5: std::cell::RefCell::new(None), __nm_tcd5b00ad18fbf70a: std::cell::RefCell::new(None), __nm_td0d85b739f0d7558: std::cell::RefCell::new(None), __nm_td124620b3dfc6828: std::cell::RefCell::new(None), __nm_td2461949191865b0: std::cell::RefCell::new(None), __nm_td908d1a805aa0d75: std::cell::RefCell::new(None), __nm_tdaa18e78549b2fe7: std::cell::RefCell::new(None), __nm_tdb37e21d694f3b64: std::cell::RefCell::new(None), __nm_tdba3d76f3f80c081: std::cell::RefCell::new(None), __nm_tdbd301b66a566134: std::cell::RefCell::new(None), __nm_tdbf819a6f7a481a8: std::cell::RefCell::new(None), __nm_tdc08fd4b33c93f1e: std::cell::RefCell::new(None), __nm_tdfdce6c0c526971a: std::cell::RefCell::new(None), __nm_te075a63141d4228c: std::cell::RefCell::new(None), __nm_te0d3970848af2c8f: std::cell::RefCell::new(None), __nm_te14a0e7367e5f154: std::cell::RefCell::new(None), __nm_te3ca256e584378cb: std::cell::RefCell::new(None), __nm_te46c69f6326f4773: std::cell::RefCell::new(None), __nm_te88e93ef3437097d: std::cell::RefCell::new(None), __nm_te8c3a8eaa31e378d: std::cell::RefCell::new(None), __nm_te9f83fe3f6e96991: std::cell::RefCell::new(None), __nm_teb79b8839102eddf: std::cell::RefCell::new(None), __nm_tec3df30ee95e84a0: std::cell::RefCell::new(None), __nm_tee8acb5c673f209e: std::cell::RefCell::new(None), __nm_tf1328dece72f67ae: std::cell::RefCell::new(None), __nm_tf4e1a7f171f8b89a: std::cell::RefCell::new(None), __nm_tf7b28048d9c03414: std::cell::RefCell::new(None), __nm_tf8052105d22ab7c5: std::cell::RefCell::new(None), __nm_tf8763beb3c5d0bbc: std::cell::RefCell::new(None), __nm_tfcf780d655761898: std::cell::RefCell::new(None), __nm_tfd9f6e5e83b957eb: std::cell::RefCell::new(None), __nm_tfefbd9946477318f: std::cell::RefCell::new(None), k_strata_kernel_debug_char_094ea685_k2e9a0998: std::cell::RefCell::new(None), k_strata_kernel_debug_str_366768f8_k27edc633: std::cell::RefCell::new(None), k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a: std::cell::RefCell::new(None), k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c: std::cell::RefCell::new(None), k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc: std::cell::RefCell::new(None), k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b: std::cell::RefCell::new(None), k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b: std::cell::RefCell::new(None), k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039: std::cell::RefCell::new(None), k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef: std::cell::RefCell::new(None), k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb: std::cell::RefCell::new(None), k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_34350459_k0f9d5bf4: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_3dcb459a_k4cd7cc54: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0cb3817c: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0e2d6b57: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1343f97c: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k34339f08: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k38f6c5b0: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k44e32010: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4699560f: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k50acb3b9: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k73fa2007: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kad21edd6: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb5e57070: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc24aa311: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc7992ee8: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kcddaf27a: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kd2d56434: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke190c19d: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_8d466fb3_kb661ee3f: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_a02415b7_k0ae801b9: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k57fdc359: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k58d031dd: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kbebb6e9c: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c053eefea213274eb() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.__nm_c053eefea213274eb, || Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }
#[inline]
fn __nm_c079952335442a15b() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c079952335442a15b, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C3) })) }
#[inline]
fn __nm_c0b211b0b6b0d61b4() -> Tstd_Option_4876a7a4 { __NM_KS.with(|k| __nm_kget(&k.__nm_c0b211b0b6b0d61b4, || Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C0) })) }
#[inline]
fn __nm_c0d1130738e181488() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_c0d1130738e181488, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) })) }
#[inline]
fn __nm_c113757257a8e0f77() -> Tstrata_types_ArithOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c113757257a8e0f77, || Tstrata_types_ArithOp { v: Arc::new(__nm_Tstrata_types_ArithOp::C2) })) }
#[inline]
fn __nm_c1b702981a87e507f() -> Tstd_Option_960e8fd3 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1b702981a87e507f, || Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) })) }
#[inline]
fn __nm_c3009ab5c1d86c946() -> Tstrata_types_Scope { __NM_KS.with(|k| __nm_kget(&k.__nm_c3009ab5c1d86c946, || Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) })) }
#[inline]
fn __nm_c36c1606ce0a834a8() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_c36c1606ce0a834a8, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) })) }
#[inline]
fn __nm_c39be7b67c33bbd00() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c39be7b67c33bbd00, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) })) }
#[inline]
fn __nm_c3c38e3731f53ecd3() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_c3c38e3731f53ecd3, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) })) }
#[inline]
fn __nm_c4406cf77e749bec8() -> Tstd_Ordering { __NM_KS.with(|k| __nm_kget(&k.__nm_c4406cf77e749bec8, || Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) })) }
#[inline]
fn __nm_c4d585f84faff0289() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c4d585f84faff0289, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) })) }
#[inline]
fn __nm_c4dc67e8346867aff() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c4dc67e8346867aff, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C2) })) }
#[inline]
fn __nm_c63b58db0ea682dc4() -> Tstd_Ordering { __NM_KS.with(|k| __nm_kget(&k.__nm_c63b58db0ea682dc4, || Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) })) }
#[inline]
fn __nm_c6926578c5ab37e5d() -> Tstrata_types_ArithOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c6926578c5ab37e5d, || Tstrata_types_ArithOp { v: Arc::new(__nm_Tstrata_types_ArithOp::C1) })) }
#[inline]
fn __nm_c759e092d0fd62cce() -> Tstrata_types_Scope { __NM_KS.with(|k| __nm_kget(&k.__nm_c759e092d0fd62cce, || Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C2) })) }
#[inline]
fn __nm_c849d5159edbca3dc() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_c849d5159edbca3dc, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) })) }
#[inline]
fn __nm_c8980303cc5222626() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.__nm_c8980303cc5222626, || Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) })) }
#[inline]
fn __nm_c8c28abd90ca090e9() -> Tstrata_types_DurationUnit { __NM_KS.with(|k| __nm_kget(&k.__nm_c8c28abd90ca090e9, || Tstrata_types_DurationUnit { v: Arc::new(__nm_Tstrata_types_DurationUnit::C2) })) }
#[inline]
fn __nm_c948c4bcc47824dab() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c948c4bcc47824dab, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) })) }
#[inline]
fn __nm_ca4031d6280991d54() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_ca4031d6280991d54, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) })) }
#[inline]
fn __nm_ca9fda66cd665eaa2() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_ca9fda66cd665eaa2, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) })) }
#[inline]
fn __nm_cb0f03186d8901f17() -> Tstd_Option_2ae9e396 { __NM_KS.with(|k| __nm_kget(&k.__nm_cb0f03186d8901f17, || Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C0) })) }
#[inline]
fn __nm_cbb0a8aa7379e001d() -> Tstd_Option_59b01493 { __NM_KS.with(|k| __nm_kget(&k.__nm_cbb0a8aa7379e001d, || Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) })) }
#[inline]
fn __nm_cc01e2d1470e37137() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_cc01e2d1470e37137, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) })) }
#[inline]
fn __nm_cd61bfcc30a3c7c2a() -> Tstd_Ordering { __NM_KS.with(|k| __nm_kget(&k.__nm_cd61bfcc30a3c7c2a, || Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) })) }
#[inline]
fn __nm_cd73a0f4de3d891cc() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.__nm_cd73a0f4de3d891cc, || Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C4) })) }
#[inline]
fn __nm_cd97ee056c543aca5() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_cd97ee056c543aca5, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) })) }
#[inline]
fn __nm_cdb0e2a2fe664d05e() -> Tstrata_types_DurationUnit { __NM_KS.with(|k| __nm_kget(&k.__nm_cdb0e2a2fe664d05e, || Tstrata_types_DurationUnit { v: Arc::new(__nm_Tstrata_types_DurationUnit::C0) })) }
#[inline]
fn __nm_ce3e8b2ff318e336f() -> Tstrata_types_Scope { __NM_KS.with(|k| __nm_kget(&k.__nm_ce3e8b2ff318e336f, || Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C1) })) }
#[inline]
fn __nm_ce6ff510cfa3a156e() -> Tstrata_types_ArithOp { __NM_KS.with(|k| __nm_kget(&k.__nm_ce6ff510cfa3a156e, || Tstrata_types_ArithOp { v: Arc::new(__nm_Tstrata_types_ArithOp::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_cf8dbd778168afe03() -> Tstrata_types_DurationUnit { __NM_KS.with(|k| __nm_kget(&k.__nm_cf8dbd778168afe03, || Tstrata_types_DurationUnit { v: Arc::new(__nm_Tstrata_types_DurationUnit::C1) })) }
#[inline]
fn __nm_t016f98a9635c7c33() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t016f98a9635c7c33, || Arc::new(String::from("minutes")))) }
#[inline]
fn __nm_t020220ccbf0b0aaa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t020220ccbf0b0aaa, || Arc::new(String::from("AnyObject")))) }
#[inline]
fn __nm_t026ddbcdf94bb9e5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t026ddbcdf94bb9e5, || Arc::new(String::from("Members")))) }
#[inline]
fn __nm_t030393d72718b642() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t030393d72718b642, || Arc::new(String::from("Ledger { ")))) }
#[inline]
fn __nm_t05cc837e9fc34708() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t05cc837e9fc34708, || Arc::new(String::from("<=")))) }
#[inline]
fn __nm_t0975288d0e7b577e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0975288d0e7b577e, || Arc::new(String::from("ms_between")))) }
#[inline]
fn __nm_t0ab7e99f85fffc71() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0ab7e99f85fffc71, || Arc::new(String::from("unknown attribute ")))) }
#[inline]
fn __nm_t0bcdd6f9ef392993() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0bcdd6f9ef392993, || Arc::new(String::from("Ledger(")))) }
#[inline]
fn __nm_t0e826d759e6f6fb5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0e826d759e6f6fb5, || Arc::new(String::from("Str(")))) }
#[inline]
fn __nm_t126d2274a3efba6e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t126d2274a3efba6e, || Arc::new(String::from("a list holds literals only, found ")))) }
#[inline]
fn __nm_t130e7d4eb3e32b63() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t130e7d4eb3e32b63, || Arc::new(String::from("'")))) }
#[inline]
fn __nm_t135da9184abdfef6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t135da9184abdfef6, || Arc::new(String::from("New")))) }
#[inline]
fn __nm_t147bb94a94d87089() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t147bb94a94d87089, || Arc::new(String::from("text")))) }
#[inline]
fn __nm_t15cf6f3eb0b2d6d0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t15cf6f3eb0b2d6d0, || Arc::new(String::from("\\\\")))) }
#[inline]
fn __nm_t16e5e07391663283() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t16e5e07391663283, || Arc::new(String::from("\\r")))) }
#[inline]
fn __nm_t1a2bf721f2bbc389() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1a2bf721f2bbc389, || Arc::new(String::from("LedgerAccountId(")))) }
#[inline]
fn __nm_t1abab328af9ee2af() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1abab328af9ee2af, || Arc::new(String::from("None")))) }
#[inline]
fn __nm_t1cbe2c3134e0ac8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1cbe2c3134e0ac8e, || Arc::new(String::from("[")))) }
#[inline]
fn __nm_t1e384b53d9f9f063() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1e384b53d9f9f063, || Arc::new(String::from("days(")))) }
#[inline]
fn __nm_t1e4c5332e54ceae0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1e4c5332e54ceae0, || Arc::new(String::from("IndexBound { ")))) }
#[inline]
fn __nm_t20cda1a2a283c406() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t20cda1a2a283c406, || Arc::new(String::from("starts_with(")))) }
#[inline]
fn __nm_t2200ad70f62629a5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2200ad70f62629a5, || Arc::new(String::from("Record")))) }
#[inline]
fn __nm_t2279f79158ea7472() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2279f79158ea7472, || Arc::new(String::from("integer-overflow")))) }
#[inline]
fn __nm_t258a1e4b80338236() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t258a1e4b80338236, || Arc::new(String::from("new")))) }
#[inline]
fn __nm_t330d018e85c070ac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t330d018e85c070ac, || Arc::new(String::from("Create")))) }
#[inline]
fn __nm_t33788065f57c5828() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t33788065f57c5828, || Arc::new(String::from("Schema")))) }
#[inline]
fn __nm_t342967f5872e9640() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t342967f5872e9640, || Arc::new(String::from("\"")))) }
#[inline]
fn __nm_t35f5a9d53ca7f267() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t35f5a9d53ca7f267, || Arc::new(String::from("GreatestFirst")))) }
#[inline]
fn __nm_t36dcc78845bf56a2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t36dcc78845bf56a2, || Arc::new(String::from("lower")))) }
#[inline]
fn __nm_t370f94ec1a1f27dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t370f94ec1a1f27dc, || Arc::new(String::from("bool")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t385bf7f3e66b4eba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t385bf7f3e66b4eba, || Arc::new(String::from("hours(")))) }
#[inline]
fn __nm_t3a17d52cd659c0ac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3a17d52cd659c0ac, || Arc::new(String::from("if(")))) }
#[inline]
fn __nm_t3a586aaa070548f1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3a586aaa070548f1, || Arc::new(String::from(".")))) }
#[inline]
fn __nm_t3b140fd6ebd8fd73() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3b140fd6ebd8fd73, || Arc::new(String::from("Int(")))) }
#[inline]
fn __nm_t3b8cd80840d11ba8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3b8cd80840d11ba8, || Arc::new(String::from("-")))) }
#[inline]
fn __nm_t3c5aeb5c0a86ceb8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3c5aeb5c0a86ceb8, || Arc::new(String::from("FieldId(")))) }
#[inline]
fn __nm_t3dfa92cf0770a7a6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3dfa92cf0770a7a6, || Arc::new(String::from("Bool(")))) }
#[inline]
fn __nm_t431f77e4d2b517de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t431f77e4d2b517de, || Arc::new(String::from("Null")))) }
#[inline]
fn __nm_t4321983836e4199f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4321983836e4199f, || Arc::new(String::from("Delete")))) }
#[inline]
fn __nm_t4456975ac489300d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4456975ac489300d, || Arc::new(String::from("Update")))) }
#[inline]
fn __nm_t446930593e60b237() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t446930593e60b237, || Arc::new(String::from("List")))) }
#[inline]
fn __nm_t468ea366965c92ea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t468ea366965c92ea, || Arc::new(String::from("RecordId(")))) }
#[inline]
fn __nm_t4745d70ea658f83f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4745d70ea658f83f, || Arc::new(String::from("and/or")))) }
#[inline]
fn __nm_t4baf4c15162fbb2b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4baf4c15162fbb2b, || Arc::new(String::from("contains")))) }
#[inline]
fn __nm_t4cfe04af4dda8281() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4cfe04af4dda8281, || Arc::new(String::from("\\0")))) }
#[inline]
fn __nm_t4ead36615eb69424() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4ead36615eb69424, || Arc::new(String::from("if")))) }
#[inline]
fn __nm_t4eb0277629bec949() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4eb0277629bec949, || Arc::new(String::from("Ident(")))) }
#[inline]
fn __nm_t4ebf50e7eadbafe6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4ebf50e7eadbafe6, || Arc::new(String::from("Object(")))) }
#[inline]
fn __nm_t5048edee0aab0de5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5048edee0aab0de5, || Arc::new(String::from("\\'")))) }
#[inline]
fn __nm_t50b2d6e700a2b18a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t50b2d6e700a2b18a, || Arc::new(String::from("unterminated string")))) }
#[inline]
fn __nm_t513d116cad0cd4f3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t513d116cad0cd4f3, || Arc::new(String::from("undeclared parameter ")))) }
#[inline]
fn __nm_t525b8a727ecb8f16() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t525b8a727ecb8f16, || Arc::new(String::from("is_slug")))) }
#[inline]
fn __nm_t5260650a9abd9bde() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5260650a9abd9bde, || Arc::new(String::from("and")))) }
#[inline]
fn __nm_t5360e10c02f30dc2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5360e10c02f30dc2, || Arc::new(String::from("graphemes(")))) }
#[inline]
fn __nm_t5534a739d9d20f7f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5534a739d9d20f7f, || Arc::new(String::from("LedgerUnit(")))) }
#[inline]
fn __nm_t57595963b7e36b7f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t57595963b7e36b7f, || Arc::new(String::from("Time")))) }
#[inline]
fn __nm_t5903b5e6bc15b8ed() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5903b5e6bc15b8ed, || Arc::new(String::from(", ")))) }
#[inline]
fn __nm_t5caba1b6f875b78d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5caba1b6f875b78d, || Arc::new(String::from("Entries { ")))) }
#[inline]
fn __nm_t5cb69644eea3cb65() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5cb69644eea3cb65, || Arc::new(String::from("contains(")))) }
#[inline]
fn __nm_t5cb79b34cf139381() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5cb79b34cf139381, || Arc::new(String::from("following a reference")))) }
#[inline]
fn __nm_t5ecffb9a4a99476b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5ecffb9a4a99476b, || Arc::new(String::from("concat")))) }
#[inline]
fn __nm_t60265979e9b68a26() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t60265979e9b68a26, || Arc::new(String::from("is_slug(")))) }
#[inline]
fn __nm_t604a7d77e9238547() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t604a7d77e9238547, || Arc::new(String::from("true")))) }
#[inline]
fn __nm_t6288ef56f7273a52() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6288ef56f7273a52, || Arc::new(String::from("LedgerScope(")))) }
#[inline]
fn __nm_t66c7111d2390bf01() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t66c7111d2390bf01, || Arc::new(String::from("Sym(")))) }
#[inline]
fn __nm_t685ef9a1d43ac480() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t685ef9a1d43ac480, || Arc::new(String::from(">=")))) }
#[inline]
fn __nm_t6b16b525440c66c1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6b16b525440c66c1, || Arc::new(String::from("PoolUsed { ")))) }
#[inline]
fn __nm_t6b3a51fd8ac7a6d4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6b3a51fd8ac7a6d4, || Arc::new(String::from("Manage")))) }
#[inline]
fn __nm_t6b59deff6fe838e5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6b59deff6fe838e5, || Arc::new(String::from("unknown name ")))) }
#[inline]
fn __nm_t6b942daf902a27a5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6b942daf902a27a5, || Arc::new(String::from("ByFields { ")))) }
#[inline]
fn __nm_t6ddef9ab3676c4a7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6ddef9ab3676c4a7, || Arc::new(String::from("Read")))) }
#[inline]
fn __nm_t7067a6eec88c27b9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7067a6eec88c27b9, || Arc::new(String::from("or")))) }
#[inline]
fn __nm_t72837e700429d137() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t72837e700429d137, || Arc::new(String::from("PrincipalId(")))) }
#[inline]
fn __nm_t72abdabd1ba9e6aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t72abdabd1ba9e6aa, || Arc::new(String::from("Ranked { ")))) }
#[inline]
fn __nm_t73c39676df36e7a3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t73c39676df36e7a3, || Arc::new(String::from("LeastFirst")))) }
#[inline]
fn __nm_t74fc3d2cefeeff3c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t74fc3d2cefeeff3c, || Arc::new(String::from("timestamp")))) }
#[inline]
fn __nm_t77413b11a83af426() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t77413b11a83af426, || Arc::new(String::from("null")))) }
#[inline]
fn __nm_t77ad6e5353d9880e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t77ad6e5353d9880e, || Arc::new(String::from("lower(")))) }
#[inline]
fn __nm_t79790f7b5ae47301() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t79790f7b5ae47301, || Arc::new(String::from("concat(")))) }
#[inline]
fn __nm_t79aef6c576b4c77a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t79aef6c576b4c77a, || Arc::new(String::from("is_emoji")))) }
#[inline]
fn __nm_t7b7e6b232f3ae025() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7b7e6b232f3ae025, || Arc::new(String::from("not(")))) }
#[inline]
fn __nm_t7b97bd8aec032247() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7b97bd8aec032247, || Arc::new(String::from("ancestor_of")))) }
#[inline]
fn __nm_t7d2744876416b8ae() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7d2744876416b8ae, || Arc::new(String::from("is_null(")))) }
#[inline]
fn __nm_t7e15593219a5c010() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7e15593219a5c010, || Arc::new(String::from("in")))) }
#[inline]
fn __nm_t835ee9e2a8ddc9b9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t835ee9e2a8ddc9b9, || Arc::new(String::from("string-too-long")))) }
#[inline]
fn __nm_t83ffbce60b62dd64() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t83ffbce60b62dd64, || Arc::new(String::from("List(")))) }
#[inline]
fn __nm_t850a0a475d52a7e7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t850a0a475d52a7e7, || Arc::new(String::from("Some(")))) }
#[inline]
fn __nm_t85b8a7c4413c1b38() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t85b8a7c4413c1b38, || Arc::new(String::from("ordering")))) }
#[inline]
fn __nm_t89d60fc329ef21b7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t89d60fc329ef21b7, || Arc::new(String::from("Expiring { ")))) }
#[inline]
fn __nm_t8a53c05961107e0d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8a53c05961107e0d, || Arc::new(String::from("\\u{")))) }
#[inline]
fn __nm_t8e18b6d102b7559f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8e18b6d102b7559f, || Arc::new(String::from("ms_between(")))) }
#[inline]
fn __nm_t8f06b0a6aa62807b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8f06b0a6aa62807b, || Arc::new(String::from("expected a number, found ")))) }
#[inline]
fn __nm_t90bf7c5e860b5af5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t90bf7c5e860b5af5, || Arc::new(String::from("bad escape: None")))) }
#[inline]
fn __nm_t914e0fcb24e8fba3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t914e0fcb24e8fba3, || Arc::new(String::from("Limit { ")))) }
#[inline]
fn __nm_t9230f6337ef9df60() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9230f6337ef9df60, || Arc::new(String::from("PairPage { ")))) }
#[inline]
fn __nm_t945abf4c7178574f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t945abf4c7178574f, || Arc::new(String::from("(")))) }
#[inline]
fn __nm_t96e15df6c9abf5b2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t96e15df6c9abf5b2, || Arc::new(String::from("==")))) }
#[inline]
fn __nm_t975caf8125214109() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t975caf8125214109, || Arc::new(String::from("Summary(")))) }
#[inline]
fn __nm_t98cfe54bf85303f8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t98cfe54bf85303f8, || Arc::new(String::from("expected ")))) }
#[inline]
fn __nm_t995e708dbd48dbac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t995e708dbd48dbac, || Arc::new(String::from("text(")))) }
#[inline]
fn __nm_t9dc9fd89e92834aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9dc9fd89e92834aa, || Arc::new(String::from("int")))) }
#[inline]
fn __nm_t9fa1d5441754496e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9fa1d5441754496e, || Arc::new(String::from("Ref")))) }
#[inline]
fn __nm_t9fa5a261ab02946c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9fa5a261ab02946c, || Arc::new(String::from("now")))) }
#[inline]
fn __nm_ta1c644921e38110b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta1c644921e38110b, || Arc::new(String::from("has_role(")))) }
#[inline]
fn __nm_ta59d23c59408040f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta59d23c59408040f, || Arc::new(String::from("string")))) }
#[inline]
fn __nm_ta79dc0c08fc9336b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta79dc0c08fc9336b, || Arc::new(String::from("record")))) }
#[inline]
fn __nm_ta7ce2e9ba5625416() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta7ce2e9ba5625416, || Arc::new(String::from(" ")))) }
#[inline]
fn __nm_ta80dca30531fbe90() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta80dca30531fbe90, || Arc::new(String::from("IndexPage { ")))) }
#[inline]
fn __nm_tab52609e76b500d8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tab52609e76b500d8, || Arc::new(String::from("Ref(")))) }
#[inline]
fn __nm_tac64e6ddd81ce5da() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tac64e6ddd81ce5da, || Arc::new(String::from("cannot compare ")))) }
#[inline]
fn __nm_taf8b082d79710d8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taf8b082d79710d8e, || Arc::new(String::from("minutes(")))) }
#[inline]
fn __nm_tb0e594b20600194f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb0e594b20600194f, || Arc::new(String::from("a record id is not negative")))) }
#[inline]
fn __nm_tb4f9541a15355ccd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb4f9541a15355ccd, || Arc::new(String::from(")")))) }
#[inline]
fn __nm_tb4fa2cc3b3605c12() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb4fa2cc3b3605c12, || Arc::new(String::from("false")))) }
#[inline]
fn __nm_tb5ba4a5ffaf0c601() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb5ba4a5ffaf0c601, || Arc::new(String::from("unknown role ")))) }
#[inline]
fn __nm_tb6de26b1bbd9d889() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb6de26b1bbd9d889, || Arc::new(String::from("]")))) }
#[inline]
fn __nm_tb74ae04d17863114() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb74ae04d17863114, || Arc::new(String::from("Int")))) }
#[inline]
fn __nm_tb774f43c919cd362() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb774f43c919cd362, || Arc::new(String::from("UnitUsed { ")))) }
#[inline]
fn __nm_tb91ea74054fa0b9a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb91ea74054fa0b9a, || Arc::new(String::from("ByField { ")))) }
#[inline]
fn __nm_tb9da67b8d20cad93() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb9da67b8d20cad93, || Arc::new(String::from("*")))) }
#[inline]
fn __nm_tb9e0216f5f77d9cd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb9e0216f5f77d9cd, || Arc::new(String::from("param.")))) }
#[inline]
fn __nm_tbb2fcd486f632f1f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbb2fcd486f632f1f, || Arc::new(String::from("PageOf { ")))) }
#[inline]
fn __nm_tbeebe9748c706a7f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbeebe9748c706a7f, || Arc::new(String::from("+")))) }
#[inline]
fn __nm_tc004e1c1c6dfe911() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc004e1c1c6dfe911, || Arc::new(String::from("Limits")))) }
#[inline]
fn __nm_tc010e61e87718a88() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc010e61e87718a88, || Arc::new(String::from("graphemes")))) }
#[inline]
fn __nm_tc03d9f88b4b8fd69() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc03d9f88b4b8fd69, || Arc::new(String::from("ancestor_of(")))) }
#[inline]
fn __nm_tc232d4ef6267bdac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc232d4ef6267bdac, || Arc::new(String::from("expected a name, found ")))) }
#[inline]
fn __nm_tc3dd9d8ca95ff476() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc3dd9d8ca95ff476, || Arc::new(String::from("IndexPosition { ")))) }
#[inline]
fn __nm_tc4522a444aceff5b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc4522a444aceff5b, || Arc::new(String::from("reference")))) }
#[inline]
fn __nm_tc514fc8ce804aafe() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc514fc8ce804aafe, || Arc::new(String::from("Principal { ")))) }
#[inline]
fn __nm_tc53076276e0c0460() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc53076276e0c0460, || Arc::new(String::from("principal")))) }
#[inline]
fn __nm_tc5cdababc933a5f6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc5cdababc933a5f6, || Arc::new(String::from("Time(")))) }
#[inline]
fn __nm_tc68c3812d6b485ba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc68c3812d6b485ba, || Arc::new(String::from("Record { ")))) }
#[inline]
fn __nm_tc9fd31b056361b36() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc9fd31b056361b36, || Arc::new(String::from("unexpected character ")))) }
#[inline]
fn __nm_tcd1baad4935da9c5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcd1baad4935da9c5, || Arc::new(String::from("\\t")))) }
#[inline]
fn __nm_tcd5b00ad18fbf70a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcd5b00ad18fbf70a, || Arc::new(String::from("unexpected ")))) }
#[inline]
fn __nm_td0d85b739f0d7558() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td0d85b739f0d7558, || Arc::new(String::from("list")))) }
#[inline]
fn __nm_td124620b3dfc6828() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td124620b3dfc6828, || Arc::new(String::from("AllOf(")))) }
#[inline]
fn __nm_td2461949191865b0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td2461949191865b0, || Arc::new(String::from("Old")))) }
#[inline]
fn __nm_td908d1a805aa0d75() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td908d1a805aa0d75, || Arc::new(String::from("is_emoji(")))) }
#[inline]
fn __nm_tdaa18e78549b2fe7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdaa18e78549b2fe7, || Arc::new(String::from("len")))) }
#[inline]
fn __nm_tdb37e21d694f3b64() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdb37e21d694f3b64, || Arc::new(String::from("Pool { ")))) }
#[inline]
fn __nm_tdba3d76f3f80c081() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdba3d76f3f80c081, || Arc::new(String::from("<")))) }
#[inline]
fn __nm_tdbd301b66a566134() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdbd301b66a566134, || Arc::new(String::from("\\")))) }
#[inline]
fn __nm_tdbf819a6f7a481a8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdbf819a6f7a481a8, || Arc::new(String::from("if branches differ: ")))) }
#[inline]
fn __nm_tdc08fd4b33c93f1e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdc08fd4b33c93f1e, || Arc::new(String::from("old")))) }
#[inline]
fn __nm_tdfdce6c0c526971a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdfdce6c0c526971a, || Arc::new(String::from("Any")))) }
#[inline]
fn __nm_te075a63141d4228c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te075a63141d4228c, || Arc::new(String::from("cannot compare a ")))) }
#[inline]
fn __nm_te0d3970848af2c8f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te0d3970848af2c8f, || Arc::new(String::from("!=")))) }
#[inline]
fn __nm_te14a0e7367e5f154() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te14a0e7367e5f154, || Arc::new(String::from("EntryByKey { ")))) }
#[inline]
fn __nm_te3ca256e584378cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te3ca256e584378cb, || Arc::new(String::from("not")))) }
#[inline]
fn __nm_te46c69f6326f4773() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te46c69f6326f4773, || Arc::new(String::from("LedgerPoolName(")))) }
#[inline]
fn __nm_te88e93ef3437097d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te88e93ef3437097d, || Arc::new(String::from("ancestor_of takes a string literal here")))) }
#[inline]
fn __nm_te8c3a8eaa31e378d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te8c3a8eaa31e378d, || Arc::new(String::from("ObjectTypeId(")))) }
#[inline]
fn __nm_te9f83fe3f6e96991() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te9f83fe3f6e96991, || Arc::new(String::from(">")))) }
#[inline]
fn __nm_teb79b8839102eddf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_teb79b8839102eddf, || Arc::new(String::from("days")))) }
#[inline]
fn __nm_tec3df30ee95e84a0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tec3df30ee95e84a0, || Arc::new(String::from("Bool")))) }
#[inline]
fn __nm_tee8acb5c673f209e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tee8acb5c673f209e, || Arc::new(String::from("Str")))) }
#[inline]
fn __nm_tf1328dece72f67ae() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf1328dece72f67ae, || Arc::new(String::from("len(")))) }
#[inline]
fn __nm_tf4e1a7f171f8b89a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf4e1a7f171f8b89a, || Arc::new(String::from("Account { ")))) }
#[inline]
fn __nm_tf7b28048d9c03414() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf7b28048d9c03414, || Arc::new(String::from("\\n")))) }
#[inline]
fn __nm_tf8052105d22ab7c5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf8052105d22ab7c5, || Arc::new(String::from("starts_with")))) }
#[inline]
fn __nm_tf8763beb3c5d0bbc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf8763beb3c5d0bbc, || Arc::new(String::from("bad escape: Some(")))) }
#[inline]
fn __nm_tfcf780d655761898() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfcf780d655761898, || Arc::new(String::from("hours")))) }
#[inline]
fn __nm_tfd9f6e5e83b957eb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfd9f6e5e83b957eb, || Arc::new(String::from("number out of range: ")))) }
#[inline]
fn __nm_tfefbd9946477318f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfefbd9946477318f, || Arc::new(String::from(",")))) }

