#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_2::*;
use nmv_std_char_cyc_3::*;
use nmv_std_char_cyc_4::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_model::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_2ae9e396 {
C0,
C1(Tstrata_kernel_model_core_tenant_rule_language_Token),
}
#[derive(Clone)]
pub struct Tstd_Option_2ae9e396 { pub v: Arc<__nm_Tstd_Option_2ae9e396> }

impl Tstd_Option_2ae9e396 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C0) } }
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
pub fn __nm_zero() -> Self { Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) } }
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
pub fn __nm_zero() -> Self { Tstd_Tuple2_9214bf06 { f_0: Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(Arc::<str>::from(""))) }, f_1: Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: Arc::new(Vec::new()), f_1: Big::default() } } }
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
pub f_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>,
pub f_1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f>,
}

impl Tstrata_kernel_model_core_tenant_rule_language_Record {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_Record { f_0: (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>), f_1: (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_fb6d630f { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f>) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_model_core_tenant_rule_language_Token {
C0(Arc<str>),
C1(i64),
C2(Arc<str>),
C3(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_model_core_tenant_rule_language_Token { pub v: Arc<__nm_Tstrata_kernel_model_core_tenant_rule_language_Token> }

impl Tstrata_kernel_model_core_tenant_rule_language_Token {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(Arc::<str>::from(""))) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_model_core_tenant_rule_language_TypeEnv {
pub f_0: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>>,
pub f_1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>,
pub f_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>>,
pub f_3: Arc<dyn Fn(Arc<str>) -> u8>,
pub f_4: Arc<dyn Fn(Arc<str>) -> u8>,
}

impl Tstrata_kernel_model_core_tenant_rule_language_TypeEnv {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_TypeEnv { f_0: (Arc::new(|_p0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e> { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>>), f_1: (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_6525f067 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>), f_2: (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>>), f_3: (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>), f_4: (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>) } }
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
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_fe8fc072 { pub v: Arc<__nm_Tstrata_types_Result_fe8fc072> }

impl Tstrata_types_Result_fe8fc072 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C0(Arc::new(Vec::new()))) } }
}

pub fn k_strata_kernel_debug_bool_a84b00b3(mut a0: u8) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
if (a0) != 0 {
r_0 = Arc::<str>::from("true");
} else {
r_0 = Arc::<str>::from("false");
}
return r_0;
}

pub fn k_strata_kernel_debug_char_094ea685(mut a0: u32) -> Arc<str> {
let mut t_50: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
let mut t_51: Big = Big::default();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
t_50 = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_debug_char_094ea685_l_0(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_51 = k_std_char_code_b1b749bb(a0);
t_52 = (&*(t_50))(t_51);
t_53 = __nm_cat(&*(Arc::<str>::from("'")), &*(t_52));
return __nm_cat(&*(t_53), &*(Arc::<str>::from("'")));
}

pub fn k_strata_kernel_debug_char_094ea685_l_0(mut a0: Big) -> Arc<str> {
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_38: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut r_43: Arc<str> = Arc::<str>::from("");
let mut r_44: Arc<str> = Arc::<str>::from("");
let mut r_45: Arc<str> = Arc::<str>::from("");
let mut r_46: Arc<str> = Arc::<str>::from("");
let mut r_47: Arc<str> = Arc::<str>::from("");
let mut r_48: Arc<str> = Arc::<str>::from("");
let mut r_49: Arc<str> = Arc::<str>::from("");
t_1 = Big::S(0i64);
t_2 = __nm_beq(a0.clone(), t_1);
if (t_2) != 0 {
r_49 = Arc::<str>::from("\\0");
} else {
t_3 = Big::S(9i64);
t_4 = __nm_beq(a0.clone(), t_3);
if (t_4) != 0 {
r_48 = Arc::<str>::from("\\t");
} else {
t_5 = Big::S(10i64);
t_6 = __nm_beq(a0.clone(), t_5);
if (t_6) != 0 {
r_47 = Arc::<str>::from("\\n");
} else {
t_7 = Big::S(13i64);
t_8 = __nm_beq(a0.clone(), t_7);
if (t_8) != 0 {
r_46 = Arc::<str>::from("\\r");
} else {
t_9 = Big::S(92i64);
t_10 = __nm_beq(a0.clone(), t_9);
if (t_10) != 0 {
r_45 = Arc::<str>::from("\\\\");
} else {
t_11 = Big::S(39i64);
t_12 = __nm_beq(a0.clone(), t_11);
if (t_12) != 0 {
t_13 = Arc::new(Vec::<Big>::new());
t_14 = { let mut __t = t_13; let __v = a0; __nm_push("strata.kernel.debug.char", &mut __t, __v); __t };
t_15 = k_std_unicode_encode_7dd1ca56(t_14);
r_44 = __nm_cat(&*(Arc::<str>::from("\\")), &*(t_15));
} else {
t_16 = Big::S(32i64);
t_17 = __nm_blt(a0.clone(), t_16);
t_18 = Big::S(127i64);
t_19 = __nm_beq(a0.clone(), t_18);
t_20 = ((t_17) | (t_19));
if (t_20) != 0 {
t_38 = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_debug_char_094ea685_l_21(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_39 = (&*(t_38))(a0);
t_40 = __nm_cat(&*(Arc::<str>::from("\\u{")), &*(t_39));
r_43 = __nm_cat(&*(t_40), &*(Arc::<str>::from("}")));
} else {
t_41 = Arc::new(Vec::<Big>::new());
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

pub fn k_strata_kernel_debug_char_094ea685_l_21(mut a0: Big) -> Arc<str> {
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut r_29: Big = Big::default();
let mut t_30: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut r_37: Arc<str> = Arc::<str>::from("");
let mut slf: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
slf = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_debug_char_094ea685_l_21(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_22 = Big::S(16i64);
t_23 = __nm_blt(a0.clone(), t_22);
if (t_23) != 0 {
t_24 = Arc::new(Vec::<Big>::new());
t_25 = Big::S(10i64);
t_26 = __nm_blt(a0.clone(), t_25);
if (t_26) != 0 {
t_27 = Big::S(48i64);
r_29 = __nm_badd(a0, t_27);
} else {
t_28 = Big::S(87i64);
r_29 = __nm_badd(a0, t_28);
}
t_30 = { let mut __t = t_24; let __v = r_29; __nm_push("strata.kernel.debug.char", &mut __t, __v); __t };
r_37 = k_std_unicode_encode_7dd1ca56(t_30);
} else {
t_31 = Big::S(16i64);
if (__nm_beq(t_31.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.char", &*(Arc::<str>::from("division by zero")));
} else {
}
t_32 = __nm_bediv(a0.clone(), t_31);
t_33 = (&*(slf.clone()))(t_32);
t_34 = Big::S(16i64);
if (__nm_beq(t_34.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.char", &*(Arc::<str>::from("division by zero")));
} else {
}
t_35 = __nm_bemod(a0, t_34);
t_36 = (&*(slf))(t_35);
r_37 = __nm_cat(&*(t_33), &*(t_36));
}
return r_37;
}

pub fn k_strata_kernel_debug_i64_83d260ae(mut a0: i64) -> Arc<str> {
let mut t_0: Big = Big::default();
t_0 = __nm_bofs(((a0) as i128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_model_core_tenant_ru_eb124835(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str> {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Ident(")), &*(t_1));
r_12 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_debug_i64_83d260ae(v_3);
t_5 = __nm_cat(&*(Arc::<str>::from("Int(")), &*(t_4));
r_12 = __nm_cat(&*(t_5), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_debug_str_366768f8(v_6);
t_8 = __nm_cat(&*(Arc::<str>::from("Str(")), &*(t_7));
r_12 = __nm_cat(&*(t_8), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_9 = __f0.clone();
t_10 = k_strata_kernel_debug_str_366768f8(v_9);
t_11 = __nm_cat(&*(Arc::<str>::from("Sym(")), &*(t_10));
r_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_debug_option_ebf99868_u(mut a0: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>, mut a1: Tstd_Option_2ae9e396) -> Arc<str> {
let mut v_0: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
r_3 = Arc::<str>::from("None");
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_0 = __f0.clone();
t_1 = (&*(a0))(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Some(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_str_366768f8(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u32 = 0u32;
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_56: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
let mut t_57: Big = Big::default();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = Arc::<str>::from("");
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.str");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_56 = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_debug_str_366768f8_l_6(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_57 = k_std_char_code_b1b749bb(t_2);
t_58 = (&*(t_56))(t_57);
t_1 = __nm_cat(&*(t_1), &*(t_58));
t_3 = (t_3).wrapping_add(1u64);
}
t_59 = __nm_cat(&*(Arc::<str>::from("\"")), &*(t_1));
return __nm_cat(&*(t_59), &*(Arc::<str>::from("\"")));
}

pub fn k_strata_kernel_debug_str_366768f8_l_27(mut a0: Big) -> Arc<str> {
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut r_35: Big = Big::default();
let mut t_36: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut r_43: Arc<str> = Arc::<str>::from("");
let mut slf: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
slf = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_debug_str_366768f8_l_27(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_28 = Big::S(16i64);
t_29 = __nm_blt(a0.clone(), t_28);
if (t_29) != 0 {
t_30 = Arc::new(Vec::<Big>::new());
t_31 = Big::S(10i64);
t_32 = __nm_blt(a0.clone(), t_31);
if (t_32) != 0 {
t_33 = Big::S(48i64);
r_35 = __nm_badd(a0, t_33);
} else {
t_34 = Big::S(87i64);
r_35 = __nm_badd(a0, t_34);
}
t_36 = { let mut __t = t_30; let __v = r_35; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
r_43 = k_std_unicode_encode_7dd1ca56(t_36);
} else {
t_37 = Big::S(16i64);
if (__nm_beq(t_37.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.str", &*(Arc::<str>::from("division by zero")));
} else {
}
t_38 = __nm_bediv(a0.clone(), t_37);
t_39 = (&*(slf.clone()))(t_38);
t_40 = Big::S(16i64);
if (__nm_beq(t_40.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.str", &*(Arc::<str>::from("division by zero")));
} else {
}
t_41 = __nm_bemod(a0, t_40);
t_42 = (&*(slf))(t_41);
r_43 = __nm_cat(&*(t_39), &*(t_42));
}
return r_43;
}

pub fn k_strata_kernel_debug_str_366768f8_l_6(mut a0: Big) -> Arc<str> {
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_44: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut r_49: Arc<str> = Arc::<str>::from("");
let mut r_50: Arc<str> = Arc::<str>::from("");
let mut r_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Arc<str> = Arc::<str>::from("");
let mut r_53: Arc<str> = Arc::<str>::from("");
let mut r_54: Arc<str> = Arc::<str>::from("");
let mut r_55: Arc<str> = Arc::<str>::from("");
t_7 = Big::S(0i64);
t_8 = __nm_beq(a0.clone(), t_7);
if (t_8) != 0 {
r_55 = Arc::<str>::from("\\0");
} else {
t_9 = Big::S(9i64);
t_10 = __nm_beq(a0.clone(), t_9);
if (t_10) != 0 {
r_54 = Arc::<str>::from("\\t");
} else {
t_11 = Big::S(10i64);
t_12 = __nm_beq(a0.clone(), t_11);
if (t_12) != 0 {
r_53 = Arc::<str>::from("\\n");
} else {
t_13 = Big::S(13i64);
t_14 = __nm_beq(a0.clone(), t_13);
if (t_14) != 0 {
r_52 = Arc::<str>::from("\\r");
} else {
t_15 = Big::S(92i64);
t_16 = __nm_beq(a0.clone(), t_15);
if (t_16) != 0 {
r_51 = Arc::<str>::from("\\\\");
} else {
t_17 = Big::S(34i64);
t_18 = __nm_beq(a0.clone(), t_17);
if (t_18) != 0 {
t_19 = Arc::new(Vec::<Big>::new());
t_20 = { let mut __t = t_19; let __v = a0; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
t_21 = k_std_unicode_encode_7dd1ca56(t_20);
r_50 = __nm_cat(&*(Arc::<str>::from("\\")), &*(t_21));
} else {
t_22 = Big::S(32i64);
t_23 = __nm_blt(a0.clone(), t_22);
t_24 = Big::S(127i64);
t_25 = __nm_beq(a0.clone(), t_24);
t_26 = ((t_23) | (t_25));
if (t_26) != 0 {
t_44 = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_debug_str_366768f8_l_27(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_45 = (&*(t_44))(a0);
t_46 = __nm_cat(&*(Arc::<str>::from("\\u{")), &*(t_45));
r_49 = __nm_cat(&*(t_46), &*(Arc::<str>::from("}")));
} else {
t_47 = Arc::new(Vec::<Big>::new());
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

pub fn k_strata_kernel_debug_types_Action_c1269c7d(mut a0: Tstrata_types_Action) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Action::C0 => {
r_0 = Arc::<str>::from("Read");
}
__nm_Tstrata_types_Action::C1 => {
r_0 = Arc::<str>::from("Create");
}
__nm_Tstrata_types_Action::C2 => {
r_0 = Arc::<str>::from("Update");
}
__nm_Tstrata_types_Action::C3 => {
r_0 = Arc::<str>::from("Delete");
}
__nm_Tstrata_types_Action::C4 => {
r_0 = Arc::<str>::from("Manage");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_AgentPolicy_52f85771(mut a0: Tstrata_types_AgentPolicy) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AgentPolicy::C0 => {
r_0 = Arc::<str>::from("Direct");
}
__nm_Tstrata_types_AgentPolicy::C1 => {
r_0 = Arc::<str>::from("Preview");
}
__nm_Tstrata_types_AgentPolicy::C2 => {
r_0 = Arc::<str>::from("Approval");
}
__nm_Tstrata_types_AgentPolicy::C3 => {
r_0 = Arc::<str>::from("Deny");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13(mut a0: Tstrata_types_AggregateDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_10: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_15: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_20: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<dyn Fn(u32) -> Arc<str>> = (Arc::new(|_p0: u32| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<str>>);
let mut t_25: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: u8 = 0u8;
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: u32 = 0u32;
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TimeBucket| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<str>>);
let mut t_38: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_SummaryDecl| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<str>>);
let mut t_43: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("AggregateDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_AggregateId_6be6374b(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", kind: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_AggregateKind_d120cc03(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", field: ")));
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_option_38f43224_u(t_9, t_10);
t_12 = __nm_cat(&*(t_8), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(", group_by: ")));
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_debug_option_38f43224_u(t_14, t_15);
t_17 = __nm_cat(&*(t_13), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", group_by_second: ")));
t_19 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_debug_option_38f43224_u(t_19, t_20);
t_22 = __nm_cat(&*(t_18), &*(t_21));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(", n: ")));
t_24 = { (Arc::new(move |_a0: u32| -> Arc<str> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<str>>) };
t_25 = a0.f_5.clone();
t_26 = k_strata_kernel_debug_option_20a64c27_u(t_24, t_25);
t_27 = __nm_cat(&*(t_23), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(", descending: ")));
t_29 = a0.f_6.clone();
t_30 = k_strata_kernel_debug_bool_a84b00b3(t_29);
t_31 = __nm_cat(&*(t_28), &*(t_30));
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(", scan_bound: ")));
t_33 = a0.f_7.clone();
t_34 = k_strata_kernel_debug_u32_b59a57a5(t_33);
t_35 = __nm_cat(&*(t_32), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(", bucket: ")));
t_37 = { (Arc::new(move |_a0: Tstrata_types_TimeBucket| -> Arc<str> { k_strata_kernel_debug_types_TimeBucket_51cc12f1(_a0) }) as Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<str>>) };
t_38 = a0.f_8.clone();
t_39 = k_strata_kernel_debug_option_248b9a38_u(t_37, t_38);
t_40 = __nm_cat(&*(t_36), &*(t_39));
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(", maintained: ")));
t_42 = { (Arc::new(move |_a0: Tstrata_types_SummaryDecl| -> Arc<str> { k_strata_kernel_debug_types_SummaryDecl_c77b88c6(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<str>>) };
t_43 = a0.f_9.clone();
t_44 = k_strata_kernel_debug_option_948d7582_u(t_42, t_43);
t_45 = __nm_cat(&*(t_41), &*(t_44));
return __nm_cat(&*(t_45), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_AggregateId_6be6374b(mut a0: Tstrata_types_AggregateId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("AggregateId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_AggregateKind_d120cc03(mut a0: Tstrata_types_AggregateKind) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_0 = Arc::<str>::from("Count");
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_0 = Arc::<str>::from("Sum");
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_0 = Arc::<str>::from("Average");
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_0 = Arc::<str>::from("Minimum");
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_0 = Arc::<str>::from("Maximum");
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_0 = Arc::<str>::from("Top");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_ArgSource_1a221156(mut a0: Tstrata_types_ArgSource) -> Arc<str> {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut r_20: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Route(")), &*(t_1));
r_20 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_debug_str_366768f8(v_3);
t_5 = __nm_cat(&*(Arc::<str>::from("Request(")), &*(t_4));
r_20 = __nm_cat(&*(t_5), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_debug_types_Value_e585e563(v_6);
t_8 = __nm_cat(&*(Arc::<str>::from("Const(")), &*(t_7));
r_20 = __nm_cat(&*(t_8), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
t_11 = __nm_cat(&*(Arc::<str>::from("Section { ")), &*(Arc::<str>::from("section: ")));
t_12 = k_strata_kernel_debug_str_366768f8(v_9);
t_13 = __nm_cat(&*(t_11), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(", attribute: ")));
t_15 = k_strata_kernel_debug_str_366768f8(v_10);
t_16 = __nm_cat(&*(t_14), &*(t_15));
r_20 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_17);
t_19 = __nm_cat(&*(Arc::<str>::from("Setting(")), &*(t_18));
r_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_ArgSource::C5 => {
r_20 = Arc::<str>::from("Principal");
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

pub fn k_strata_kernel_debug_types_ArithOp_64a306ef(mut a0: Tstrata_types_ArithOp) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ArithOp::C0 => {
r_0 = Arc::<str>::from("Add");
}
__nm_Tstrata_types_ArithOp::C1 => {
r_0 = Arc::<str>::from("Sub");
}
__nm_Tstrata_types_ArithOp::C2 => {
r_0 = Arc::<str>::from("Mul");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_AutomationDef_9b1b539e(mut a0: Tstrata_types_AutomationDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_14: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<str>>);
let mut t_23: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_AutomationStepDef| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<str>>);
let mut t_24: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>>);
let mut t_29: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<str>>);
let mut t_34: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>>);
let mut t_39: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_AutomationState| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<str>>);
let mut t_44: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("AutomationDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_WorkflowId_c309540a(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", label: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", run_as: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_types_RunAs_eba3ea09(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", run_key: ")));
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_debug_option_1f5f57a2_u(t_13, t_14);
t_16 = __nm_cat(&*(t_12), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(", start: ")));
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_debug_types_StepName_73f1fc0d(t_18);
t_20 = __nm_cat(&*(t_17), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(", steps: ")));
t_22 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<str> { k_strata_kernel_debug_types_StepName_73f1fc0d(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<str>>) };
t_23 = { (Arc::new(move |_a0: Tstrata_types_AutomationStepDef| -> Arc<str> { k_strata_kernel_debug_types_AutomationStep_0105f041(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Arc<str>>) };
t_24 = a0.f_5.clone();
t_25 = k_strata_kernel_debug_map_2c32c180_u(t_22, t_23, t_24);
t_26 = __nm_cat(&*(t_21), &*(t_25));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(", defined_by: ")));
t_28 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<str> { k_strata_kernel_debug_types_PrincipalId_14653677(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>>) };
t_29 = a0.f_6.clone();
t_30 = k_strata_kernel_debug_option_0a0063dc_u(t_28, t_29);
t_31 = __nm_cat(&*(t_27), &*(t_30));
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(", defined_at: ")));
t_33 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<str> { k_strata_kernel_debug_types_Timestamp_b0cd8496(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<str>>) };
t_34 = a0.f_7.clone();
t_35 = k_strata_kernel_debug_option_44252ed0_u(t_33, t_34);
t_36 = __nm_cat(&*(t_32), &*(t_35));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(", suspended_for: ")));
t_38 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<str> { k_strata_kernel_debug_types_RoleId_b47b78db(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>>) };
t_39 = a0.f_8.clone();
t_40 = k_strata_kernel_debug_option_31a740ac_u(t_38, t_39);
t_41 = __nm_cat(&*(t_37), &*(t_40));
t_42 = __nm_cat(&*(t_41), &*(Arc::<str>::from(", state: ")));
t_43 = { (Arc::new(move |_a0: Tstrata_types_AutomationState| -> Arc<str> { k_strata_kernel_debug_types_AutomationStat_986550a0(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationState) -> Arc<str>>) };
t_44 = a0.f_9.clone();
t_45 = k_strata_kernel_debug_option_a184bfe8_u(t_43, t_44);
t_46 = __nm_cat(&*(t_42), &*(t_45));
return __nm_cat(&*(t_46), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_AutomationStat_986550a0(mut a0: Tstrata_types_AutomationState) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationState::C0 => {
r_0 = Arc::<str>::from("Draft");
}
__nm_Tstrata_types_AutomationState::C1 => {
r_0 = Arc::<str>::from("Active");
}
__nm_Tstrata_types_AutomationState::C2 => {
r_0 = Arc::<str>::from("Suspended");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_AutomationStep_0105f041(mut a0: Tstrata_types_AutomationStepDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<str>>);
let mut t_6: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_StepRetry| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<str>>);
let mut t_11: Tstd_Option_8bec8ae4 = Tstd_Option_8bec8ae4::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_DurationMs| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<str>>);
let mut t_16: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<str>>);
let mut t_21: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("AutomationStepDef { ")), &*(Arc::<str>::from("action: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_AutomationStep_928e3bac(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", next: ")));
t_5 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<str> { k_strata_kernel_debug_types_StepName_73f1fc0d(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<str>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_debug_option_d29c8328_u(t_5, t_6);
t_8 = __nm_cat(&*(t_4), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", retry: ")));
t_10 = { (Arc::new(move |_a0: Tstrata_types_StepRetry| -> Arc<str> { k_strata_kernel_debug_types_StepRetry_10d9ee44(_a0) }) as Arc<dyn Fn(Tstrata_types_StepRetry) -> Arc<str>>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_debug_option_61f0970e_u(t_10, t_11);
t_13 = __nm_cat(&*(t_9), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(", timeout: ")));
t_15 = { (Arc::new(move |_a0: Tstrata_types_DurationMs| -> Arc<str> { k_strata_kernel_debug_types_DurationMs_56ca2c2d(_a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<str>>) };
t_16 = a0.f_3.clone();
t_17 = k_strata_kernel_debug_option_92a326a6_u(t_15, t_16);
t_18 = __nm_cat(&*(t_14), &*(t_17));
t_19 = __nm_cat(&*(t_18), &*(Arc::<str>::from(", compensate: ")));
t_20 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<str> { k_strata_kernel_debug_types_StepName_73f1fc0d(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<str>>) };
t_21 = a0.f_4.clone();
t_22 = k_strata_kernel_debug_option_d29c8328_u(t_20, t_21);
t_23 = __nm_cat(&*(t_19), &*(t_22));
return __nm_cat(&*(t_23), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_AutomationStep_928e3bac(mut a0: Tstrata_types_AutomationStep) -> Arc<str> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_12: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_21: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Arc<str> = Arc::<str>::from("");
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
let mut v_48: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_49: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_50: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_51: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_52: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<str>>);
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut v_72: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_73: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_74: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_75: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<str>>);
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut v_91: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_92: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_93: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_94: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_95: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_96: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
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
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<dyn Fn(Tstrata_types_SendRecipient) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_SendRecipient| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SendRecipient) -> Arc<str>>);
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<dyn Fn(Tstrata_types_SendReference) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_SendReference| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SendReference) -> Arc<str>>);
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut v_122: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_123: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_129: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut v_132: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_141: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_142: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_143: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_144: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<str>>);
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut v_162: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_163: u32 = 0u32;
let mut v_164: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut v_174: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_175: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_176: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_177: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut v_190: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_191: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_197: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut r_200: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = __nm_cat(&*(Arc::<str>::from("CreateRecord { ")), &*(Arc::<str>::from("object: ")));
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(&*(t_2), &*(t_3));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(", fields: ")));
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_8 = k_strata_kernel_debug_map_dd8188b6_u(t_6, t_7, v_1);
t_9 = __nm_cat(&*(t_5), &*(t_8));
r_200 = __nm_cat(&*(t_9), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
t_13 = __nm_cat(&*(Arc::<str>::from("UpdateRecord { ")), &*(Arc::<str>::from("object: ")));
t_14 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_10);
t_15 = __nm_cat(&*(t_13), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(", record: ")));
t_17 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_11);
t_18 = __nm_cat(&*(t_16), &*(t_17));
t_19 = __nm_cat(&*(t_18), &*(Arc::<str>::from(", fields: ")));
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_21 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_22 = k_strata_kernel_debug_map_dd8188b6_u(t_20, t_21, v_12);
t_23 = __nm_cat(&*(t_19), &*(t_22));
r_200 = __nm_cat(&*(t_23), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = __nm_cat(&*(Arc::<str>::from("DeleteRecord { ")), &*(Arc::<str>::from("object: ")));
t_27 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_24);
t_28 = __nm_cat(&*(t_26), &*(t_27));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(", record: ")));
t_30 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_25);
t_31 = __nm_cat(&*(t_29), &*(t_30));
r_200 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
t_36 = __nm_cat(&*(Arc::<str>::from("PostLedger { ")), &*(Arc::<str>::from("owner: ")));
t_37 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_32);
t_38 = __nm_cat(&*(t_36), &*(t_37));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(", unit: ")));
t_40 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_33);
t_41 = __nm_cat(&*(t_39), &*(t_40));
t_42 = __nm_cat(&*(t_41), &*(Arc::<str>::from(", amount: ")));
t_43 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_34);
t_44 = __nm_cat(&*(t_42), &*(t_43));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(", reason: ")));
t_46 = k_strata_kernel_debug_str_366768f8(v_35);
t_47 = __nm_cat(&*(t_45), &*(t_46));
r_200 = __nm_cat(&*(t_47), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
v_50 = __f2.clone();
v_51 = __f3.clone();
v_52 = __f4.clone();
t_53 = __nm_cat(&*(Arc::<str>::from("SendMail { ")), &*(Arc::<str>::from("template: ")));
t_54 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_48);
t_55 = __nm_cat(&*(t_53), &*(t_54));
t_56 = __nm_cat(&*(t_55), &*(Arc::<str>::from(", to: ")));
t_57 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_58 = k_strata_kernel_debug_option_1f5f57a2_u(t_57, v_49);
t_59 = __nm_cat(&*(t_56), &*(t_58));
t_60 = __nm_cat(&*(t_59), &*(Arc::<str>::from(", address: ")));
t_61 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_62 = k_strata_kernel_debug_option_1f5f57a2_u(t_61, v_50);
t_63 = __nm_cat(&*(t_60), &*(t_62));
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(", segment: ")));
t_65 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<str> { k_strata_kernel_debug_types_SegmentId_1f999f9a(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<str>>) };
t_66 = k_strata_kernel_debug_option_0f63f1bc_u(t_65, v_51);
t_67 = __nm_cat(&*(t_64), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(", category: ")));
t_69 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_70 = k_strata_kernel_debug_option_efd61121_u(t_69, v_52);
t_71 = __nm_cat(&*(t_68), &*(t_70));
r_200 = __nm_cat(&*(t_71), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
v_75 = __f3.clone();
t_76 = __nm_cat(&*(Arc::<str>::from("CreateNotice { ")), &*(Arc::<str>::from("template: ")));
t_77 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_72);
t_78 = __nm_cat(&*(t_76), &*(t_77));
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(", to: ")));
t_80 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_81 = k_strata_kernel_debug_option_1f5f57a2_u(t_80, v_73);
t_82 = __nm_cat(&*(t_79), &*(t_81));
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(", segment: ")));
t_84 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<str> { k_strata_kernel_debug_types_SegmentId_1f999f9a(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<str>>) };
t_85 = k_strata_kernel_debug_option_0f63f1bc_u(t_84, v_74);
t_86 = __nm_cat(&*(t_83), &*(t_85));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(", record: ")));
t_88 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_89 = k_strata_kernel_debug_option_1f5f57a2_u(t_88, v_75);
t_90 = __nm_cat(&*(t_87), &*(t_89));
r_200 = __nm_cat(&*(t_90), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_91 = __f0.clone();
v_92 = __f1.clone();
v_93 = __f2.clone();
v_94 = __f3.clone();
v_95 = __f4.clone();
v_96 = __f5.clone();
v_97 = __f6.clone();
t_98 = __nm_cat(&*(Arc::<str>::from("SendDigest { ")), &*(Arc::<str>::from("category: ")));
t_99 = k_strata_kernel_debug_types_MessageCategor_2013e328(v_91);
t_100 = __nm_cat(&*(t_98), &*(t_99));
t_101 = __nm_cat(&*(t_100), &*(Arc::<str>::from(", template: ")));
t_102 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_92);
t_103 = __nm_cat(&*(t_101), &*(t_102));
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(", since: ")));
t_105 = k_strata_kernel_debug_types_Timestamp_b0cd8496(v_93);
t_106 = __nm_cat(&*(t_104), &*(t_105));
t_107 = __nm_cat(&*(t_106), &*(Arc::<str>::from(", until: ")));
t_108 = k_strata_kernel_debug_types_Timestamp_b0cd8496(v_94);
t_109 = __nm_cat(&*(t_107), &*(t_108));
t_110 = __nm_cat(&*(t_109), &*(Arc::<str>::from(", recipient: ")));
t_111 = { (Arc::new(move |_a0: Tstrata_types_SendRecipient| -> Arc<str> { k_strata_kernel_debug_types_SendRecipient_334b777a(_a0) }) as Arc<dyn Fn(Tstrata_types_SendRecipient) -> Arc<str>>) };
t_112 = k_strata_kernel_debug_option_36f795ea_u(t_111, v_95);
t_113 = __nm_cat(&*(t_110), &*(t_112));
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(", reference: ")));
t_115 = { (Arc::new(move |_a0: Tstrata_types_SendReference| -> Arc<str> { k_strata_kernel_debug_types_SendReference_b39c75a5(_a0) }) as Arc<dyn Fn(Tstrata_types_SendReference) -> Arc<str>>) };
t_116 = k_strata_kernel_debug_option_afd5c027_u(t_115, v_96);
t_117 = __nm_cat(&*(t_114), &*(t_116));
t_118 = __nm_cat(&*(t_117), &*(Arc::<str>::from(", idempotency_key: ")));
t_119 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_120 = k_strata_kernel_debug_option_efd61121_u(t_119, v_97);
t_121 = __nm_cat(&*(t_118), &*(t_120));
r_200 = __nm_cat(&*(t_121), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
t_124 = __nm_cat(&*(Arc::<str>::from("CallWebhook { ")), &*(Arc::<str>::from("subscription: ")));
t_125 = k_strata_kernel_debug_types_Identifier_a52a04a1(v_122);
t_126 = __nm_cat(&*(t_124), &*(t_125));
t_127 = __nm_cat(&*(t_126), &*(Arc::<str>::from(", body: ")));
t_128 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_129 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_130 = k_strata_kernel_debug_map_67010ebf_u(t_128, t_129, v_123);
t_131 = __nm_cat(&*(t_127), &*(t_130));
r_200 = __nm_cat(&*(t_131), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_132 = __f0.clone();
t_133 = __nm_cat(&*(Arc::<str>::from("WaitFor { ")), &*(Arc::<str>::from("duration: ")));
t_134 = k_strata_kernel_debug_types_DurationMs_56ca2c2d(v_132);
t_135 = __nm_cat(&*(t_133), &*(t_134));
r_200 = __nm_cat(&*(t_135), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_136 = __f0.clone();
t_137 = __nm_cat(&*(Arc::<str>::from("WaitUntil { ")), &*(Arc::<str>::from("at: ")));
t_138 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_136);
t_139 = __nm_cat(&*(t_137), &*(t_138));
r_200 = __nm_cat(&*(t_139), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_140 = __f0.clone();
v_141 = __f1.clone();
v_142 = __f2.clone();
v_143 = __f3.clone();
v_144 = __f4.clone();
t_145 = __nm_cat(&*(Arc::<str>::from("Branch { ")), &*(Arc::<str>::from("condition: ")));
t_146 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_140);
t_147 = __nm_cat(&*(t_145), &*(t_146));
t_148 = __nm_cat(&*(t_147), &*(Arc::<str>::from(", object: ")));
t_149 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<str> { k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<str>>) };
t_150 = k_strata_kernel_debug_option_1c5cd39e_u(t_149, v_141);
t_151 = __nm_cat(&*(t_148), &*(t_150));
t_152 = __nm_cat(&*(t_151), &*(Arc::<str>::from(", record: ")));
t_153 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_154 = k_strata_kernel_debug_option_1f5f57a2_u(t_153, v_142);
t_155 = __nm_cat(&*(t_152), &*(t_154));
t_156 = __nm_cat(&*(t_155), &*(Arc::<str>::from(", then: ")));
t_157 = k_strata_kernel_debug_types_StepName_73f1fc0d(v_143);
t_158 = __nm_cat(&*(t_156), &*(t_157));
t_159 = __nm_cat(&*(t_158), &*(Arc::<str>::from(", r#else: ")));
t_160 = k_strata_kernel_debug_types_StepName_73f1fc0d(v_144);
t_161 = __nm_cat(&*(t_159), &*(t_160));
r_200 = __nm_cat(&*(t_161), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_162 = __f0.clone();
v_163 = __f1.clone();
v_164 = __f2.clone();
t_165 = __nm_cat(&*(Arc::<str>::from("FanOut { ")), &*(Arc::<str>::from("segment: ")));
t_166 = k_strata_kernel_debug_types_SegmentId_1f999f9a(v_162);
t_167 = __nm_cat(&*(t_165), &*(t_166));
t_168 = __nm_cat(&*(t_167), &*(Arc::<str>::from(", batch: ")));
t_169 = k_strata_kernel_debug_u32_b59a57a5(v_163);
t_170 = __nm_cat(&*(t_168), &*(t_169));
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(", each: ")));
t_172 = k_strata_kernel_debug_types_StepName_73f1fc0d(v_164);
t_173 = __nm_cat(&*(t_171), &*(t_172));
r_200 = __nm_cat(&*(t_173), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_174 = __f0.clone();
v_175 = __f1.clone();
v_176 = __f2.clone();
v_177 = __f3.clone();
t_178 = __nm_cat(&*(Arc::<str>::from("RequestApproval { ")), &*(Arc::<str>::from("policy: ")));
t_179 = k_strata_kernel_debug_types_PolicyId_e7b0ab9a(v_174);
t_180 = __nm_cat(&*(t_178), &*(t_179));
t_181 = __nm_cat(&*(t_180), &*(Arc::<str>::from(", timeout: ")));
t_182 = k_strata_kernel_debug_types_DurationMs_56ca2c2d(v_175);
t_183 = __nm_cat(&*(t_181), &*(t_182));
t_184 = __nm_cat(&*(t_183), &*(Arc::<str>::from(", approved: ")));
t_185 = k_strata_kernel_debug_types_StepName_73f1fc0d(v_176);
t_186 = __nm_cat(&*(t_184), &*(t_185));
t_187 = __nm_cat(&*(t_186), &*(Arc::<str>::from(", refused: ")));
t_188 = k_strata_kernel_debug_types_StepName_73f1fc0d(v_177);
t_189 = __nm_cat(&*(t_187), &*(t_188));
r_200 = __nm_cat(&*(t_189), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_200 = Arc::<str>::from("End");
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_190 = __f0.clone();
v_191 = __f1.clone();
t_192 = __nm_cat(&*(Arc::<str>::from("InvokeOperation { ")), &*(Arc::<str>::from("operation: ")));
t_193 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(v_190);
t_194 = __nm_cat(&*(t_192), &*(t_193));
t_195 = __nm_cat(&*(t_194), &*(Arc::<str>::from(", inputs: ")));
t_196 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_197 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_198 = k_strata_kernel_debug_map_67010ebf_u(t_196, t_197, v_191);
t_199 = __nm_cat(&*(t_195), &*(t_198));
r_200 = __nm_cat(&*(t_199), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_200;
}

pub fn k_strata_kernel_debug_types_BranchTest_e9c46891(mut a0: Tstrata_types_BranchTest) -> Arc<str> {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("Found { ")), &*(Arc::<str>::from("binding: ")));
t_2 = k_strata_kernel_debug_str_366768f8(v_0);
t_3 = __nm_cat(&*(t_1), &*(t_2));
r_8 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
v_4 = __f0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("Condition { ")), &*(Arc::<str>::from("expr: ")));
t_6 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_4);
t_7 = __nm_cat(&*(t_5), &*(t_6));
r_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_debug_types_CmpOp_6ec3df7b(mut a0: Tstrata_types_CmpOp) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = Arc::<str>::from("Eq");
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = Arc::<str>::from("Ne");
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = Arc::<str>::from("Lt");
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = Arc::<str>::from("Le");
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = Arc::<str>::from("Gt");
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = Arc::<str>::from("Ge");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5(mut a0: Tstrata_types_ConstraintDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("ConstraintDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", expr: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_Expr_8b7b0c49(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", message: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
return __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_ConstraintId_c5fe2f13(mut a0: Tstrata_types_ConstraintId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("ConstraintId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_DataSubject_4d093631(mut a0: Tstrata_types_DataSubject) -> Arc<str> {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut r_4: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_4 = Arc::<str>::from("Creator");
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("Field { ")), &*(Arc::<str>::from("field: ")));
t_2 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_0);
t_3 = __nm_cat(&*(t_1), &*(t_2));
r_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_debug_types_DurationMs_56ca2c2d(mut a0: Tstrata_types_DurationMs) -> Arc<str> {
let mut t_0: u64 = 0u64;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_u64_e56c4624(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("DurationMs(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_DurationUnit_5e5b9053(mut a0: Tstrata_types_DurationUnit) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_DurationUnit::C0 => {
r_0 = Arc::<str>::from("Days");
}
__nm_Tstrata_types_DurationUnit::C1 => {
r_0 = Arc::<str>::from("Hours");
}
__nm_Tstrata_types_DurationUnit::C2 => {
r_0 = Arc::<str>::from("Minutes");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_EmailAddress_6feb5f07(mut a0: Tstrata_types_EmailAddress) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("EmailAddress(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d(mut a0: Tstrata_types_EntityKind) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_EntityKind::C0 => {
r_0 = Arc::<str>::from("Object");
}
__nm_Tstrata_types_EntityKind::C1 => {
r_0 = Arc::<str>::from("Role");
}
__nm_Tstrata_types_EntityKind::C2 => {
r_0 = Arc::<str>::from("Capability");
}
__nm_Tstrata_types_EntityKind::C3 => {
r_0 = Arc::<str>::from("Policy");
}
__nm_Tstrata_types_EntityKind::C4 => {
r_0 = Arc::<str>::from("Workflow");
}
__nm_Tstrata_types_EntityKind::C5 => {
r_0 = Arc::<str>::from("Query");
}
__nm_Tstrata_types_EntityKind::C6 => {
r_0 = Arc::<str>::from("View");
}
__nm_Tstrata_types_EntityKind::C7 => {
r_0 = Arc::<str>::from("Segment");
}
__nm_Tstrata_types_EntityKind::C8 => {
r_0 = Arc::<str>::from("Setting");
}
__nm_Tstrata_types_EntityKind::C9 => {
r_0 = Arc::<str>::from("LedgerUnit");
}
__nm_Tstrata_types_EntityKind::C10 => {
r_0 = Arc::<str>::from("LedgerPool");
}
__nm_Tstrata_types_EntityKind::C11 => {
r_0 = Arc::<str>::from("LedgerLimit");
}
__nm_Tstrata_types_EntityKind::C12 => {
r_0 = Arc::<str>::from("MailTemplate");
}
__nm_Tstrata_types_EntityKind::C13 => {
r_0 = Arc::<str>::from("NoticeTemplate");
}
__nm_Tstrata_types_EntityKind::C14 => {
r_0 = Arc::<str>::from("Token");
}
__nm_Tstrata_types_EntityKind::C15 => {
r_0 = Arc::<str>::from("Trigger");
}
__nm_Tstrata_types_EntityKind::C16 => {
r_0 = Arc::<str>::from("Automation");
}
__nm_Tstrata_types_EntityKind::C17 => {
r_0 = Arc::<str>::from("Operation");
}
__nm_Tstrata_types_EntityKind::C18 => {
r_0 = Arc::<str>::from("UiElement");
}
__nm_Tstrata_types_EntityKind::C19 => {
r_0 = Arc::<str>::from("HoldRule");
}
__nm_Tstrata_types_EntityKind::C20 => {
r_0 = Arc::<str>::from("Separation");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8(mut a0: Tstrata_types_ErrorKind) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ErrorKind::C0 => {
r_0 = Arc::<str>::from("TenantMismatch");
}
__nm_Tstrata_types_ErrorKind::C1 => {
r_0 = Arc::<str>::from("TenantExists");
}
__nm_Tstrata_types_ErrorKind::C2 => {
r_0 = Arc::<str>::from("TenantNotFound");
}
__nm_Tstrata_types_ErrorKind::C3 => {
r_0 = Arc::<str>::from("Unauthorized");
}
__nm_Tstrata_types_ErrorKind::C4 => {
r_0 = Arc::<str>::from("UnknownObject");
}
__nm_Tstrata_types_ErrorKind::C5 => {
r_0 = Arc::<str>::from("UnknownField");
}
__nm_Tstrata_types_ErrorKind::C6 => {
r_0 = Arc::<str>::from("UnknownRecord");
}
__nm_Tstrata_types_ErrorKind::C7 => {
r_0 = Arc::<str>::from("UnknownRole");
}
__nm_Tstrata_types_ErrorKind::C8 => {
r_0 = Arc::<str>::from("UnknownQuery");
}
__nm_Tstrata_types_ErrorKind::C9 => {
r_0 = Arc::<str>::from("TypeMismatch");
}
__nm_Tstrata_types_ErrorKind::C10 => {
r_0 = Arc::<str>::from("MissingRequired");
}
__nm_Tstrata_types_ErrorKind::C11 => {
r_0 = Arc::<str>::from("ConstraintViolated");
}
__nm_Tstrata_types_ErrorKind::C12 => {
r_0 = Arc::<str>::from("UniqueViolated");
}
__nm_Tstrata_types_ErrorKind::C13 => {
r_0 = Arc::<str>::from("DanglingReference");
}
__nm_Tstrata_types_ErrorKind::C14 => {
r_0 = Arc::<str>::from("StillReferenced");
}
__nm_Tstrata_types_ErrorKind::C15 => {
r_0 = Arc::<str>::from("WorkflowViolation");
}
__nm_Tstrata_types_ErrorKind::C16 => {
r_0 = Arc::<str>::from("VersionConflict");
}
__nm_Tstrata_types_ErrorKind::C17 => {
r_0 = Arc::<str>::from("SchemaConflict");
}
__nm_Tstrata_types_ErrorKind::C18 => {
r_0 = Arc::<str>::from("InvalidSchema");
}
__nm_Tstrata_types_ErrorKind::C19 => {
r_0 = Arc::<str>::from("MigrationRejected");
}
__nm_Tstrata_types_ErrorKind::C20 => {
r_0 = Arc::<str>::from("InsufficientState");
}
__nm_Tstrata_types_ErrorKind::C21 => {
r_0 = Arc::<str>::from("Evaluation");
}
__nm_Tstrata_types_ErrorKind::C22 => {
r_0 = Arc::<str>::from("InvalidIntent");
}
__nm_Tstrata_types_ErrorKind::C23 => {
r_0 = Arc::<str>::from("LimitExceeded");
}
__nm_Tstrata_types_ErrorKind::C24 => {
r_0 = Arc::<str>::from("IdempotencyMismatch");
}
__nm_Tstrata_types_ErrorKind::C25 => {
r_0 = Arc::<str>::from("SelfAction");
}
__nm_Tstrata_types_ErrorKind::C26 => {
r_0 = Arc::<str>::from("LastOwner");
}
__nm_Tstrata_types_ErrorKind::C27 => {
r_0 = Arc::<str>::from("ConflictingRoles");
}
__nm_Tstrata_types_ErrorKind::C28 => {
r_0 = Arc::<str>::from("ScopeUnknownField");
}
__nm_Tstrata_types_ErrorKind::C29 => {
r_0 = Arc::<str>::from("ViewReadOnly");
}
__nm_Tstrata_types_ErrorKind::C30 => {
r_0 = Arc::<str>::from("AudienceNotPermitted");
}
__nm_Tstrata_types_ErrorKind::C31 => {
r_0 = Arc::<str>::from("ApproverPermission");
}
__nm_Tstrata_types_ErrorKind::C32 => {
r_0 = Arc::<str>::from("HoldExpired");
}
__nm_Tstrata_types_ErrorKind::C33 => {
r_0 = Arc::<str>::from("StaleHold");
}
__nm_Tstrata_types_ErrorKind::C34 => {
r_0 = Arc::<str>::from("AgentCeilingDenies");
}
__nm_Tstrata_types_ErrorKind::C35 => {
r_0 = Arc::<str>::from("AgentDenied");
}
__nm_Tstrata_types_ErrorKind::C36 => {
r_0 = Arc::<str>::from("AgentAdminPower");
}
__nm_Tstrata_types_ErrorKind::C37 => {
r_0 = Arc::<str>::from("AppendOnly");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_EventKind_ddddf822(mut a0: Tstrata_types_EventKind) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("EventKind(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49(mut a0: Tstrata_types_Expr) -> Arc<str> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut v_34: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_35: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut v_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut v_114: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut v_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut v_132: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_133: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut v_139: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut v_146: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut r_149: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_debug_types_Value_e585e563(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Lit(")), &*(t_1));
r_149 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
t_5 = k_strata_kernel_debug_types_Scope_973fbf08(v_3);
t_6 = __nm_cat(&*(Arc::<str>::from("Var(")), &*(t_5));
t_7 = __nm_cat(&*(t_6), &*(Arc::<str>::from(", ")));
t_8 = k_strata_kernel_debug_str_366768f8(v_4);
t_9 = __nm_cat(&*(t_7), &*(t_8));
r_149 = __nm_cat(&*(t_9), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
t_13 = k_strata_kernel_debug_types_Scope_973fbf08(v_10);
t_14 = __nm_cat(&*(Arc::<str>::from("Through(")), &*(t_13));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(", ")));
t_16 = k_strata_kernel_debug_str_366768f8(v_11);
t_17 = __nm_cat(&*(t_15), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", ")));
t_19 = k_strata_kernel_debug_str_366768f8(v_12);
t_20 = __nm_cat(&*(t_18), &*(t_19));
r_149 = __nm_cat(&*(t_20), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_21 = __f0.clone();
t_22 = k_strata_kernel_debug_str_366768f8(v_21);
t_23 = __nm_cat(&*(Arc::<str>::from("Param(")), &*(t_22));
r_149 = __nm_cat(&*(t_23), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C4 => {
r_149 = Arc::<str>::from("Now");
}
__nm_Tstrata_types_Expr::C5 => {
r_149 = Arc::<str>::from("Principal");
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_24 = __f0.clone();
t_25 = k_strata_kernel_debug_types_RoleId_b47b78db(v_24);
t_26 = __nm_cat(&*(Arc::<str>::from("HasRole(")), &*(t_25));
r_149 = __nm_cat(&*(t_26), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_27 = __f0.clone();
t_28 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_27);
t_29 = __nm_cat(&*(Arc::<str>::from("Not(")), &*(t_28));
r_149 = __nm_cat(&*(t_29), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_32 = k_strata_kernel_debug_array_4d3acff7_u(t_31, v_30);
t_33 = __nm_cat(&*(Arc::<str>::from("And(")), &*(t_32));
r_149 = __nm_cat(&*(t_33), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_34 = __f0.clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_36 = k_strata_kernel_debug_array_4d3acff7_u(t_35, v_34);
t_37 = __nm_cat(&*(Arc::<str>::from("Or(")), &*(t_36));
r_149 = __nm_cat(&*(t_37), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
t_41 = k_strata_kernel_debug_types_CmpOp_6ec3df7b(v_38);
t_42 = __nm_cat(&*(Arc::<str>::from("Cmp(")), &*(t_41));
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(", ")));
t_44 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_39);
t_45 = __nm_cat(&*(t_43), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(", ")));
t_47 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_40);
t_48 = __nm_cat(&*(t_46), &*(t_47));
r_149 = __nm_cat(&*(t_48), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
t_51 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_49);
t_52 = __nm_cat(&*(Arc::<str>::from("In(")), &*(t_51));
t_53 = __nm_cat(&*(t_52), &*(Arc::<str>::from(", ")));
t_54 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_50);
t_55 = __nm_cat(&*(t_53), &*(t_54));
r_149 = __nm_cat(&*(t_55), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_56 = __f0.clone();
t_57 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_56);
t_58 = __nm_cat(&*(Arc::<str>::from("IsNull(")), &*(t_57));
r_149 = __nm_cat(&*(t_58), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_59 = __f0.clone();
t_60 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_59);
t_61 = __nm_cat(&*(Arc::<str>::from("Len(")), &*(t_60));
r_149 = __nm_cat(&*(t_61), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_62 = __f0.clone();
t_63 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_62);
t_64 = __nm_cat(&*(Arc::<str>::from("Lower(")), &*(t_63));
r_149 = __nm_cat(&*(t_64), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
t_67 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_65);
t_68 = __nm_cat(&*(Arc::<str>::from("Contains(")), &*(t_67));
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(", ")));
t_70 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_66);
t_71 = __nm_cat(&*(t_69), &*(t_70));
r_149 = __nm_cat(&*(t_71), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
t_74 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_72);
t_75 = __nm_cat(&*(Arc::<str>::from("StartsWith(")), &*(t_74));
t_76 = __nm_cat(&*(t_75), &*(Arc::<str>::from(", ")));
t_77 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_73);
t_78 = __nm_cat(&*(t_76), &*(t_77));
r_149 = __nm_cat(&*(t_78), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_79 = __f0.clone();
t_80 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_79);
t_81 = __nm_cat(&*(Arc::<str>::from("IsSlug(")), &*(t_80));
r_149 = __nm_cat(&*(t_81), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_82 = __f0.clone();
t_83 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_82);
t_84 = __nm_cat(&*(Arc::<str>::from("Graphemes(")), &*(t_83));
r_149 = __nm_cat(&*(t_84), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_85 = __f0.clone();
t_86 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_85);
t_87 = __nm_cat(&*(Arc::<str>::from("IsEmoji(")), &*(t_86));
r_149 = __nm_cat(&*(t_87), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
v_90 = __f2.clone();
v_91 = __f3.clone();
t_92 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_88);
t_93 = __nm_cat(&*(Arc::<str>::from("AncestorOf(")), &*(t_92));
t_94 = __nm_cat(&*(t_93), &*(Arc::<str>::from(", ")));
t_95 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_89);
t_96 = __nm_cat(&*(t_94), &*(t_95));
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(", ")));
t_98 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_90);
t_99 = __nm_cat(&*(t_97), &*(t_98));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(", ")));
t_101 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_91);
t_102 = __nm_cat(&*(t_100), &*(t_101));
r_149 = __nm_cat(&*(t_102), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
v_105 = __f2.clone();
t_106 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_103);
t_107 = __nm_cat(&*(Arc::<str>::from("If(")), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(", ")));
t_109 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_104);
t_110 = __nm_cat(&*(t_108), &*(t_109));
t_111 = __nm_cat(&*(t_110), &*(Arc::<str>::from(", ")));
t_112 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_105);
t_113 = __nm_cat(&*(t_111), &*(t_112));
r_149 = __nm_cat(&*(t_113), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_114 = __f0.clone();
v_115 = __f1.clone();
v_116 = __f2.clone();
t_117 = k_strata_kernel_debug_types_ArithOp_64a306ef(v_114);
t_118 = __nm_cat(&*(Arc::<str>::from("Arith(")), &*(t_117));
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(", ")));
t_120 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_115);
t_121 = __nm_cat(&*(t_119), &*(t_120));
t_122 = __nm_cat(&*(t_121), &*(Arc::<str>::from(", ")));
t_123 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_116);
t_124 = __nm_cat(&*(t_122), &*(t_123));
r_149 = __nm_cat(&*(t_124), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
t_127 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_125);
t_128 = __nm_cat(&*(Arc::<str>::from("MsBetween(")), &*(t_127));
t_129 = __nm_cat(&*(t_128), &*(Arc::<str>::from(", ")));
t_130 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_126);
t_131 = __nm_cat(&*(t_129), &*(t_130));
r_149 = __nm_cat(&*(t_131), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
t_134 = k_strata_kernel_debug_types_DurationUnit_5e5b9053(v_132);
t_135 = __nm_cat(&*(Arc::<str>::from("Duration(")), &*(t_134));
t_136 = __nm_cat(&*(t_135), &*(Arc::<str>::from(", ")));
t_137 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_133);
t_138 = __nm_cat(&*(t_136), &*(t_137));
r_149 = __nm_cat(&*(t_138), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_139 = __f0.clone();
v_140 = __f1.clone();
t_141 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_139);
t_142 = __nm_cat(&*(Arc::<str>::from("Concat(")), &*(t_141));
t_143 = __nm_cat(&*(t_142), &*(Arc::<str>::from(", ")));
t_144 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_140);
t_145 = __nm_cat(&*(t_143), &*(t_144));
r_149 = __nm_cat(&*(t_145), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_146 = __f0.clone();
t_147 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_146);
t_148 = __nm_cat(&*(Arc::<str>::from("Text(")), &*(t_147));
r_149 = __nm_cat(&*(t_148), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_149;
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6(mut a0: Tstrata_types_FieldDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: u8 = 0u8;
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: u8 = 0u8;
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_22: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_27: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_PersonalDeclaration| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<str>>);
let mut t_32: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Normalisation| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<str>>);
let mut t_37: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_42: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("FieldDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", label: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", ty: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_types_FieldType_1c54dfc2(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", required: ")));
t_13 = a0.f_3.clone();
t_14 = k_strata_kernel_debug_bool_a84b00b3(t_13);
t_15 = __nm_cat(&*(t_12), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(", unique: ")));
t_17 = a0.f_4.clone();
t_18 = k_strata_kernel_debug_bool_a84b00b3(t_17);
t_19 = __nm_cat(&*(t_16), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(", default: ")));
t_21 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_22 = a0.f_5.clone();
t_23 = k_strata_kernel_debug_option_1f5f57a2_u(t_21, t_22);
t_24 = __nm_cat(&*(t_20), &*(t_23));
t_25 = __nm_cat(&*(t_24), &*(Arc::<str>::from(", read: ")));
t_26 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_27 = a0.f_6.clone();
t_28 = k_strata_kernel_debug_option_1f5f57a2_u(t_26, t_27);
t_29 = __nm_cat(&*(t_25), &*(t_28));
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(", personal: ")));
t_31 = { (Arc::new(move |_a0: Tstrata_types_PersonalDeclaration| -> Arc<str> { k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53(_a0) }) as Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<str>>) };
t_32 = a0.f_7.clone();
t_33 = k_strata_kernel_debug_option_4e17a5b7_u(t_31, t_32);
t_34 = __nm_cat(&*(t_30), &*(t_33));
t_35 = __nm_cat(&*(t_34), &*(Arc::<str>::from(", normalise: ")));
t_36 = { (Arc::new(move |_a0: Tstrata_types_Normalisation| -> Arc<str> { k_strata_kernel_debug_types_Normalisation_8c57acdc(_a0) }) as Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<str>>) };
t_37 = a0.f_8.clone();
t_38 = k_strata_kernel_debug_option_ef8088c7_u(t_36, t_37);
t_39 = __nm_cat(&*(t_35), &*(t_38));
t_40 = __nm_cat(&*(t_39), &*(Arc::<str>::from(", computed: ")));
t_41 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_42 = a0.f_9.clone();
t_43 = k_strata_kernel_debug_option_1f5f57a2_u(t_41, t_42);
t_44 = __nm_cat(&*(t_40), &*(t_43));
return __nm_cat(&*(t_44), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_FieldId_bc8f5ef1(mut a0: Tstrata_types_FieldId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("FieldId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2(mut a0: Tstrata_types_FieldType) -> Arc<str> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_12: u64 = 0u64;
let mut v_13: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_RenditionDef| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<str>>);
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_25 = Arc::<str>::from("Str");
}
__nm_Tstrata_types_FieldType::C1 => {
r_25 = Arc::<str>::from("Int");
}
__nm_Tstrata_types_FieldType::C2 => {
r_25 = Arc::<str>::from("Bool");
}
__nm_Tstrata_types_FieldType::C3 => {
r_25 = Arc::<str>::from("Time");
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = __nm_cat(&*(Arc::<str>::from("Ref { ")), &*(Arc::<str>::from("target: ")));
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(&*(t_2), &*(t_3));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(", on_delete: ")));
t_6 = k_strata_kernel_debug_types_OnDelete_9ab17591(v_1);
t_7 = __nm_cat(&*(t_5), &*(t_6));
r_25 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_8 = __f0.clone();
t_9 = k_strata_kernel_debug_types_FieldType_1c54dfc2(v_8);
t_10 = __nm_cat(&*(Arc::<str>::from("List(")), &*(t_9));
r_25 = __nm_cat(&*(t_10), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
t_14 = __nm_cat(&*(Arc::<str>::from("File { ")), &*(Arc::<str>::from("media_types: ")));
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_16 = k_strata_kernel_debug_array_daa2c553_u(t_15, v_11);
t_17 = __nm_cat(&*(t_14), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", max_bytes: ")));
t_19 = k_strata_kernel_debug_u64_e56c4624(v_12);
t_20 = __nm_cat(&*(t_18), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(", renditions: ")));
t_22 = { (Arc::new(move |_a0: Tstrata_types_RenditionDef| -> Arc<str> { k_strata_kernel_debug_types_RenditionDef_53f83bde(_a0) }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<str>>) };
t_23 = k_strata_kernel_debug_array_ce32e12b_u(t_22, v_13);
t_24 = __nm_cat(&*(t_21), &*(t_23));
r_25 = __nm_cat(&*(t_24), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_FieldType::C7 => {
r_25 = Arc::<str>::from("Language");
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_kernel_debug_types_HoldTarget_02a345d1(mut a0: Tstrata_types_HoldTarget) -> Arc<str> {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("Operation { ")), &*(Arc::<str>::from("operation: ")));
t_2 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(v_0);
t_3 = __nm_cat(&*(t_1), &*(t_2));
r_12 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_4 = __f0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("Role { ")), &*(Arc::<str>::from("role: ")));
t_6 = k_strata_kernel_debug_types_RoleId_b47b78db(v_4);
t_7 = __nm_cat(&*(t_5), &*(t_6));
r_12 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_8 = __f0.clone();
t_9 = __nm_cat(&*(Arc::<str>::from("Setting { ")), &*(Arc::<str>::from("setting: ")));
t_10 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_8);
t_11 = __nm_cat(&*(t_9), &*(t_10));
r_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_debug_types_Identifier_a52a04a1(mut a0: Tstrata_types_Identifier) -> Arc<str> {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_types_Uuid_92683a93(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Identifier(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95(mut a0: Tstrata_types_IndexBound) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u8 = 0u8;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("IndexBound { ")), &*(Arc::<str>::from("value: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_Value_e585e563(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", inclusive: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_bool_a84b00b3(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
return __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c(mut a0: Tstrata_types_IndexPosition) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("IndexPosition { ")), &*(Arc::<str>::from("value: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_Value_e585e563(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", id: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_RecordId_9f6053d9(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
return __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(mut a0: Tstrata_types_LedgerAccountId) -> Arc<str> {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_types_Uuid_92683a93(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("LedgerAccountId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449(mut a0: Tstrata_types_LedgerNeed) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_13: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_14: u32 = 0u32;
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<dyn Fn(u64) -> Arc<str>> = (Arc::new(|_p0: u64| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<str>>);
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_26: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_27: Tstrata_types_LedgerOrder = Tstrata_types_LedgerOrder::__nm_zero();
let mut v_28: u32 = 0u32;
let mut v_29: u32 = 0u32;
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
let mut v_45: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut v_49: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut v_53: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_54: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_55: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut v_65: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_66: i64 = 0i64;
let mut v_67: u32 = 0u32;
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut r_77: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("Account { ")), &*(Arc::<str>::from("account: ")));
t_2 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_0);
t_3 = __nm_cat(&*(t_1), &*(t_2));
r_77 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_6 = __nm_cat(&*(Arc::<str>::from("EntryByKey { ")), &*(Arc::<str>::from("account: ")));
t_7 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_4);
t_8 = __nm_cat(&*(t_6), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", key: ")));
t_10 = k_strata_kernel_debug_str_366768f8(v_5);
t_11 = __nm_cat(&*(t_9), &*(t_10));
r_77 = __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("Entries { ")), &*(Arc::<str>::from("account: ")));
t_16 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_12);
t_17 = __nm_cat(&*(t_15), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", after: ")));
t_19 = { (Arc::new(move |_a0: u64| -> Arc<str> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<str>>) };
t_20 = k_strata_kernel_debug_option_c8c442a3_u(t_19, v_13);
t_21 = __nm_cat(&*(t_18), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(", limit: ")));
t_23 = k_strata_kernel_debug_u32_b59a57a5(v_14);
t_24 = __nm_cat(&*(t_22), &*(t_23));
r_77 = __nm_cat(&*(t_24), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
v_28 = __f3.clone();
v_29 = __f4.clone();
t_30 = __nm_cat(&*(Arc::<str>::from("Ranked { ")), &*(Arc::<str>::from("unit: ")));
t_31 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_25);
t_32 = __nm_cat(&*(t_30), &*(t_31));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(", scope: ")));
t_34 = k_strata_kernel_debug_types_LedgerScope_6878dbfc(v_26);
t_35 = __nm_cat(&*(t_33), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(", order: ")));
t_37 = k_strata_kernel_debug_types_LedgerOrder_9d3f7233(v_27);
t_38 = __nm_cat(&*(t_36), &*(t_37));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(", offset: ")));
t_40 = k_strata_kernel_debug_u32_b59a57a5(v_28);
t_41 = __nm_cat(&*(t_39), &*(t_40));
t_42 = __nm_cat(&*(t_41), &*(Arc::<str>::from(", limit: ")));
t_43 = k_strata_kernel_debug_u32_b59a57a5(v_29);
t_44 = __nm_cat(&*(t_42), &*(t_43));
r_77 = __nm_cat(&*(t_44), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
v_45 = __f0.clone();
t_46 = __nm_cat(&*(Arc::<str>::from("UnitUsed { ")), &*(Arc::<str>::from("unit: ")));
t_47 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_45);
t_48 = __nm_cat(&*(t_46), &*(t_47));
r_77 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
v_49 = __f0.clone();
t_50 = __nm_cat(&*(Arc::<str>::from("PoolUsed { ")), &*(Arc::<str>::from("pool: ")));
t_51 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_49);
t_52 = __nm_cat(&*(t_50), &*(t_51));
r_77 = __nm_cat(&*(t_52), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
v_55 = __f2.clone();
t_56 = __nm_cat(&*(Arc::<str>::from("Limit { ")), &*(Arc::<str>::from("owner: ")));
t_57 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5(v_53);
t_58 = __nm_cat(&*(t_56), &*(t_57));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(", unit: ")));
t_60 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_54);
t_61 = __nm_cat(&*(t_59), &*(t_60));
t_62 = __nm_cat(&*(t_61), &*(Arc::<str>::from(", scope: ")));
t_63 = k_strata_kernel_debug_types_LedgerScope_6878dbfc(v_55);
t_64 = __nm_cat(&*(t_62), &*(t_63));
r_77 = __nm_cat(&*(t_64), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerNeed::C7 => {
r_77 = Arc::<str>::from("Limits");
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
v_67 = __f2.clone();
t_68 = __nm_cat(&*(Arc::<str>::from("Expiring { ")), &*(Arc::<str>::from("unit: ")));
t_69 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_65);
t_70 = __nm_cat(&*(t_68), &*(t_69));
t_71 = __nm_cat(&*(t_70), &*(Arc::<str>::from(", cutoff: ")));
t_72 = k_strata_kernel_debug_i64_83d260ae(v_66);
t_73 = __nm_cat(&*(t_71), &*(t_72));
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(", limit: ")));
t_75 = k_strata_kernel_debug_u32_b59a57a5(v_67);
t_76 = __nm_cat(&*(t_74), &*(t_75));
r_77 = __nm_cat(&*(t_76), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_77;
}

pub fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233(mut a0: Tstrata_types_LedgerOrder) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOrder::C0 => {
r_0 = Arc::<str>::from("GreatestFirst");
}
__nm_Tstrata_types_LedgerOrder::C1 => {
r_0 = Arc::<str>::from("LeastFirst");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5(mut a0: Tstrata_types_LedgerOwner) -> Arc<str> {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("Principal { ")), &*(Arc::<str>::from("principal: ")));
t_2 = k_strata_kernel_debug_types_PrincipalId_14653677(v_0);
t_3 = __nm_cat(&*(t_1), &*(t_2));
r_8 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_4 = __f0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("Pool { ")), &*(Arc::<str>::from("pool: ")));
t_6 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_4);
t_7 = __nm_cat(&*(t_5), &*(t_6));
r_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_debug_types_LedgerPoolName_ec402583(mut a0: Tstrata_types_LedgerPoolName) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("LedgerPoolName(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_LedgerScope_6878dbfc(mut a0: Tstrata_types_LedgerScope) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("LedgerScope(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_LedgerUnit_b74d946b(mut a0: Tstrata_types_LedgerUnit) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("LedgerUnit(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_MessageCategor_2013e328(mut a0: Tstrata_types_MessageCategoryId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("MessageCategoryId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_Normalisation_8c57acdc(mut a0: Tstrata_types_Normalisation) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Normalisation::C0 => {
r_0 = Arc::<str>::from("Nfc");
}
__nm_Tstrata_types_Normalisation::C1 => {
r_0 = Arc::<str>::from("Emoji");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_ObjectAction_3356fb4e(mut a0: Tstrata_types_ObjectAction) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ObjectAction::C0 => {
r_0 = Arc::<str>::from("Read");
}
__nm_Tstrata_types_ObjectAction::C1 => {
r_0 = Arc::<str>::from("Create");
}
__nm_Tstrata_types_ObjectAction::C2 => {
r_0 = Arc::<str>::from("Update");
}
__nm_Tstrata_types_ObjectAction::C3 => {
r_0 = Arc::<str>::from("Delete");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(mut a0: Tstrata_types_ObjectTypeId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("ObjectTypeId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_OnDelete_9ab17591(mut a0: Tstrata_types_OnDelete) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_OnDelete::C0 => {
r_0 = Arc::<str>::from("Restrict");
}
__nm_Tstrata_types_OnDelete::C1 => {
r_0 = Arc::<str>::from("SetNull");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_OperationSetti_36ca4ed5(mut a0: Tstrata_types_OperationSettingLevel) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_0 = Arc::<str>::from("Person");
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_0 = Arc::<str>::from("Tenant");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_OrderKey_76686142(mut a0: Tstrata_types_OrderKey) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u8 = 0u8;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("OrderKey { ")), &*(Arc::<str>::from("field: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", descending: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_bool_a84b00b3(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
return __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_Permission_7aeed0f0(mut a0: Tstrata_types_Permission) -> Arc<str> {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstd_Set_ce3f58bf = Tstd_Set_ce3f58bf::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_ObjectAction| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<str>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Permission::C0(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Capability(")), &*(t_1));
r_12 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Permission::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("Object { ")), &*(Arc::<str>::from("object: ")));
t_6 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_3);
t_7 = __nm_cat(&*(t_5), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", actions: ")));
t_9 = { (Arc::new(move |_a0: Tstrata_types_ObjectAction| -> Arc<str> { k_strata_kernel_debug_types_ObjectAction_3356fb4e(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<str>>) };
t_10 = k_strata_kernel_debug_set_75d164ee_u(t_9, v_4);
t_11 = __nm_cat(&*(t_8), &*(t_10));
r_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53(mut a0: Tstrata_types_PersonalDeclaration) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_PersonalKind = Tstrata_types_PersonalKind::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u8 = 0u8;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("PersonalDeclaration { ")), &*(Arc::<str>::from("kind: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_PersonalKind_82553ce9(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", subject: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_DataSubject_4d093631(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", searchable: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_bool_a84b00b3(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
return __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9(mut a0: Tstrata_types_PersonalKind) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_PersonalKind::C0 => {
r_0 = Arc::<str>::from("Name");
}
__nm_Tstrata_types_PersonalKind::C1 => {
r_0 = Arc::<str>::from("EmailAddress");
}
__nm_Tstrata_types_PersonalKind::C2 => {
r_0 = Arc::<str>::from("PhoneNumber");
}
__nm_Tstrata_types_PersonalKind::C3 => {
r_0 = Arc::<str>::from("PostalAddress");
}
__nm_Tstrata_types_PersonalKind::C4 => {
r_0 = Arc::<str>::from("Identifier");
}
__nm_Tstrata_types_PersonalKind::C5 => {
r_0 = Arc::<str>::from("DateOfBirth");
}
__nm_Tstrata_types_PersonalKind::C6 => {
r_0 = Arc::<str>::from("Location");
}
__nm_Tstrata_types_PersonalKind::C7 => {
r_0 = Arc::<str>::from("Financial");
}
__nm_Tstrata_types_PersonalKind::C8 => {
r_0 = Arc::<str>::from("SpecialCategory");
}
__nm_Tstrata_types_PersonalKind::C9 => {
r_0 = Arc::<str>::from("FreeText");
}
__nm_Tstrata_types_PersonalKind::C10 => {
r_0 = Arc::<str>::from("File");
}
__nm_Tstrata_types_PersonalKind::C11 => {
r_0 = Arc::<str>::from("Other");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_PolicyDef_910aead9(mut a0: Tstrata_types_PolicyDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Tstrata_types_Action) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<str>>);
let mut t_14: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_19: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("PolicyDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_PolicyId_e7b0ab9a(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", role: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_RoleId_b47b78db(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", resource: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_types_Resource_2b5dfc2e(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", actions: ")));
t_13 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<str> { k_strata_kernel_debug_types_Action_c1269c7d(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<str>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_debug_set_787cea31_u(t_13, t_14);
t_16 = __nm_cat(&*(t_12), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(", condition: ")));
t_18 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_debug_option_1f5f57a2_u(t_18, t_19);
t_21 = __nm_cat(&*(t_17), &*(t_20));
return __nm_cat(&*(t_21), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_PolicyId_e7b0ab9a(mut a0: Tstrata_types_PolicyId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("PolicyId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_PrincipalId_14653677(mut a0: Tstrata_types_PrincipalId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("PrincipalId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_Principal_e782b42d(mut a0: Tstrata_types_Principal) -> Arc<str> {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_3 = Arc::<str>::from("System");
}
__nm_Tstrata_types_Principal::C1 => {
r_3 = Arc::<str>::from("Anonymous");
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_debug_types_PrincipalId_14653677(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("User(")), &*(t_1));
r_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_debug_types_QueryDef_1658bd8f(mut a0: Tstrata_types_QueryDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_10: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_15: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_OrderKey| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<str>>);
let mut t_20: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<dyn Fn(u32) -> Arc<str>> = (Arc::new(|_p0: u32| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<str>>);
let mut t_25: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<str>>);
let mut t_30: Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<str>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_AggregateDef>>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<str>>);
let mut t_31: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_36: Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<str>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_FieldId>>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<str>>);
let mut t_37: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TreeDef| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<str>>);
let mut t_42: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("QueryDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_QueryId_67d9cf75(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", object: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", filter: ")));
t_9 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_option_1f5f57a2_u(t_9, t_10);
t_12 = __nm_cat(&*(t_8), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(", params: ")));
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_debug_set_21f093e8_u(t_14, t_15);
t_17 = __nm_cat(&*(t_13), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", order: ")));
t_19 = { (Arc::new(move |_a0: Tstrata_types_OrderKey| -> Arc<str> { k_strata_kernel_debug_types_OrderKey_76686142(_a0) }) as Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<str>>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_debug_array_1a8ce570_u(t_19, t_20);
t_22 = __nm_cat(&*(t_18), &*(t_21));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(", limit: ")));
t_24 = { (Arc::new(move |_a0: u32| -> Arc<str> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<str>>) };
t_25 = a0.f_5.clone();
t_26 = k_strata_kernel_debug_option_20a64c27_u(t_24, t_25);
t_27 = __nm_cat(&*(t_23), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(", aggregates: ")));
t_29 = { (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> Arc<str> { k_strata_kernel_debug_types_AggregateDef_353fba13(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<str>>) };
t_30 = k_strata_kernel_debug_array_0eeff4a1(t_29);
t_31 = a0.f_6.clone();
t_32 = k_strata_kernel_debug_option_0d732686_u(t_30, t_31);
t_33 = __nm_cat(&*(t_28), &*(t_32));
t_34 = __nm_cat(&*(t_33), &*(Arc::<str>::from(", declared_fields: ")));
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_36 = k_strata_kernel_debug_array_fa74faa7(t_35);
t_37 = a0.f_7.clone();
t_38 = k_strata_kernel_debug_option_6945fc0d_u(t_36, t_37);
t_39 = __nm_cat(&*(t_34), &*(t_38));
t_40 = __nm_cat(&*(t_39), &*(Arc::<str>::from(", tree: ")));
t_41 = { (Arc::new(move |_a0: Tstrata_types_TreeDef| -> Arc<str> { k_strata_kernel_debug_types_TreeDef_e356ef60(_a0) }) as Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<str>>) };
t_42 = a0.f_8.clone();
t_43 = k_strata_kernel_debug_option_1def8fc2_u(t_41, t_42);
t_44 = __nm_cat(&*(t_40), &*(t_43));
return __nm_cat(&*(t_44), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_QueryId_67d9cf75(mut a0: Tstrata_types_QueryId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("QueryId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_RecordId_9f6053d9(mut a0: Tstrata_types_RecordId) -> Arc<str> {
let mut t_0: u64 = 0u64;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_u64_e56c4624(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("RecordId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_RenditionDef_53f83bde(mut a0: Tstrata_types_RenditionDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u32 = 0u32;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u32 = 0u32;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("RenditionDef { ")), &*(Arc::<str>::from("name: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", width: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_u32_b59a57a5(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", height: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_u32_b59a57a5(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", format: ")));
t_13 = a0.f_3.clone();
t_14 = k_strata_kernel_debug_str_366768f8(t_13);
t_15 = __nm_cat(&*(t_12), &*(t_14));
return __nm_cat(&*(t_15), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e(mut a0: Tstrata_types_Resource) -> Arc<str> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<str>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Object(")), &*(t_1));
r_8 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Resource::C1 => {
r_8 = Arc::<str>::from("AnyObject");
}
__nm_Tstrata_types_Resource::C2 => {
r_8 = Arc::<str>::from("Schema");
}
__nm_Tstrata_types_Resource::C3 => {
r_8 = Arc::<str>::from("Members");
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_3 = __f0.clone();
t_4 = __nm_cat(&*(Arc::<str>::from("Ledger { ")), &*(Arc::<str>::from("unit: ")));
t_5 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<str> { k_strata_kernel_debug_types_LedgerUnit_b74d946b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<str>>) };
t_6 = k_strata_kernel_debug_option_1500d187_u(t_5, v_3);
t_7 = __nm_cat(&*(t_4), &*(t_6));
r_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_debug_types_RoleDef_dfcb8a77(mut a0: Tstrata_types_RoleDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("RoleDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_RoleId_b47b78db(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", label: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
return __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_RoleId_b47b78db(mut a0: Tstrata_types_RoleId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("RoleId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_RowJoin_41de7619(mut a0: Tstrata_types_RowJoin) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_14: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>>>);
let mut t_15: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>);
let mut t_16: Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>> = (Arc::new(|_p0: Tstd_Map_be31dcb4| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>>);
let mut t_17: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("RowJoin { ")), &*(Arc::<str>::from("query: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_QueryId_67d9cf75(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", aggregate: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_AggregateId_6be6374b(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", key: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", args: ")));
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_14 = k_strata_kernel_debug_map_09d13429(t_13);
t_15 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Arc<str> { k_strata_kernel_debug_types_ArgSource_1a221156(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>) };
t_16 = (&*(t_14))(t_15);
t_17 = a0.f_3.clone();
t_18 = k_strata_kernel_debug_option_de8a8c2f_u(t_16, t_17);
t_19 = __nm_cat(&*(t_12), &*(t_18));
return __nm_cat(&*(t_19), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_RowMark_cc4d9506(mut a0: Tstrata_types_RowMark) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_14: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>| -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>>>);
let mut t_15: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>);
let mut t_16: Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>> = (Arc::new(|_p0: Tstd_Map_be31dcb4| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_be31dcb4) -> Arc<str>>);
let mut t_17: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("RowMark { ")), &*(Arc::<str>::from("query: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_QueryId_67d9cf75(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", aggregate: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_AggregateId_6be6374b(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", key: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", args: ")));
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_14 = k_strata_kernel_debug_map_09d13429(t_13);
t_15 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Arc<str> { k_strata_kernel_debug_types_ArgSource_1a221156(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>) };
t_16 = (&*(t_14))(t_15);
t_17 = a0.f_3.clone();
t_18 = k_strata_kernel_debug_option_de8a8c2f_u(t_16, t_17);
t_19 = __nm_cat(&*(t_12), &*(t_18));
return __nm_cat(&*(t_19), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_RunAs_eba3ea09(mut a0: Tstrata_types_RunAs) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>>);
let mut t_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("RunAs { ")), &*(Arc::<str>::from("roles: ")));
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<str> { k_strata_kernel_debug_types_RoleId_b47b78db(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_debug_set_9a013951_u(t_1, t_2);
t_4 = __nm_cat(&*(t_0), &*(t_3));
return __nm_cat(&*(t_4), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_ScheduleId_b90990ac(mut a0: Tstrata_types_ScheduleId) -> Arc<str> {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_types_Uuid_92683a93(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("ScheduleId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_Scope_973fbf08(mut a0: Tstrata_types_Scope) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_0 = Arc::<str>::from("Record");
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = Arc::<str>::from("Old");
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = Arc::<str>::from("New");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_SegmentId_1f999f9a(mut a0: Tstrata_types_SegmentId) -> Arc<str> {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_types_Uuid_92683a93(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("SegmentId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_SendRecipient_334b777a(mut a0: Tstrata_types_SendRecipient) -> Arc<str> {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_EmailAddress = Tstrata_types_EmailAddress::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SendRecipient::C0(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("Principal { ")), &*(Arc::<str>::from("principal: ")));
t_2 = k_strata_kernel_debug_types_PrincipalId_14653677(v_0);
t_3 = __nm_cat(&*(t_1), &*(t_2));
r_12 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SendRecipient::C1(__f0) => {
v_4 = __f0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("Address { ")), &*(Arc::<str>::from("address: ")));
t_6 = k_strata_kernel_debug_types_EmailAddress_6feb5f07(v_4);
t_7 = __nm_cat(&*(t_5), &*(t_6));
r_12 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_SendRecipient::C2(__f0) => {
v_8 = __f0.clone();
t_9 = __nm_cat(&*(Arc::<str>::from("Segment { ")), &*(Arc::<str>::from("segment: ")));
t_10 = k_strata_kernel_debug_types_SegmentId_1f999f9a(v_8);
t_11 = __nm_cat(&*(t_9), &*(t_10));
r_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_debug_types_SendReference_b39c75a5(mut a0: Tstrata_types_SendReference) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("SendReference(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_SettingId_649eb2b6(mut a0: Tstrata_types_SettingId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("SettingId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_Shape_d236c0b5(mut a0: Tstrata_types_Shape) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_0 = Arc::<str>::from("Bool");
}
__nm_Tstrata_types_Shape::C1 => {
r_0 = Arc::<str>::from("Int");
}
__nm_Tstrata_types_Shape::C2 => {
r_0 = Arc::<str>::from("Str");
}
__nm_Tstrata_types_Shape::C3 => {
r_0 = Arc::<str>::from("Time");
}
__nm_Tstrata_types_Shape::C4 => {
r_0 = Arc::<str>::from("Ref");
}
__nm_Tstrata_types_Shape::C5 => {
r_0 = Arc::<str>::from("List");
}
__nm_Tstrata_types_Shape::C6 => {
r_0 = Arc::<str>::from("Any");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04(mut a0: Tstrata_types_StateNeed) -> Arc<str> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_25: u32 = 0u32;
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<str>>);
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_43: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>);
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut v_46: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_51: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_52: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_53: u8 = 0u8;
let mut v_54: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_55: u32 = 0u32;
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<str>>);
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut v_82: u8 = 0u8;
let mut v_83: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_84: u32 = 0u32;
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<str>>);
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut v_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut r_110: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = __nm_cat(&*(Arc::<str>::from("Record { ")), &*(Arc::<str>::from("object: ")));
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(&*(t_2), &*(t_3));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(", id: ")));
t_6 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_1);
t_7 = __nm_cat(&*(t_5), &*(t_6));
r_110 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
t_11 = __nm_cat(&*(Arc::<str>::from("ByField { ")), &*(Arc::<str>::from("object: ")));
t_12 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_8);
t_13 = __nm_cat(&*(t_11), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(", field: ")));
t_15 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_9);
t_16 = __nm_cat(&*(t_14), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(", value: ")));
t_18 = k_strata_kernel_debug_types_Value_e585e563(v_10);
t_19 = __nm_cat(&*(t_17), &*(t_18));
r_110 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_20);
t_22 = __nm_cat(&*(Arc::<str>::from("AllOf(")), &*(t_21));
r_110 = __nm_cat(&*(t_22), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
t_26 = __nm_cat(&*(Arc::<str>::from("PageOf { ")), &*(Arc::<str>::from("object: ")));
t_27 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_23);
t_28 = __nm_cat(&*(t_26), &*(t_27));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(", after: ")));
t_30 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<str> { k_strata_kernel_debug_types_RecordId_9f6053d9(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<str>>) };
t_31 = k_strata_kernel_debug_option_0099c69c_u(t_30, v_24);
t_32 = __nm_cat(&*(t_29), &*(t_31));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(", limit: ")));
t_34 = k_strata_kernel_debug_u32_b59a57a5(v_25);
t_35 = __nm_cat(&*(t_33), &*(t_34));
r_110 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
t_38 = __nm_cat(&*(Arc::<str>::from("ByFields { ")), &*(Arc::<str>::from("object: ")));
t_39 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_36);
t_40 = __nm_cat(&*(t_38), &*(t_39));
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(", fields: ")));
t_42 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_43 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<str> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>) };
t_44 = k_strata_kernel_debug_map_44232892_u(t_42, t_43, v_37);
t_45 = __nm_cat(&*(t_41), &*(t_44));
r_110 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_46 = __f0.clone();
t_47 = k_strata_kernel_debug_types_LedgerNeed_f4404449(v_46);
t_48 = __nm_cat(&*(Arc::<str>::from("Ledger(")), &*(t_47));
r_110 = __nm_cat(&*(t_48), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
v_52 = __f3.clone();
v_53 = __f4.clone();
v_54 = __f5.clone();
v_55 = __f6.clone();
t_56 = __nm_cat(&*(Arc::<str>::from("IndexPage { ")), &*(Arc::<str>::from("object: ")));
t_57 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_49);
t_58 = __nm_cat(&*(t_56), &*(t_57));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(", field: ")));
t_60 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_50);
t_61 = __nm_cat(&*(t_59), &*(t_60));
t_62 = __nm_cat(&*(t_61), &*(Arc::<str>::from(", lower: ")));
t_63 = k_strata_kernel_debug_types_IndexBound_fec7ed95(v_51);
t_64 = __nm_cat(&*(t_62), &*(t_63));
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(", upper: ")));
t_66 = k_strata_kernel_debug_types_IndexBound_fec7ed95(v_52);
t_67 = __nm_cat(&*(t_65), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(", descending: ")));
t_69 = k_strata_kernel_debug_bool_a84b00b3(v_53);
t_70 = __nm_cat(&*(t_68), &*(t_69));
t_71 = __nm_cat(&*(t_70), &*(Arc::<str>::from(", after: ")));
t_72 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<str> { k_strata_kernel_debug_types_IndexPosition_a0d3e96c(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<str>>) };
t_73 = k_strata_kernel_debug_option_f6a40fe6_u(t_72, v_54);
t_74 = __nm_cat(&*(t_71), &*(t_73));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from(", limit: ")));
t_76 = k_strata_kernel_debug_u32_b59a57a5(v_55);
t_77 = __nm_cat(&*(t_75), &*(t_76));
r_110 = __nm_cat(&*(t_77), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
v_80 = __f2.clone();
v_81 = __f3.clone();
v_82 = __f4.clone();
v_83 = __f5.clone();
v_84 = __f6.clone();
t_85 = __nm_cat(&*(Arc::<str>::from("PairPage { ")), &*(Arc::<str>::from("object: ")));
t_86 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_78);
t_87 = __nm_cat(&*(t_85), &*(t_86));
t_88 = __nm_cat(&*(t_87), &*(Arc::<str>::from(", field: ")));
t_89 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_79);
t_90 = __nm_cat(&*(t_88), &*(t_89));
t_91 = __nm_cat(&*(t_90), &*(Arc::<str>::from(", value: ")));
t_92 = k_strata_kernel_debug_types_Value_e585e563(v_80);
t_93 = __nm_cat(&*(t_91), &*(t_92));
t_94 = __nm_cat(&*(t_93), &*(Arc::<str>::from(", order: ")));
t_95 = k_strata_kernel_debug_str_366768f8(v_81);
t_96 = __nm_cat(&*(t_94), &*(t_95));
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(", descending: ")));
t_98 = k_strata_kernel_debug_bool_a84b00b3(v_82);
t_99 = __nm_cat(&*(t_97), &*(t_98));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(", after: ")));
t_101 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<str> { k_strata_kernel_debug_types_IndexPosition_a0d3e96c(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<str>>) };
t_102 = k_strata_kernel_debug_option_f6a40fe6_u(t_101, v_83);
t_103 = __nm_cat(&*(t_100), &*(t_102));
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(", limit: ")));
t_105 = k_strata_kernel_debug_u32_b59a57a5(v_84);
t_106 = __nm_cat(&*(t_104), &*(t_105));
r_110 = __nm_cat(&*(t_106), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_107 = __f0.clone();
t_108 = k_strata_kernel_debug_str_366768f8(v_107);
t_109 = __nm_cat(&*(Arc::<str>::from("Summary(")), &*(t_108));
r_110 = __nm_cat(&*(t_109), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_110;
}

pub fn k_strata_kernel_debug_types_StepName_73f1fc0d(mut a0: Tstrata_types_StepName) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("StepName(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_StepRetry_10d9ee44(mut a0: Tstrata_types_StepRetry) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: u32 = 0u32;
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_DurationMs| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<str>>);
let mut t_6: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_DurationMs| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<str>>);
let mut t_11: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("StepRetry { ")), &*(Arc::<str>::from("attempts: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_u32_b59a57a5(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", first_delay: ")));
t_5 = { (Arc::new(move |_a0: Tstrata_types_DurationMs| -> Arc<str> { k_strata_kernel_debug_types_DurationMs_56ca2c2d(_a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<str>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_debug_option_92a326a6_u(t_5, t_6);
t_8 = __nm_cat(&*(t_4), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", max_delay: ")));
t_10 = { (Arc::new(move |_a0: Tstrata_types_DurationMs| -> Arc<str> { k_strata_kernel_debug_types_DurationMs_56ca2c2d(_a0) }) as Arc<dyn Fn(Tstrata_types_DurationMs) -> Arc<str>>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_debug_option_92a326a6_u(t_10, t_11);
t_13 = __nm_cat(&*(t_9), &*(t_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_SummaryDecl_c77b88c6(mut a0: Tstrata_types_SummaryDecl) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>>);
let mut t_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(u32) -> Arc<str>> = (Arc::new(|_p0: u32| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<str>>);
let mut t_7: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("SummaryDecl { ")), &*(Arc::<str>::from("audience: ")));
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<str> { k_strata_kernel_debug_types_RoleId_b47b78db(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_debug_set_9a013951_u(t_1, t_2);
t_4 = __nm_cat(&*(t_0), &*(t_3));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(", fan_out: ")));
t_6 = { (Arc::new(move |_a0: u32| -> Arc<str> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<str>>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_debug_option_20a64c27_u(t_6, t_7);
t_9 = __nm_cat(&*(t_5), &*(t_8));
return __nm_cat(&*(t_9), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_TemplateId_ed03d4b6(mut a0: Tstrata_types_TemplateId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("TemplateId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_11a47cee(mut a0: Tstrata_types_TenantOperationLeg) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_10: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("TenantOperationLeg { ")), &*(Arc::<str>::from("owner: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_TenantOperatio_580c04e8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", unit: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", scope: ")));
t_9 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_option_1f5f57a2_u(t_9, t_10);
t_12 = __nm_cat(&*(t_8), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(", amount: ")));
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_debug_types_Expr_8b7b0c49(t_14);
t_16 = __nm_cat(&*(t_13), &*(t_15));
return __nm_cat(&*(t_16), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_163660c2(mut a0: Tstrata_types_TenantOperationSubject) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_10: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("TenantOperationSubject { ")), &*(Arc::<str>::from("object: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", input: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", self_action: ")));
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_option_38f43224_u(t_9, t_10);
t_12 = __nm_cat(&*(t_8), &*(t_11));
return __nm_cat(&*(t_12), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_3a465b53(mut a0: Tstrata_types_TenantOperationDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>>);
let mut t_10: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TenantOperationSubject| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Arc<str>>);
let mut t_19: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TenantOperationCondition| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<str>>);
let mut t_24: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>>);
let mut t_29: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<dyn Fn(Tstrata_types_AgentPolicy) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_AgentPolicy| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AgentPolicy) -> Arc<str>>);
let mut t_34: Tstd_Option_f2a84d40 = Tstd_Option_f2a84d40::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("TenantOperationDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", label: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", inputs: ")));
t_9 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Arc<str> { k_strata_kernel_debug_types_TenantOperatio_6d7a2f55(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_array_6462ce2f_u(t_9, t_10);
t_12 = __nm_cat(&*(t_8), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(", invokers: ")));
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_debug_types_TenantOperatio_641e3090(t_14);
t_16 = __nm_cat(&*(t_13), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(", subject: ")));
t_18 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationSubject| -> Arc<str> { k_strata_kernel_debug_types_TenantOperatio_163660c2(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Arc<str>>) };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_debug_option_4ee7440e_u(t_18, t_19);
t_21 = __nm_cat(&*(t_17), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(", conditions: ")));
t_23 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> Arc<str> { k_strata_kernel_debug_types_TenantOperatio_5e95271f(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<str>>) };
t_24 = a0.f_5.clone();
t_25 = k_strata_kernel_debug_array_8d4bb1d4_u(t_23, t_24);
t_26 = __nm_cat(&*(t_22), &*(t_25));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(", steps: ")));
t_28 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Arc<str> { k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>>) };
t_29 = a0.f_6.clone();
t_30 = k_strata_kernel_debug_array_83cba083_u(t_28, t_29);
t_31 = __nm_cat(&*(t_27), &*(t_30));
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(", agent_policy: ")));
t_33 = { (Arc::new(move |_a0: Tstrata_types_AgentPolicy| -> Arc<str> { k_strata_kernel_debug_types_AgentPolicy_52f85771(_a0) }) as Arc<dyn Fn(Tstrata_types_AgentPolicy) -> Arc<str>>) };
t_34 = a0.f_7.clone();
t_35 = k_strata_kernel_debug_option_cbf2c7e4_u(t_33, t_34);
t_36 = __nm_cat(&*(t_32), &*(t_35));
return __nm_cat(&*(t_36), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_580c04e8(mut a0: Tstrata_types_TenantOperationPostingOwner) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_8 = Arc::<str>::from("Invoker");
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("Pool { ")), &*(Arc::<str>::from("pool: ")));
t_2 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_0);
t_3 = __nm_cat(&*(t_1), &*(t_2));
r_8 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_4 = __f0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("Principal { ")), &*(Arc::<str>::from("principal: ")));
t_6 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_4);
t_7 = __nm_cat(&*(t_5), &*(t_6));
r_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_debug_types_TenantOperatio_5e95271f(mut a0: Tstrata_types_TenantOperationCondition) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("TenantOperationCondition { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", expr: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_Expr_8b7b0c49(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", error: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", message: ")));
t_13 = a0.f_3.clone();
t_14 = k_strata_kernel_debug_str_366768f8(t_13);
t_15 = __nm_cat(&*(t_12), &*(t_14));
return __nm_cat(&*(t_15), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_641e3090(mut a0: Tstrata_types_TenantOperationInvokers) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: u8 = 0u8;
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>>);
let mut t_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("TenantOperationInvokers { ")), &*(Arc::<str>::from("signed_in: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_bool_a84b00b3(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", roles: ")));
t_5 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<str> { k_strata_kernel_debug_types_RoleId_b47b78db(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<str>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_debug_set_9a013951_u(t_5, t_6);
t_8 = __nm_cat(&*(t_4), &*(t_7));
return __nm_cat(&*(t_8), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a(mut a0: Tstrata_types_TenantOperationStep) -> Arc<str> {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_29: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_46: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_47: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut v_50: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut v_74: Arc<str> = Arc::<str>::from("");
let mut v_75: Arc<str> = Arc::<str>::from("");
let mut v_76: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut v_90: Arc<str> = Arc::<str>::from("");
let mut v_91: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_92: Arc<str> = Arc::<str>::from("");
let mut v_93: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TenantOperationLeg| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Arc<str>>);
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut v_108: Arc<str> = Arc::<str>::from("");
let mut v_109: Arc<str> = Arc::<str>::from("");
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut v_124: Arc<str> = Arc::<str>::from("");
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_127: Arc<str> = Arc::<str>::from("");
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
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut v_140: Arc<str> = Arc::<str>::from("");
let mut v_141: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_142: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_143: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>>);
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>>);
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut v_158: Arc<str> = Arc::<str>::from("");
let mut v_159: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_160: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_161: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut r_174: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
t_3 = __nm_cat(&*(Arc::<str>::from("CreateRecord { ")), &*(Arc::<str>::from("id: ")));
t_4 = k_strata_kernel_debug_str_366768f8(v_0);
t_5 = __nm_cat(&*(t_3), &*(t_4));
t_6 = __nm_cat(&*(t_5), &*(Arc::<str>::from(", object: ")));
t_7 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_1);
t_8 = __nm_cat(&*(t_6), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", fields: ")));
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_12 = k_strata_kernel_debug_map_dd8188b6_u(t_10, t_11, v_2);
t_13 = __nm_cat(&*(t_9), &*(t_12));
r_174 = __nm_cat(&*(t_13), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
v_17 = __f3.clone();
t_18 = __nm_cat(&*(Arc::<str>::from("UpdateRecord { ")), &*(Arc::<str>::from("id: ")));
t_19 = k_strata_kernel_debug_str_366768f8(v_14);
t_20 = __nm_cat(&*(t_18), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(", object: ")));
t_22 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_15);
t_23 = __nm_cat(&*(t_21), &*(t_22));
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(", record: ")));
t_25 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_16);
t_26 = __nm_cat(&*(t_24), &*(t_25));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(", fields: ")));
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_29 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_30 = k_strata_kernel_debug_map_dd8188b6_u(t_28, t_29, v_17);
t_31 = __nm_cat(&*(t_27), &*(t_30));
r_174 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
t_35 = __nm_cat(&*(Arc::<str>::from("DeleteRecord { ")), &*(Arc::<str>::from("id: ")));
t_36 = k_strata_kernel_debug_str_366768f8(v_32);
t_37 = __nm_cat(&*(t_35), &*(t_36));
t_38 = __nm_cat(&*(t_37), &*(Arc::<str>::from(", object: ")));
t_39 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_33);
t_40 = __nm_cat(&*(t_38), &*(t_39));
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(", record: ")));
t_42 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_34);
t_43 = __nm_cat(&*(t_41), &*(t_42));
r_174 = __nm_cat(&*(t_43), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
v_47 = __f3.clone();
v_48 = __f4.clone();
v_49 = __f5.clone();
v_50 = __f6.clone();
t_51 = __nm_cat(&*(Arc::<str>::from("PostLedger { ")), &*(Arc::<str>::from("id: ")));
t_52 = k_strata_kernel_debug_str_366768f8(v_44);
t_53 = __nm_cat(&*(t_51), &*(t_52));
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from(", owner: ")));
t_55 = k_strata_kernel_debug_types_TenantOperatio_580c04e8(v_45);
t_56 = __nm_cat(&*(t_54), &*(t_55));
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(", unit: ")));
t_58 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_46);
t_59 = __nm_cat(&*(t_57), &*(t_58));
t_60 = __nm_cat(&*(t_59), &*(Arc::<str>::from(", scope: ")));
t_61 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_62 = k_strata_kernel_debug_option_1f5f57a2_u(t_61, v_47);
t_63 = __nm_cat(&*(t_60), &*(t_62));
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(", amount: ")));
t_65 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_48);
t_66 = __nm_cat(&*(t_64), &*(t_65));
t_67 = __nm_cat(&*(t_66), &*(Arc::<str>::from(", reason: ")));
t_68 = k_strata_kernel_debug_str_366768f8(v_49);
t_69 = __nm_cat(&*(t_67), &*(t_68));
t_70 = __nm_cat(&*(t_69), &*(Arc::<str>::from(", reference: ")));
t_71 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_72 = k_strata_kernel_debug_option_1f5f57a2_u(t_71, v_50);
t_73 = __nm_cat(&*(t_70), &*(t_72));
r_174 = __nm_cat(&*(t_73), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
v_76 = __f2.clone();
v_77 = __f3.clone();
t_78 = __nm_cat(&*(Arc::<str>::from("ReverseLedger { ")), &*(Arc::<str>::from("id: ")));
t_79 = k_strata_kernel_debug_str_366768f8(v_74);
t_80 = __nm_cat(&*(t_78), &*(t_79));
t_81 = __nm_cat(&*(t_80), &*(Arc::<str>::from(", posting: ")));
t_82 = k_strata_kernel_debug_str_366768f8(v_75);
t_83 = __nm_cat(&*(t_81), &*(t_82));
t_84 = __nm_cat(&*(t_83), &*(Arc::<str>::from(", reference: ")));
t_85 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_76);
t_86 = __nm_cat(&*(t_84), &*(t_85));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(", reason: ")));
t_88 = k_strata_kernel_debug_str_366768f8(v_77);
t_89 = __nm_cat(&*(t_87), &*(t_88));
r_174 = __nm_cat(&*(t_89), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
v_92 = __f2.clone();
v_93 = __f3.clone();
t_94 = __nm_cat(&*(Arc::<str>::from("PostLedgerTransaction { ")), &*(Arc::<str>::from("id: ")));
t_95 = k_strata_kernel_debug_str_366768f8(v_90);
t_96 = __nm_cat(&*(t_94), &*(t_95));
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(", legs: ")));
t_98 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationLeg| -> Arc<str> { k_strata_kernel_debug_types_TenantOperatio_11a47cee(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Arc<str>>) };
t_99 = k_strata_kernel_debug_array_0976565c_u(t_98, v_91);
t_100 = __nm_cat(&*(t_97), &*(t_99));
t_101 = __nm_cat(&*(t_100), &*(Arc::<str>::from(", reason: ")));
t_102 = k_strata_kernel_debug_str_366768f8(v_92);
t_103 = __nm_cat(&*(t_101), &*(t_102));
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(", reference: ")));
t_105 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_106 = k_strata_kernel_debug_option_1f5f57a2_u(t_105, v_93);
t_107 = __nm_cat(&*(t_104), &*(t_106));
r_174 = __nm_cat(&*(t_107), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_108 = __f0.clone();
v_109 = __f1.clone();
v_110 = __f2.clone();
v_111 = __f3.clone();
t_112 = __nm_cat(&*(Arc::<str>::from("ReverseLedgerTransaction { ")), &*(Arc::<str>::from("id: ")));
t_113 = k_strata_kernel_debug_str_366768f8(v_108);
t_114 = __nm_cat(&*(t_112), &*(t_113));
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(", transaction: ")));
t_116 = k_strata_kernel_debug_str_366768f8(v_109);
t_117 = __nm_cat(&*(t_115), &*(t_116));
t_118 = __nm_cat(&*(t_117), &*(Arc::<str>::from(", reference: ")));
t_119 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_110);
t_120 = __nm_cat(&*(t_118), &*(t_119));
t_121 = __nm_cat(&*(t_120), &*(Arc::<str>::from(", reason: ")));
t_122 = k_strata_kernel_debug_str_366768f8(v_111);
t_123 = __nm_cat(&*(t_121), &*(t_122));
r_174 = __nm_cat(&*(t_123), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_124 = __f0.clone();
v_125 = __f1.clone();
v_126 = __f2.clone();
v_127 = __f3.clone();
t_128 = __nm_cat(&*(Arc::<str>::from("FindRecord { ")), &*(Arc::<str>::from("id: ")));
t_129 = k_strata_kernel_debug_str_366768f8(v_124);
t_130 = __nm_cat(&*(t_128), &*(t_129));
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(", object: ")));
t_132 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_125);
t_133 = __nm_cat(&*(t_131), &*(t_132));
t_134 = __nm_cat(&*(t_133), &*(Arc::<str>::from(", predicate: ")));
t_135 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_126);
t_136 = __nm_cat(&*(t_134), &*(t_135));
t_137 = __nm_cat(&*(t_136), &*(Arc::<str>::from(", error: ")));
t_138 = k_strata_kernel_debug_str_366768f8(v_127);
t_139 = __nm_cat(&*(t_137), &*(t_138));
r_174 = __nm_cat(&*(t_139), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_140 = __f0.clone();
v_141 = __f1.clone();
v_142 = __f2.clone();
v_143 = __f3.clone();
t_144 = __nm_cat(&*(Arc::<str>::from("Branch { ")), &*(Arc::<str>::from("id: ")));
t_145 = k_strata_kernel_debug_str_366768f8(v_140);
t_146 = __nm_cat(&*(t_144), &*(t_145));
t_147 = __nm_cat(&*(t_146), &*(Arc::<str>::from(", test: ")));
t_148 = k_strata_kernel_debug_types_BranchTest_e9c46891(v_141);
t_149 = __nm_cat(&*(t_147), &*(t_148));
t_150 = __nm_cat(&*(t_149), &*(Arc::<str>::from(", matched: ")));
t_151 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Arc<str> { k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>>) };
t_152 = k_strata_kernel_debug_array_83cba083_u(t_151, v_142);
t_153 = __nm_cat(&*(t_150), &*(t_152));
t_154 = __nm_cat(&*(t_153), &*(Arc::<str>::from(", unmatched: ")));
t_155 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Arc<str> { k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>>) };
t_156 = k_strata_kernel_debug_array_83cba083_u(t_155, v_143);
t_157 = __nm_cat(&*(t_154), &*(t_156));
r_174 = __nm_cat(&*(t_157), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_158 = __f0.clone();
v_159 = __f1.clone();
v_160 = __f2.clone();
v_161 = __f3.clone();
t_162 = __nm_cat(&*(Arc::<str>::from("WriteSetting { ")), &*(Arc::<str>::from("id: ")));
t_163 = k_strata_kernel_debug_str_366768f8(v_158);
t_164 = __nm_cat(&*(t_162), &*(t_163));
t_165 = __nm_cat(&*(t_164), &*(Arc::<str>::from(", setting: ")));
t_166 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_159);
t_167 = __nm_cat(&*(t_165), &*(t_166));
t_168 = __nm_cat(&*(t_167), &*(Arc::<str>::from(", level: ")));
t_169 = k_strata_kernel_debug_types_OperationSetti_36ca4ed5(v_160);
t_170 = __nm_cat(&*(t_168), &*(t_169));
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(", value: ")));
t_172 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_161);
t_173 = __nm_cat(&*(t_171), &*(t_172));
r_174 = __nm_cat(&*(t_173), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_174;
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6d7a2f55(mut a0: Tstrata_types_TenantOperationInput) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u8 = 0u8;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("TenantOperationInput { ")), &*(Arc::<str>::from("name: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", ty: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_FieldType_1c54dfc2(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", required: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_bool_a84b00b3(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", label: ")));
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_debug_option_efd61121_u(t_13, t_14);
t_16 = __nm_cat(&*(t_12), &*(t_15));
return __nm_cat(&*(t_16), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_84b3e754(mut a0: Tstrata_types_TenantOperationId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("TenantOperationId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6(mut a0: Tstrata_types_TimeBucketUnit) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TimeBucketUnit::C0 => {
r_0 = Arc::<str>::from("Day");
}
__nm_Tstrata_types_TimeBucketUnit::C1 => {
r_0 = Arc::<str>::from("Week");
}
__nm_Tstrata_types_TimeBucketUnit::C2 => {
r_0 = Arc::<str>::from("Month");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_TimeBucket_51cc12f1(mut a0: Tstrata_types_TimeBucket) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_TimeBucketUnit = Tstrata_types_TimeBucketUnit::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(i64) -> Arc<str>> = (Arc::new(|_p0: i64| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(i64) -> Arc<str>>);
let mut t_6: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(u32) -> Arc<str>> = (Arc::new(|_p0: u32| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<str>>);
let mut t_11: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("TimeBucket { ")), &*(Arc::<str>::from("unit: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", offset_minutes: ")));
t_5 = { (Arc::new(move |_a0: i64| -> Arc<str> { k_strata_kernel_debug_i64_83d260ae(_a0) }) as Arc<dyn Fn(i64) -> Arc<str>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_debug_option_538d709b_u(t_5, t_6);
t_8 = __nm_cat(&*(t_4), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", week_start: ")));
t_10 = { (Arc::new(move |_a0: u32| -> Arc<str> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<str>>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_debug_option_20a64c27_u(t_10, t_11);
t_13 = __nm_cat(&*(t_9), &*(t_12));
return __nm_cat(&*(t_13), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_Timestamp_b0cd8496(mut a0: Tstrata_types_Timestamp) -> Arc<str> {
let mut t_0: i64 = 0i64;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_i64_83d260ae(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Timestamp(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_TreeDef_e356ef60(mut a0: Tstrata_types_TreeDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u32 = 0u32;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("TreeDef { ")), &*(Arc::<str>::from("via: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", root: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", max_depth: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_u32_b59a57a5(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
return __nm_cat(&*(t_11), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_TriggerDef_b83d4036(mut a0: Tstrata_types_TriggerDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_10: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<dyn Fn(u8) -> Arc<str>> = (Arc::new(|_p0: u8| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<str>>);
let mut t_19: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>>);
let mut t_24: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<str>>);
let mut t_29: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("TriggerDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_TriggerId_d22de928(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", on: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_TriggerEvent_7e65f315(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", condition: ")));
t_9 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_debug_option_1f5f57a2_u(t_9, t_10);
t_12 = __nm_cat(&*(t_8), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(", automation: ")));
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_debug_types_WorkflowId_c309540a(t_14);
t_16 = __nm_cat(&*(t_13), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(", paused: ")));
t_18 = { (Arc::new(move |_a0: u8| -> Arc<str> { k_strata_kernel_debug_bool_a84b00b3(_a0) }) as Arc<dyn Fn(u8) -> Arc<str>>) };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_debug_option_a85a9e3a_u(t_18, t_19);
t_21 = __nm_cat(&*(t_17), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(", defined_by: ")));
t_23 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<str> { k_strata_kernel_debug_types_PrincipalId_14653677(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>>) };
t_24 = a0.f_5.clone();
t_25 = k_strata_kernel_debug_option_0a0063dc_u(t_23, t_24);
t_26 = __nm_cat(&*(t_22), &*(t_25));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(", defined_at: ")));
t_28 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<str> { k_strata_kernel_debug_types_Timestamp_b0cd8496(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<str>>) };
t_29 = a0.f_6.clone();
t_30 = k_strata_kernel_debug_option_44252ed0_u(t_28, t_29);
t_31 = __nm_cat(&*(t_27), &*(t_30));
return __nm_cat(&*(t_31), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_TriggerEvent_7e65f315(mut a0: Tstrata_types_TriggerEvent) -> Arc<str> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut r_45: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from("RecordCreated { ")), &*(Arc::<str>::from("object: ")));
t_2 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_3 = __nm_cat(&*(t_1), &*(t_2));
r_45 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_6 = __nm_cat(&*(Arc::<str>::from("RecordUpdated { ")), &*(Arc::<str>::from("object: ")));
t_7 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_4);
t_8 = __nm_cat(&*(t_6), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", transition: ")));
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_11 = k_strata_kernel_debug_option_efd61121_u(t_10, v_5);
t_12 = __nm_cat(&*(t_9), &*(t_11));
r_45 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_13 = __f0.clone();
t_14 = __nm_cat(&*(Arc::<str>::from("RecordDeleted { ")), &*(Arc::<str>::from("object: ")));
t_15 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_13);
t_16 = __nm_cat(&*(t_14), &*(t_15));
r_45 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_17 = __f0.clone();
t_18 = __nm_cat(&*(Arc::<str>::from("SegmentEntered { ")), &*(Arc::<str>::from("segment: ")));
t_19 = k_strata_kernel_debug_types_SegmentId_1f999f9a(v_17);
t_20 = __nm_cat(&*(t_18), &*(t_19));
r_45 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_21 = __f0.clone();
t_22 = __nm_cat(&*(Arc::<str>::from("SegmentExited { ")), &*(Arc::<str>::from("segment: ")));
t_23 = k_strata_kernel_debug_types_SegmentId_1f999f9a(v_21);
t_24 = __nm_cat(&*(t_22), &*(t_23));
r_45 = __nm_cat(&*(t_24), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_25 = __f0.clone();
t_26 = __nm_cat(&*(Arc::<str>::from("LedgerPosted { ")), &*(Arc::<str>::from("unit: ")));
t_27 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_25);
t_28 = __nm_cat(&*(t_26), &*(t_27));
r_45 = __nm_cat(&*(t_28), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_29 = __f0.clone();
t_30 = __nm_cat(&*(Arc::<str>::from("SettingChanged { ")), &*(Arc::<str>::from("setting: ")));
t_31 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_29);
t_32 = __nm_cat(&*(t_30), &*(t_31));
r_45 = __nm_cat(&*(t_32), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_33 = __f0.clone();
t_34 = __nm_cat(&*(Arc::<str>::from("ScheduleDue { ")), &*(Arc::<str>::from("schedule: ")));
t_35 = k_strata_kernel_debug_types_ScheduleId_b90990ac(v_33);
t_36 = __nm_cat(&*(t_34), &*(t_35));
r_45 = __nm_cat(&*(t_36), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_37 = __f0.clone();
t_38 = __nm_cat(&*(Arc::<str>::from("InboundWebhook { ")), &*(Arc::<str>::from("endpoint: ")));
t_39 = k_strata_kernel_debug_str_366768f8(v_37);
t_40 = __nm_cat(&*(t_38), &*(t_39));
r_45 = __nm_cat(&*(t_40), &*(Arc::<str>::from(" }")));
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_41 = __f0.clone();
t_42 = __nm_cat(&*(Arc::<str>::from("DeclaredEvent { ")), &*(Arc::<str>::from("kind: ")));
t_43 = k_strata_kernel_debug_types_EventKind_ddddf822(v_41);
t_44 = __nm_cat(&*(t_42), &*(t_43));
r_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(" }")));
}
_ => {
__nm_trap();
}
}
}
return r_45;
}

pub fn k_strata_kernel_debug_types_TriggerId_d22de928(mut a0: Tstrata_types_TriggerId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("TriggerId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a(mut a0: Tstrata_types_UiDisplayType) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiDisplayType::C0 => {
r_0 = Arc::<str>::from("Text");
}
__nm_Tstrata_types_UiDisplayType::C1 => {
r_0 = Arc::<str>::from("RichText");
}
__nm_Tstrata_types_UiDisplayType::C2 => {
r_0 = Arc::<str>::from("Datetime");
}
__nm_Tstrata_types_UiDisplayType::C3 => {
r_0 = Arc::<str>::from("Date");
}
__nm_Tstrata_types_UiDisplayType::C4 => {
r_0 = Arc::<str>::from("Duration");
}
__nm_Tstrata_types_UiDisplayType::C5 => {
r_0 = Arc::<str>::from("Count");
}
__nm_Tstrata_types_UiDisplayType::C6 => {
r_0 = Arc::<str>::from("Number");
}
__nm_Tstrata_types_UiDisplayType::C7 => {
r_0 = Arc::<str>::from("Money");
}
__nm_Tstrata_types_UiDisplayType::C8 => {
r_0 = Arc::<str>::from("Percent");
}
__nm_Tstrata_types_UiDisplayType::C9 => {
r_0 = Arc::<str>::from("Boolean");
}
__nm_Tstrata_types_UiDisplayType::C10 => {
r_0 = Arc::<str>::from("Status");
}
__nm_Tstrata_types_UiDisplayType::C11 => {
r_0 = Arc::<str>::from("Choice");
}
__nm_Tstrata_types_UiDisplayType::C12 => {
r_0 = Arc::<str>::from("Person");
}
__nm_Tstrata_types_UiDisplayType::C13 => {
r_0 = Arc::<str>::from("Reference");
}
__nm_Tstrata_types_UiDisplayType::C14 => {
r_0 = Arc::<str>::from("References");
}
__nm_Tstrata_types_UiDisplayType::C15 => {
r_0 = Arc::<str>::from("Tags");
}
__nm_Tstrata_types_UiDisplayType::C16 => {
r_0 = Arc::<str>::from("Language");
}
__nm_Tstrata_types_UiDisplayType::C17 => {
r_0 = Arc::<str>::from("Media");
}
__nm_Tstrata_types_UiDisplayType::C18 => {
r_0 = Arc::<str>::from("Url");
}
__nm_Tstrata_types_UiDisplayType::C19 => {
r_0 = Arc::<str>::from("Email");
}
__nm_Tstrata_types_UiDisplayType::C20 => {
r_0 = Arc::<str>::from("Code");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_Uuid_92683a93(mut a0: Tstrata_types_Uuid) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_kernel_debug_types_Value_e585e563(mut a0: Tstrata_types_Value) -> Arc<str> {
let mut v_0: u8 = 0u8;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut v_9: i64 = 0i64;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>);
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_19 = Arc::<str>::from("Null");
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_debug_bool_a84b00b3(v_0);
t_2 = __nm_cat(&*(Arc::<str>::from("Bool(")), &*(t_1));
r_19 = __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_debug_i64_83d260ae(v_3);
t_5 = __nm_cat(&*(Arc::<str>::from("Int(")), &*(t_4));
r_19 = __nm_cat(&*(t_5), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_debug_str_366768f8(v_6);
t_8 = __nm_cat(&*(Arc::<str>::from("Str(")), &*(t_7));
r_19 = __nm_cat(&*(t_8), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_9 = __f0.clone();
t_10 = k_strata_kernel_debug_i64_83d260ae(v_9);
t_11 = __nm_cat(&*(Arc::<str>::from("Time(")), &*(t_10));
r_19 = __nm_cat(&*(t_11), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_12 = __f0.clone();
t_13 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_12);
t_14 = __nm_cat(&*(Arc::<str>::from("Ref(")), &*(t_13));
r_19 = __nm_cat(&*(t_14), &*(Arc::<str>::from(")")));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<str> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>) };
t_17 = k_strata_kernel_debug_array_0944478f_u(t_16, v_15);
t_18 = __nm_cat(&*(Arc::<str>::from("List(")), &*(t_17));
r_19 = __nm_cat(&*(t_18), &*(Arc::<str>::from(")")));
}
_ => {
__nm_trap();
}
}
}
return r_19;
}

pub fn k_strata_kernel_debug_types_ViewDef_1d08191b(mut a0: Tstrata_types_ViewDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_ViewSection| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<str>>);
let mut t_15: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("ViewDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_ViewId_5cadff89(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", route: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", title: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", sections: ")));
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_ViewSection| -> Arc<str> { k_strata_kernel_debug_types_ViewSection_6f8b2256(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> Arc<str>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_debug_map_f3ec8519_u(t_13, t_14, t_15);
t_17 = __nm_cat(&*(t_12), &*(t_16));
return __nm_cat(&*(t_17), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_ViewId_5cadff89(mut a0: Tstrata_types_ViewId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("ViewId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_ViewSection_6f8b2256(mut a0: Tstrata_types_ViewSection) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_6: Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>);
let mut t_7: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_12: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_17: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: u8 = 0u8;
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_AggregateId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<str>>);
let mut t_26: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_31: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<str>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<str>>| -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<str>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<str>>>);
let mut t_32: Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_RowMark| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<str>>);
let mut t_33: Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<str>> = (Arc::new(|_p0: Tstd_Map_cca7c101| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_cca7c101) -> Arc<str>>);
let mut t_34: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_39: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<str>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<str>>| -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<str>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<str>>) -> Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<str>>>);
let mut t_40: Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_RowJoin| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<str>>);
let mut t_41: Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<str>> = (Arc::new(|_p0: Tstd_Map_55f0dfeb| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_55f0dfeb) -> Arc<str>>);
let mut t_42: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("ViewSection { ")), &*(Arc::<str>::from("query: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_QueryId_67d9cf75(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", args: ")));
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> Arc<str> { k_strata_kernel_debug_types_ArgSource_1a221156(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> Arc<str>>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_debug_map_09d13429_u(t_5, t_6, t_7);
t_9 = __nm_cat(&*(t_4), &*(t_8));
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(", include: ")));
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_12 = a0.f_2.clone();
t_13 = k_strata_kernel_debug_array_fa74faa7_u(t_11, t_12);
t_14 = __nm_cat(&*(t_10), &*(t_13));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(", markdown: ")));
t_16 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_17 = a0.f_3.clone();
t_18 = k_strata_kernel_debug_array_fa74faa7_u(t_16, t_17);
t_19 = __nm_cat(&*(t_15), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(", single: ")));
t_21 = a0.f_4.clone();
t_22 = k_strata_kernel_debug_bool_a84b00b3(t_21);
t_23 = __nm_cat(&*(t_20), &*(t_22));
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(", aggregate: ")));
t_25 = { (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<str> { k_strata_kernel_debug_types_AggregateId_6be6374b(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<str>>) };
t_26 = a0.f_5.clone();
t_27 = k_strata_kernel_debug_option_9649b3b6_u(t_25, t_26);
t_28 = __nm_cat(&*(t_24), &*(t_27));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(", marks: ")));
t_30 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_31 = k_strata_kernel_debug_map_674aecb4(t_30);
t_32 = { (Arc::new(move |_a0: Tstrata_types_RowMark| -> Arc<str> { k_strata_kernel_debug_types_RowMark_cc4d9506(_a0) }) as Arc<dyn Fn(Tstrata_types_RowMark) -> Arc<str>>) };
t_33 = (&*(t_31))(t_32);
t_34 = a0.f_6.clone();
t_35 = k_strata_kernel_debug_option_5ce268f0_u(t_33, t_34);
t_36 = __nm_cat(&*(t_29), &*(t_35));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(", joins: ")));
t_38 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_39 = k_strata_kernel_debug_map_2eb61954(t_38);
t_40 = { (Arc::new(move |_a0: Tstrata_types_RowJoin| -> Arc<str> { k_strata_kernel_debug_types_RowJoin_41de7619(_a0) }) as Arc<dyn Fn(Tstrata_types_RowJoin) -> Arc<str>>) };
t_41 = (&*(t_39))(t_40);
t_42 = a0.f_7.clone();
t_43 = k_strata_kernel_debug_option_81f40686_u(t_41, t_42);
t_44 = __nm_cat(&*(t_37), &*(t_43));
return __nm_cat(&*(t_44), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_WorkflowDef_b4075c49(mut a0: Tstrata_types_WorkflowDef) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_14: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_WorkflowTransition| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<str>>);
let mut t_19: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("WorkflowDef { ")), &*(Arc::<str>::from("id: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_types_WorkflowId_c309540a(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", object: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", field: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", initial: ")));
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_debug_set_21f093e8_u(t_13, t_14);
t_16 = __nm_cat(&*(t_12), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(", transitions: ")));
t_18 = { (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> Arc<str> { k_strata_kernel_debug_types_WorkflowTransi_30c81d06(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<str>>) };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_debug_array_01dc73ff_u(t_18, t_19);
t_21 = __nm_cat(&*(t_17), &*(t_20));
return __nm_cat(&*(t_21), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_types_WorkflowId_c309540a(mut a0: Tstrata_types_WorkflowId) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_debug_str_366768f8(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from("WorkflowId(")), &*(t_1));
return __nm_cat(&*(t_2), &*(Arc::<str>::from(")")));
}

pub fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06(mut a0: Tstrata_types_WorkflowTransition) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_14: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>);
let mut t_20: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(Arc::<str>::from("WorkflowTransition { ")), &*(Arc::<str>::from("name: ")));
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_debug_str_366768f8(t_1);
t_3 = __nm_cat(&*(t_0), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(", from: ")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_debug_str_366768f8(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", to: ")));
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", guard: ")));
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_debug_option_1f5f57a2_u(t_13, t_14);
t_16 = __nm_cat(&*(t_12), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(", set: ")));
t_18 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<str> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<str>>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_debug_map_dd8188b6_u(t_18, t_19, t_20);
t_22 = __nm_cat(&*(t_17), &*(t_21));
return __nm_cat(&*(t_22), &*(Arc::<str>::from(" }")));
}

pub fn k_strata_kernel_debug_u32_b59a57a5(mut a0: u32) -> Arc<str> {
let mut t_0: Big = Big::default();
t_0 = __nm_bofu(((a0) as u128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_u64_e56c4624(mut a0: u64) -> Arc<str> {
let mut t_0: Big = Big::default();
t_0 = __nm_bofu(((a0) as u128));
return __nm_bdec(t_0);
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_0a42b42b_u(mut a0: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut a1: Tstd_Option_ac72a09a, mut a2: Tstrata_types_Scope, mut a3: Arc<str>) -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>> = (Arc::new(|_p0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e> { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>>);
let mut t_2: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_5281cd8e { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>);
let mut v_3: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_4: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(a2, a3.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_4876a7a4::C0 => {
t_1 = a0.f_0.clone();
t_2 = (&*(t_1))(a1);
r_4 = (&*(t_2))(a3);
}
__nm_Tstd_Option_4876a7a4::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_0e782069(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_1: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_6: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_7: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_87621417(a0);
t_1 = t_0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_2 = __f0.clone();
t_3 = t_0.f_1.clone();
r_7 = k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u(v_2, t_3);
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_4 = __f0.clone();
t_5 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_4)) };
t_6 = t_0.f_1.clone();
r_7 = Tstd_Tuple2_47d36745 { f_0: t_5, f_1: t_6 };
}
_ => {
__nm_trap();
}
}
}
return r_7;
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser, mut a1: Arc<str>) -> Tstd_Tuple2_ba8de39a {
let mut x_0: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut v_1: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_8: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut v_9: i64 = 0i64;
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut r_13: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
x_0 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(a0.clone());
{ let __nm_s = x_0;
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
r_13 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = v_1;
match &*__nm_s.v {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_2 = __f0.clone();
t_3 = __nm_seq(&*(v_2), &*(a1));
if (t_3) != 0 {
t_4 = a0.f_1.clone();
t_5 = Big::S(1i64);
t_6 = __nm_badd(t_4, t_5);
t_7 = Tstrata_kernel_model_core_tenant_rule_language_Parser { f_1: t_6, ..a0 };
r_8 = Tstd_Tuple2_ba8de39a { f_0: 1u8, f_1: t_7 };
} else {
r_8 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
r_12 = r_8;
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_9 = __f0.clone();
r_12 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_10 = __f0.clone();
r_12 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_11 = __f0.clone();
r_12 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
return r_13;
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_34350459(mut a0: Tstd_Option_2ae9e396) -> u8 {
let mut v_0: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: u8 = 0u8;
let mut v_13: i64 = 0i64;
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = v_0;
match &*__nm_s.v {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_1 = __f0.clone();
t_2 = Arc::new(Vec::<Arc<str>>::new());
t_3 = { let mut __t = t_2; let __v = Arc::<str>::from("or"); __nm_push("strata.kernel.model_core.tenant_rule_language.ends_operand", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::<str>::from("and"); __nm_push("strata.kernel.model_core.tenant_rule_language.ends_operand", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::<str>::from("not"); __nm_push("strata.kernel.model_core.tenant_rule_language.ends_operand", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::<str>::from("in"); __nm_push("strata.kernel.model_core.tenant_rule_language.ends_operand", &mut __t, __v); __t };
t_7 = 0u8;
t_9 = 0u64;
t_10 = (t_6.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.ends_operand");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_6[__nm_ix(t_9)].clone();
t_12 = __nm_seq(&*(t_8), &*(v_1.clone()));
t_7 = ((t_7) | (t_12));
t_9 = (t_9).wrapping_add(1u64);
}
r_18 = ((t_7) ^ (1u8));
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_13 = __f0.clone();
r_18 = 1u8;
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_14 = __f0.clone();
r_18 = 1u8;
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_15 = __f0.clone();
t_16 = __nm_seq(&*(v_15.clone()), &*(Arc::<str>::from(")")));
t_17 = __nm_seq(&*(v_15), &*(Arc::<str>::from("]")));
r_18 = ((t_16) | (t_17));
}
_ => {
__nm_trap();
}
}
}
r_19 = r_18;
}
_ => {
__nm_trap();
}
}
}
return r_19;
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_3dcb459a(mut a0: Arc<str>) -> Tstrata_types_Result_fe8fc072 {
let mut x_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
x_0 = k_std_str_chars_34ebed42(a0);
x_1 = __nm_bofu((((x_0.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = Arc::new(Vec::<Tstrata_kernel_model_core_tenant_rule_language_Token>::new());
return k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u(x_1, x_0, t_2, t_3);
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_4eee708b(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_97668a25 {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut r_8: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = a0.f_0.clone();
t_2 = __nm_bofu((((t_1.len() as u64)) as u128));
t_3 = __nm_blt(t_0, t_2);
if (t_3) != 0 {
t_4 = a0.f_0.clone();
t_5 = a0.f_1.clone();
t_6 = __nm_bofu((((t_4.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.next", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = t_4[__nm_ix(((__nm_btos(t_5)) as u64))].clone();
r_8 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C1(t_7)) };
} else {
r_8 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C0) };
}
t_9 = a0.f_0.clone();
t_10 = a0.f_1.clone();
t_11 = Big::S(1i64);
t_12 = __nm_badd(t_10, t_11);
t_13 = Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: t_9, f_1: t_12 };
return Tstd_Tuple2_97668a25 { f_0: r_8, f_1: t_13 };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_54a29b73(mut a0: Arc<str>) -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_4: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_5: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_7: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_8: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut v_9: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut r_20: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut r_22: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_3dcb459a(a0.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fe8fc072::C0(__f0) => {
v_1 = __f0.clone();
t_2 = Big::S(0i64);
t_3 = Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: v_1, f_1: t_2 };
t_4 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_3);
t_5 = t_4.f_0.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_6 = __f0.clone();
t_7 = t_4.f_1.clone();
t_8 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
r_15 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_6)) };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_9 = __f0.clone();
t_10 = k_strata_kernel_debug_model_core_tenant_ru_eb124835(v_9);
t_11 = __nm_cat(&*(Arc::<str>::from("unexpected ")), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(" after the expression in ")));
t_13 = k_strata_kernel_debug_str_366768f8(a0);
t_14 = __nm_cat(&*(t_12), &*(t_13));
r_15 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_14)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_15;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_16 = __f0.clone();
t_17 = __nm_cat(&*(v_16), &*(Arc::<str>::from(" in ")));
t_18 = k_strata_kernel_debug_str_366768f8(a0);
t_19 = __nm_cat(&*(t_17), &*(t_18));
r_20 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_19)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_20;
}
__nm_Tstrata_types_Result_fe8fc072::C1(__f0) => {
v_21 = __f0.clone();
r_22 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_21)) };
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_5686ac61_u(mut a0: Arc<Vec<u32>>, mut a1: Big, mut a2: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: u32 = 0u32;
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: u32 = 0u32;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u32 = 0u32;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut r_18: Big = Big::default();
let mut r_19: Big = Big::default();
let mut tcp_a0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Big = Big::default();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop0");
t_0 = __nm_blt(a2.clone(), a1.clone());
if (t_0) != 0 {
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_1, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_3 = k_std_char_is_ascii_alnum_1395ebdd(t_2);
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_4, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_6 = k_std_char_code_b1b749bb(t_5);
t_7 = Big::S(95i64);
t_8 = __nm_beq(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_9, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_11 = k_std_char_code_b1b749bb(t_10);
t_12 = Big::S(36i64);
t_13 = __nm_beq(t_11, t_12);
t_14 = ((t_8) | (t_13));
t_15 = ((t_3) | (t_14));
if (t_15) != 0 {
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(mut a0: Tstrata_types_Shape, mut a1: Arc<Vec<Tstrata_types_Shape>>, mut a2: Arc<str>) -> Tstrata_types_Result_6525f067 {
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_1 = k_strata_types_Shape_eq_003b5d33_u(a0.clone(), t_0);
t_2 = 0u8;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.expect");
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
r_13 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_9 = __nm_cat(&*(a2), &*(Arc::<str>::from(" does not accept a ")));
t_10 = k_strata_kernel_debug_types_Shape_d236c0b5(a0);
t_11 = __nm_cat(&*(t_9), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(" operand")));
r_13 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_12)) };
}
return r_13;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u(mut a0: Big, mut a1: Arc<Vec<u32>>, mut a2: Big, mut a3: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>) -> Tstrata_types_Result_fe8fc072 {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut x_2: u32 = 0u32;
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut t_17: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Big = Big::default();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_23: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_24: Big = Big::default();
let mut t_25: u32 = 0u32;
let mut t_26: Big = Big::default();
let mut t_27: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_31: u8 = 0u8;
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u32 = 0u32;
let mut r_41: u8 = 0u8;
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u8 = 0u8;
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut r_50: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_51: u8 = 0u8;
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut x_58: Big = Big::default();
let mut t_59: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Big = Big::default();
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut t_65: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_66: Big = Big::default();
let mut t_67: u32 = 0u32;
let mut t_68: Big = Big::default();
let mut t_69: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut x_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Big = Big::default();
let mut t_73: u8 = 0u8;
let mut t_74: Big = Big::default();
let mut r_75: Big = Big::default();
let mut t_76: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: u32 = 0u32;
let mut t_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut x_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: u8 = 0u8;
let mut r_93: Big = Big::default();
let mut x_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut t_97: u8 = 0u8;
let mut t_98: Big = Big::default();
let mut t_99: u8 = 0u8;
let mut t_100: u8 = 0u8;
let mut t_101: i64 = 0i64;
let mut t_102: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_103: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut r_105: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut t_106: Big = Big::default();
let mut t_107: u8 = 0u8;
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut t_110: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut v_111: Tstd_Tuple2_95bd9b77 = Tstd_Tuple2_95bd9b77::__nm_zero();
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut t_114: Big = Big::default();
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_117: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut v_118: Arc<str> = Arc::<str>::from("");
let mut r_119: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut t_120: Big = Big::default();
let mut t_121: Big = Big::default();
let mut t_122: u8 = 0u8;
let mut t_123: Big = Big::default();
let mut r_124: Big = Big::default();
let mut t_125: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Big = Big::default();
let mut t_128: u64 = 0u64;
let mut t_129: u64 = 0u64;
let mut t_131: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_132: Big = Big::default();
let mut t_133: u32 = 0u32;
let mut t_134: Big = Big::default();
let mut t_135: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut x_137: Arc<str> = Arc::<str>::from("");
let mut t_138: u8 = 0u8;
let mut t_139: Big = Big::default();
let mut t_140: Big = Big::default();
let mut t_141: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_142: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_143: u8 = 0u8;
let mut t_144: Big = Big::default();
let mut t_145: Big = Big::default();
let mut t_146: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_147: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_148: u8 = 0u8;
let mut t_149: Big = Big::default();
let mut t_150: Big = Big::default();
let mut t_151: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_152: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_153: u8 = 0u8;
let mut t_154: Big = Big::default();
let mut t_155: Big = Big::default();
let mut t_156: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_157: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_158: u8 = 0u8;
let mut t_159: Big = Big::default();
let mut t_160: Big = Big::default();
let mut t_161: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_162: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_163: u8 = 0u8;
let mut t_164: Big = Big::default();
let mut t_165: Big = Big::default();
let mut t_166: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_167: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_168: u8 = 0u8;
let mut t_169: Big = Big::default();
let mut t_170: Big = Big::default();
let mut t_171: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_172: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_173: u8 = 0u8;
let mut t_174: Big = Big::default();
let mut t_175: Big = Big::default();
let mut t_176: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_177: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_178: u8 = 0u8;
let mut t_179: Big = Big::default();
let mut t_180: Big = Big::default();
let mut t_181: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_182: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_183: u8 = 0u8;
let mut t_184: Big = Big::default();
let mut t_185: Big = Big::default();
let mut t_186: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_187: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_188: u8 = 0u8;
let mut t_189: Big = Big::default();
let mut t_190: Big = Big::default();
let mut t_191: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_192: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_193: u8 = 0u8;
let mut t_194: Big = Big::default();
let mut t_195: Big = Big::default();
let mut t_196: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_197: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_198: u8 = 0u8;
let mut t_199: Big = Big::default();
let mut t_200: Big = Big::default();
let mut t_201: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_202: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_203: u8 = 0u8;
let mut t_204: Big = Big::default();
let mut t_205: Big = Big::default();
let mut t_206: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_207: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_208: u8 = 0u8;
let mut t_209: Big = Big::default();
let mut t_210: Big = Big::default();
let mut t_211: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_212: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut r_215: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_216: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_217: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_218: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_219: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_220: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_221: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_222: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_223: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_224: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_225: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_226: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_227: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_228: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_229: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_230: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_231: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_232: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_233: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_234: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut tcp_a0: Big = Big::default();
let mut tcp_a1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut tcp_a2: Big = Big::default();
let mut tcp_a3: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
t_0 = __nm_blt(a2.clone(), a0.clone());
if (t_0) != 0 {
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_1, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_2 = a1[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
x_3 = k_std_char_code_b1b749bb(x_2);
t_4 = k_std_char_is_whitespace_b1bb973e(x_2);
if (t_4) != 0 {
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
t_7 = k_std_char_is_ascii_alpha_1e6d8fbc(x_2);
t_8 = Big::S(95i64);
t_9 = __nm_beq(x_3.clone(), t_8);
t_10 = Big::S(36i64);
t_11 = __nm_beq(x_3.clone(), t_10);
t_12 = ((t_9) | (t_11));
t_13 = ((t_7) | (t_12));
if (t_13) != 0 {
t_14 = Big::S(1i64);
t_15 = __nm_badd(a2.clone(), t_14);
x_16 = k_strata_kernel_model_core_tenant_rule_lan_5686ac61_u(a1.clone(), a0.clone(), t_15);
t_17 = k_std_array_range_b5e8a0dd_u(a2, x_16.clone());
t_18 = Arc::<str>::from("");
t_20 = 0u64;
t_21 = (t_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_17[__nm_ix(t_20)].clone();
t_23 = Arc::new(Vec::<Big>::new());
t_24 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_24, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_25 = a1[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
t_26 = k_std_char_code_b1b749bb(t_25);
t_27 = { let mut __t = t_23; let __v = t_26; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
t_28 = k_std_unicode_encode_7dd1ca56(t_27);
t_18 = __nm_cat(&*(t_18), &*(t_28));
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
t_31 = k_std_char_is_ascii_digit_17c11b4a(x_2);
t_32 = Big::S(45i64);
t_33 = __nm_beq(x_3.clone(), t_32);
t_34 = Big::S(1i64);
t_35 = __nm_badd(a2.clone(), t_34);
t_36 = __nm_blt(t_35, a0.clone());
if (t_36) != 0 {
t_37 = Big::S(1i64);
t_38 = __nm_badd(a2.clone(), t_37);
t_39 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_38.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_40 = a1[__nm_ix(((__nm_btos(t_38)) as u64))].clone();
r_41 = k_std_char_is_ascii_digit_17c11b4a(t_40);
} else {
r_41 = 0u8;
}
t_42 = Big::S(0i64);
t_43 = __nm_bofu((((a3.len() as u64)) as u128));
t_44 = __nm_blt(t_42, t_43);
if (t_44) != 0 {
t_45 = __nm_bofu((((a3.len() as u64)) as u128));
t_46 = Big::S(1i64);
t_47 = __nm_bsub(t_45, t_46);
t_48 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_47.clone(), Big::S(0i64))) | (__nm_ble(t_48, t_47.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_49 = a3[__nm_ix(((__nm_btos(t_47)) as u64))].clone();
r_50 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C1(t_49)) };
} else {
r_50 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C0) };
}
t_51 = k_strata_kernel_model_core_tenant_rule_lan_34350459(r_50);
t_52 = ((t_51) ^ (1u8));
t_53 = ((r_41) & (t_52));
t_54 = ((t_33) & (t_53));
t_55 = ((t_31) | (t_54));
if (t_55) != 0 {
t_56 = Big::S(1i64);
t_57 = __nm_badd(a2.clone(), t_56);
x_58 = k_strata_kernel_model_core_tenant_rule_lan_aa42b699_u(a1.clone(), a0.clone(), t_57);
t_59 = k_std_array_range_b5e8a0dd_u(a2.clone(), x_58.clone());
t_60 = Arc::<str>::from("");
t_62 = 0u64;
t_63 = (t_59.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = t_59[__nm_ix(t_62)].clone();
t_65 = Arc::new(Vec::<Big>::new());
t_66 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_61.clone(), Big::S(0i64))) | (__nm_ble(t_66, t_61.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_67 = a1[__nm_ix(((__nm_btos(t_61)) as u64))].clone();
t_68 = k_std_char_code_b1b749bb(t_67);
t_69 = { let mut __t = t_65; let __v = t_68; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
t_70 = k_std_unicode_encode_7dd1ca56(t_69);
t_60 = __nm_cat(&*(t_60), &*(t_70));
t_62 = (t_62).wrapping_add(1u64);
}
x_71 = t_60;
t_72 = Big::S(45i64);
t_73 = __nm_beq(x_3.clone(), t_72);
if (t_73) != 0 {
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
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = t_76[__nm_ix(t_80)].clone();
t_83 = Big::S(10i64);
t_84 = __nm_bmul(t_78, t_83);
t_85 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_79.clone(), Big::S(0i64))) | (__nm_ble(t_85, t_79.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*(Arc::<str>::from("array: out of bounds")));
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
t_95 = __nm_blit("9223372036854775808");
t_96 = __nm_bneg(t_95);
t_97 = __nm_ble(t_96, x_94.clone());
t_98 = Big::S(9223372036854775807i64);
t_99 = __nm_ble(x_94.clone(), t_98);
t_100 = ((t_97) & (t_99));
if (t_100) != 0 {
if (((__nm_blt(x_94.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_94.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_101 = ((__nm_btos(x_94)) as i64);
t_102 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(t_101)) };
t_103 = { let mut __t = a3; let __v = t_102; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = x_58;
tcp_a3 = t_103;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_104 = __nm_cat(&*(Arc::<str>::from("number out of range: ")), &*(x_71));
r_105 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C1(t_104)) };
}
r_231 = r_105;
} else {
t_106 = Big::S(39i64);
t_107 = __nm_beq(x_3, t_106);
if (t_107) != 0 {
t_108 = Big::S(1i64);
t_109 = __nm_badd(a2, t_108);
t_110 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u(a1.clone(), a0.clone(), t_109, Arc::<str>::from(""));
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstrata_types_Result_30827ff8::C0(__f0) => {
v_111 = __f0.clone();
t_112 = v_111.f_0.clone();
t_113 = Big::S(1i64);
t_114 = __nm_badd(t_112, t_113);
t_115 = v_111.f_1.clone();
t_116 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(t_115)) };
t_117 = { let mut __t = a3; let __v = t_116; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_114;
tcp_a3 = t_117;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Result_30827ff8::C1(__f0) => {
v_118 = __f0.clone();
r_119 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C1(v_118)) };
}
_ => {
__nm_trap();
}
}
}
r_230 = r_119;
} else {
t_120 = Big::S(2i64);
t_121 = __nm_badd(a2.clone(), t_120);
t_122 = __nm_blt(t_121, a0.clone());
if (t_122) != 0 {
t_123 = Big::S(2i64);
r_124 = __nm_badd(a2.clone(), t_123);
} else {
r_124 = a0.clone();
}
t_125 = k_std_array_range_b5e8a0dd_u(a2.clone(), r_124);
t_126 = Arc::<str>::from("");
t_128 = 0u64;
t_129 = (t_125.len() as u64);
'l_L_130: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
if ((((t_128) >= (t_129)) as u8)) != 0 {
break 'l_L_130;
} else {
}
t_127 = t_125[__nm_ix(t_128)].clone();
t_131 = Arc::new(Vec::<Big>::new());
t_132 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_127.clone(), Big::S(0i64))) | (__nm_ble(t_132, t_127.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_133 = a1[__nm_ix(((__nm_btos(t_127)) as u64))].clone();
t_134 = k_std_char_code_b1b749bb(t_133);
t_135 = { let mut __t = t_131; let __v = t_134; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
t_136 = k_std_unicode_encode_7dd1ca56(t_135);
t_126 = __nm_cat(&*(t_126), &*(t_136));
t_128 = (t_128).wrapping_add(1u64);
}
x_137 = t_126;
t_138 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from("=="));
if (t_138) != 0 {
t_139 = Big::S(2i64);
t_140 = __nm_badd(a2, t_139);
t_141 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from("=="))) };
t_142 = { let mut __t = a3; let __v = t_141; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_140;
tcp_a3 = t_142;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_143 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from("!="));
if (t_143) != 0 {
t_144 = Big::S(2i64);
t_145 = __nm_badd(a2, t_144);
t_146 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from("!="))) };
t_147 = { let mut __t = a3; let __v = t_146; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_145;
tcp_a3 = t_147;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_148 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from("<="));
if (t_148) != 0 {
t_149 = Big::S(2i64);
t_150 = __nm_badd(a2, t_149);
t_151 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from("<="))) };
t_152 = { let mut __t = a3; let __v = t_151; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_150;
tcp_a3 = t_152;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_153 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from(">="));
if (t_153) != 0 {
t_154 = Big::S(2i64);
t_155 = __nm_badd(a2, t_154);
t_156 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from(">="))) };
t_157 = { let mut __t = a3; let __v = t_156; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_155;
tcp_a3 = t_157;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_158 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from("<"));
if (t_158) != 0 {
t_159 = Big::S(1i64);
t_160 = __nm_badd(a2, t_159);
t_161 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from("<"))) };
t_162 = { let mut __t = a3; let __v = t_161; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_160;
tcp_a3 = t_162;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_163 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from(">"));
if (t_163) != 0 {
t_164 = Big::S(1i64);
t_165 = __nm_badd(a2, t_164);
t_166 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from(">"))) };
t_167 = { let mut __t = a3; let __v = t_166; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_165;
tcp_a3 = t_167;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_168 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from("+"));
if (t_168) != 0 {
t_169 = Big::S(1i64);
t_170 = __nm_badd(a2, t_169);
t_171 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from("+"))) };
t_172 = { let mut __t = a3; let __v = t_171; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_170;
tcp_a3 = t_172;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_173 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from("-"));
if (t_173) != 0 {
t_174 = Big::S(1i64);
t_175 = __nm_badd(a2, t_174);
t_176 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from("-"))) };
t_177 = { let mut __t = a3; let __v = t_176; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_175;
tcp_a3 = t_177;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_178 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from("*"));
if (t_178) != 0 {
t_179 = Big::S(1i64);
t_180 = __nm_badd(a2, t_179);
t_181 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from("*"))) };
t_182 = { let mut __t = a3; let __v = t_181; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_180;
tcp_a3 = t_182;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_183 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from("("));
if (t_183) != 0 {
t_184 = Big::S(1i64);
t_185 = __nm_badd(a2, t_184);
t_186 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from("("))) };
t_187 = { let mut __t = a3; let __v = t_186; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_185;
tcp_a3 = t_187;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_188 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from(")"));
if (t_188) != 0 {
t_189 = Big::S(1i64);
t_190 = __nm_badd(a2, t_189);
t_191 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from(")"))) };
t_192 = { let mut __t = a3; let __v = t_191; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_190;
tcp_a3 = t_192;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_193 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from("["));
if (t_193) != 0 {
t_194 = Big::S(1i64);
t_195 = __nm_badd(a2, t_194);
t_196 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from("["))) };
t_197 = { let mut __t = a3; let __v = t_196; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_195;
tcp_a3 = t_197;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_198 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from("]"));
if (t_198) != 0 {
t_199 = Big::S(1i64);
t_200 = __nm_badd(a2, t_199);
t_201 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from("]"))) };
t_202 = { let mut __t = a3; let __v = t_201; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_200;
tcp_a3 = t_202;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_203 = k_std_str_starts_with_27c40306_u(x_137.clone(), Arc::<str>::from(","));
if (t_203) != 0 {
t_204 = Big::S(1i64);
t_205 = __nm_badd(a2, t_204);
t_206 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from(","))) };
t_207 = { let mut __t = a3; let __v = t_206; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_205;
tcp_a3 = t_207;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_208 = k_std_str_starts_with_27c40306_u(x_137, Arc::<str>::from("."));
if (t_208) != 0 {
t_209 = Big::S(1i64);
t_210 = __nm_badd(a2, t_209);
t_211 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::<str>::from("."))) };
t_212 = { let mut __t = a3; let __v = t_211; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_210;
tcp_a3 = t_212;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_213 = k_strata_kernel_debug_char_094ea685(x_2);
t_214 = __nm_cat(&*(Arc::<str>::from("unexpected character ")), &*(t_213));
r_215 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C1(t_214)) };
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
}
r_232 = r_231;
}
r_233 = r_232;
}
r_234 = r_233;
} else {
r_234 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C0(a3)) };
}
return r_234;
}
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser, mut a1: Arc<str>) -> Tstd_Tuple2_ba8de39a {
let mut x_0: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut v_1: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_11: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut r_12: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut r_13: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
x_0 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(a0.clone());
{ let __nm_s = x_0;
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
r_13 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = v_1;
match &*__nm_s.v {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_2 = __f0.clone();
r_12 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_3 = __f0.clone();
r_12 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_4 = __f0.clone();
r_12 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_5 = __f0.clone();
t_6 = __nm_seq(&*(v_5), &*(a1));
if (t_6) != 0 {
t_7 = a0.f_1.clone();
t_8 = Big::S(1i64);
t_9 = __nm_badd(t_7, t_8);
t_10 = Tstrata_kernel_model_core_tenant_rule_language_Parser { f_1: t_9, ..a0 };
r_11 = Tstd_Tuple2_ba8de39a { f_0: 1u8, f_1: t_10 };
} else {
r_11 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
r_12 = r_11;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_9bdd9158 {
let mut x_0: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_1: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_2: u8 = 0u8;
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut x_4: Tstd_Tuple2_97668a25 = Tstd_Tuple2_97668a25::__nm_zero();
let mut t_5: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>);
let mut t_7: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut t_11: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_12: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>);
let mut t_15: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut t_19: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_20: i64 = 0i64;
let mut t_21: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut x_22: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_23: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_24: u8 = 0u8;
let mut t_25: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut t_26: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut t_29: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_30: Tstd_Tuple2_9bdd9158 = Tstd_Tuple2_9bdd9158::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>);
let mut t_33: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut t_37: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>);
let mut t_40: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut t_44: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_45: Tstd_Tuple2_9bdd9158 = Tstd_Tuple2_9bdd9158::__nm_zero();
let mut r_46: Tstd_Tuple2_9bdd9158 = Tstd_Tuple2_9bdd9158::__nm_zero();
let mut v_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut t_49: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_50: Tstd_Tuple2_9bdd9158 = Tstd_Tuple2_9bdd9158::__nm_zero();
x_0 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(a0, Arc::<str>::from("("));
t_1 = x_0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_2 = __f0.clone();
t_3 = x_0.f_1.clone();
x_4 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b(t_3);
t_5 = x_4.f_0.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
t_6 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>) };
t_7 = x_4.f_0.clone();
t_8 = k_strata_kernel_debug_option_ebf99868_u(t_6, t_7);
t_9 = __nm_cat(&*(Arc::<str>::from("expected a number, found ")), &*(t_8));
t_10 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(t_9)) };
t_11 = x_4.f_1.clone();
r_46 = Tstd_Tuple2_9bdd9158 { f_0: t_10, f_1: t_11 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_12 = __f0.clone();
{ let __nm_s = v_12;
match &*__nm_s.v {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_13 = __f0.clone();
t_14 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>) };
t_15 = x_4.f_0.clone();
t_16 = k_strata_kernel_debug_option_ebf99868_u(t_14, t_15);
t_17 = __nm_cat(&*(Arc::<str>::from("expected a number, found ")), &*(t_16));
t_18 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(t_17)) };
t_19 = x_4.f_1.clone();
r_45 = Tstd_Tuple2_9bdd9158 { f_0: t_18, f_1: t_19 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_20 = __f0.clone();
t_21 = x_4.f_1.clone();
x_22 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_21, Arc::<str>::from(")"));
t_23 = x_22.f_0.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_24 = __f0.clone();
t_25 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C0(v_20)) };
t_26 = x_22.f_1.clone();
r_30 = Tstd_Tuple2_9bdd9158 { f_0: t_25, f_1: t_26 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_27 = __f0.clone();
t_28 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(v_27)) };
t_29 = x_22.f_1.clone();
r_30 = Tstd_Tuple2_9bdd9158 { f_0: t_28, f_1: t_29 };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_30;
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_31 = __f0.clone();
t_32 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>) };
t_33 = x_4.f_0.clone();
t_34 = k_strata_kernel_debug_option_ebf99868_u(t_32, t_33);
t_35 = __nm_cat(&*(Arc::<str>::from("expected a number, found ")), &*(t_34));
t_36 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(t_35)) };
t_37 = x_4.f_1.clone();
r_45 = Tstd_Tuple2_9bdd9158 { f_0: t_36, f_1: t_37 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_38 = __f0.clone();
t_39 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>) };
t_40 = x_4.f_0.clone();
t_41 = k_strata_kernel_debug_option_ebf99868_u(t_39, t_40);
t_42 = __nm_cat(&*(Arc::<str>::from("expected a number, found ")), &*(t_41));
t_43 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(t_42)) };
t_44 = x_4.f_1.clone();
r_45 = Tstd_Tuple2_9bdd9158 { f_0: t_43, f_1: t_44 };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
r_50 = r_46;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_47 = __f0.clone();
t_48 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(v_47)) };
t_49 = x_0.f_1.clone();
r_50 = Tstd_Tuple2_9bdd9158 { f_0: t_48, f_1: t_49 };
}
_ => {
__nm_trap();
}
}
}
return r_50;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser, mut a1: Arc<str>) -> Tstd_Tuple2_39acfd07 {
let mut x_0: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>);
let mut t_8: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_9: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_13: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_14: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
x_0 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a0, a1.clone());
t_1 = x_0.f_0.clone();
if (t_1) != 0 {
t_2 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_3 = x_0.f_1.clone();
r_14 = Tstd_Tuple2_39acfd07 { f_0: t_2, f_1: t_3 };
} else {
t_4 = k_strata_kernel_debug_str_366768f8(a1);
t_5 = __nm_cat(&*(Arc::<str>::from("expected ")), &*(t_4));
t_6 = __nm_cat(&*(t_5), &*(Arc::<str>::from(", found ")));
t_7 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>) };
t_8 = x_0.f_1.clone();
t_9 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(t_8);
t_10 = k_strata_kernel_debug_option_ebf99868_u(t_7, t_9);
t_11 = __nm_cat(&*(t_6), &*(t_10));
t_12 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_11)) };
t_13 = x_0.f_1.clone();
r_14 = Tstd_Tuple2_39acfd07 { f_0: t_12, f_1: t_13 };
}
return r_14;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_78636de6(mut a0: Tstrata_types_Value) -> Tstrata_types_Shape {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0.clone();
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_87621417(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_1: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_6: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_7: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(a0);
t_1 = t_0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_2 = __f0.clone();
t_3 = t_0.f_1.clone();
r_7 = k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u(v_2, t_3);
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_4 = __f0.clone();
t_5 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_4)) };
t_6 = t_0.f_1.clone();
r_7 = Tstd_Tuple2_47d36745 { f_0: t_5, f_1: t_6 };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_8b60def1(mut a0: u32) -> u8 {
return k_std_char_is_emoji_b0a07d4f(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_8d466fb3(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_1: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_5: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_8: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_9: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(a0);
t_1 = t_0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_2 = __f0.clone();
t_3 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_4 = { let mut __t = t_3; let __v = v_2; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_1", &mut __t, __v); __t };
t_5 = t_0.f_1.clone();
r_9 = k_strata_kernel_model_core_tenant_rule_lan_ab6e16ed_u(t_4, t_5);
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_6 = __f0.clone();
t_7 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_6)) };
t_8 = t_0.f_1.clone();
r_9 = Tstd_Tuple2_47d36745 { f_0: t_7, f_1: t_8 };
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_97668a25 = Tstd_Tuple2_97668a25::__nm_zero();
let mut t_1: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>);
let mut t_3: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_7: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_8: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_13: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_14: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_18: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_19: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_23: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_24: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_27: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_28: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_29: u8 = 0u8;
let mut t_30: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_31: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut t_32: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_35: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_36: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_39: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_40: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_43: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_44: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_45: u8 = 0u8;
let mut t_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_47: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_48: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_49: u8 = 0u8;
let mut t_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_51: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_52: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_53: u8 = 0u8;
let mut t_54: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_55: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_56: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_57: u8 = 0u8;
let mut t_58: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_59: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut t_60: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_Result_6609bc17 = Tstrata_types_Result_6609bc17::__nm_zero();
let mut v_63: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_64: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_65: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_66: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_67: u8 = 0u8;
let mut t_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_69: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_70: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_73: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_74: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_75: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_78: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_79: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_82: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_83: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_86: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_87: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_88: u8 = 0u8;
let mut t_89: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_90: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_91: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_92: u8 = 0u8;
let mut t_93: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_94: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut t_95: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_98: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_99: u8 = 0u8;
let mut t_100: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_101: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut t_102: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_106: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_107: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_110: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_111: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_112: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_114: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_115: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_116: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_119: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_120: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_123: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_124: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_125: u8 = 0u8;
let mut t_126: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_127: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_128: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_129: u8 = 0u8;
let mut t_130: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_131: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut t_132: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_135: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_136: u8 = 0u8;
let mut t_137: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_138: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut t_139: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_143: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_144: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_147: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_148: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_149: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_151: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_152: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_153: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_156: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_157: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_160: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_161: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_162: u8 = 0u8;
let mut t_163: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_164: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_165: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_166: u8 = 0u8;
let mut t_167: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_168: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut t_169: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_172: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_173: u8 = 0u8;
let mut t_174: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_175: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut t_176: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_179: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_180: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_181: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_184: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_185: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_186: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_187: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_188: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_189: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_190: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_193: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_194: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_197: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_198: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_199: u8 = 0u8;
let mut t_200: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_201: Tstd_Tuple2_9bdd9158 = Tstd_Tuple2_9bdd9158::__nm_zero();
let mut t_202: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut v_203: i64 = 0i64;
let mut t_204: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_205: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_206: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_207: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_210: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_211: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_212: u8 = 0u8;
let mut t_213: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_214: Tstd_Tuple2_9bdd9158 = Tstd_Tuple2_9bdd9158::__nm_zero();
let mut t_215: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut v_216: i64 = 0i64;
let mut t_217: u8 = 0u8;
let mut t_218: Big = Big::default();
let mut t_219: u64 = 0u64;
let mut t_220: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_221: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_222: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_223: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_224: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_225: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_226: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_227: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_230: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_231: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_232: u8 = 0u8;
let mut t_233: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_234: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_235: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_236: u8 = 0u8;
let mut t_237: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_238: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_239: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_240: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_241: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_242: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_243: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_244: u8 = 0u8;
let mut t_245: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_246: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_247: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_250: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_251: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_254: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_255: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_258: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_259: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_260: u8 = 0u8;
let mut t_261: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_262: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_263: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_264: u8 = 0u8;
let mut t_265: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_266: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_267: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_268: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_269: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_270: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_271: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_272: u8 = 0u8;
let mut t_273: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_274: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_275: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_278: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_279: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_282: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_283: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_284: Arc<str> = Arc::<str>::from("");
let mut t_285: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_286: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_287: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_288: u8 = 0u8;
let mut t_289: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_290: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_291: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_292: u8 = 0u8;
let mut t_293: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_294: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_295: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_296: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_297: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_298: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_299: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_300: u8 = 0u8;
let mut t_301: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_302: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_303: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_306: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_307: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_310: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_311: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_314: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_315: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_316: u8 = 0u8;
let mut t_317: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_318: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_319: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_320: u8 = 0u8;
let mut t_321: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_322: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_323: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_324: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_325: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_326: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_327: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_328: u8 = 0u8;
let mut t_329: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_330: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_331: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_332: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_333: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_334: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_335: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_336: u8 = 0u8;
let mut t_337: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_338: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_339: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_342: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_343: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_344: Arc<str> = Arc::<str>::from("");
let mut t_345: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_346: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_347: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_350: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_351: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_352: Arc<str> = Arc::<str>::from("");
let mut t_353: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_354: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_355: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_356: Arc<str> = Arc::<str>::from("");
let mut t_357: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_358: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_359: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_360: u8 = 0u8;
let mut t_361: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_362: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_363: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_364: u8 = 0u8;
let mut t_365: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_366: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_367: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_368: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_369: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_370: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_371: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_372: u8 = 0u8;
let mut t_373: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_374: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_375: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_376: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_377: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_378: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_379: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_380: u8 = 0u8;
let mut t_381: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_382: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_383: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_384: Arc<str> = Arc::<str>::from("");
let mut t_385: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_386: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_387: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_388: Arc<str> = Arc::<str>::from("");
let mut t_389: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_390: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_391: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_392: Arc<str> = Arc::<str>::from("");
let mut t_393: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_394: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_395: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_396: Arc<str> = Arc::<str>::from("");
let mut t_397: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_398: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_399: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_402: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_403: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_404: u8 = 0u8;
let mut t_405: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_406: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_407: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_408: u8 = 0u8;
let mut t_409: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_410: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_411: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_412: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_413: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_414: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_415: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_416: u8 = 0u8;
let mut t_417: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_418: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_419: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_420: Arc<str> = Arc::<str>::from("");
let mut t_421: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_422: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_423: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_424: Arc<str> = Arc::<str>::from("");
let mut t_425: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_426: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_427: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_428: Arc<str> = Arc::<str>::from("");
let mut t_429: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_430: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_431: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_432: u8 = 0u8;
let mut t_433: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_434: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_435: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_436: u8 = 0u8;
let mut t_437: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_438: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_439: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_440: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_441: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_442: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_443: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_444: u8 = 0u8;
let mut t_445: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_446: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_447: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_448: Arc<str> = Arc::<str>::from("");
let mut t_449: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_450: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_451: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_452: Arc<str> = Arc::<str>::from("");
let mut t_453: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_454: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_455: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_456: Arc<str> = Arc::<str>::from("");
let mut t_457: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_458: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_459: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_460: u8 = 0u8;
let mut t_461: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_462: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_463: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_464: u8 = 0u8;
let mut t_465: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_466: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_467: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_468: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_469: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_470: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_471: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_472: u8 = 0u8;
let mut t_473: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_474: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_475: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_476: Arc<str> = Arc::<str>::from("");
let mut t_477: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_478: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_479: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_480: Arc<str> = Arc::<str>::from("");
let mut t_481: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_482: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_483: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_484: Arc<str> = Arc::<str>::from("");
let mut t_485: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_486: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_487: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_488: u8 = 0u8;
let mut t_489: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_490: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_491: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_492: u8 = 0u8;
let mut t_493: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_494: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_495: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_496: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_497: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_498: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_499: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_500: u8 = 0u8;
let mut t_501: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_502: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_503: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_504: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_505: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_506: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_507: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_508: u8 = 0u8;
let mut t_509: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_510: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_511: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_512: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_513: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_514: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_515: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_516: u8 = 0u8;
let mut t_517: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_518: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_519: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_520: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_521: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_522: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_523: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_524: u8 = 0u8;
let mut t_525: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_526: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_527: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_528: Arc<str> = Arc::<str>::from("");
let mut t_529: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_530: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_531: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_532: Arc<str> = Arc::<str>::from("");
let mut t_533: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_534: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_535: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_536: Arc<str> = Arc::<str>::from("");
let mut t_537: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_538: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_539: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_540: Arc<str> = Arc::<str>::from("");
let mut t_541: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_542: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_543: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_544: Arc<str> = Arc::<str>::from("");
let mut t_545: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_546: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_547: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_548: Arc<str> = Arc::<str>::from("");
let mut t_549: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_550: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_551: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_552: Arc<str> = Arc::<str>::from("");
let mut t_553: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_554: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_555: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_556: Arc<str> = Arc::<str>::from("");
let mut t_557: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_558: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_559: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_560: Arc<str> = Arc::<str>::from("");
let mut t_561: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_562: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_563: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_564: u8 = 0u8;
let mut t_565: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_566: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_567: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_568: u8 = 0u8;
let mut t_569: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_570: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_571: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_572: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_573: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_574: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_575: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_576: u8 = 0u8;
let mut t_577: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_578: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_579: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_580: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_581: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_582: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_583: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_584: u8 = 0u8;
let mut t_585: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_586: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_587: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_588: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_589: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_590: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_591: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_592: u8 = 0u8;
let mut t_593: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_594: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_595: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_596: Arc<str> = Arc::<str>::from("");
let mut t_597: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_598: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_599: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_600: Arc<str> = Arc::<str>::from("");
let mut t_601: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_602: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_603: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_604: Arc<str> = Arc::<str>::from("");
let mut t_605: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_606: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_607: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_608: Arc<str> = Arc::<str>::from("");
let mut t_609: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_610: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_611: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_612: Arc<str> = Arc::<str>::from("");
let mut t_613: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_614: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_615: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_616: Arc<str> = Arc::<str>::from("");
let mut t_617: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_618: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_619: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_620: Arc<str> = Arc::<str>::from("");
let mut t_621: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_622: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_623: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_624: u8 = 0u8;
let mut t_625: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_626: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_627: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_628: u8 = 0u8;
let mut t_629: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_630: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_631: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_632: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_633: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_634: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_635: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_636: u8 = 0u8;
let mut t_637: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_638: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_639: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_640: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_641: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_642: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_643: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_644: u8 = 0u8;
let mut t_645: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_646: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_647: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_648: Arc<str> = Arc::<str>::from("");
let mut t_649: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_650: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_651: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_652: Arc<str> = Arc::<str>::from("");
let mut t_653: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_654: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_655: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_656: Arc<str> = Arc::<str>::from("");
let mut t_657: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_658: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_659: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_660: Arc<str> = Arc::<str>::from("");
let mut t_661: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_662: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_663: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_664: Arc<str> = Arc::<str>::from("");
let mut t_665: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_666: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_667: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_668: u8 = 0u8;
let mut t_669: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_670: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_671: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_672: u8 = 0u8;
let mut t_673: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_674: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_675: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_676: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_677: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_678: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_679: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_680: u8 = 0u8;
let mut t_681: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut t_682: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_683: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_684: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_685: Arc<str> = Arc::<str>::from("");
let mut t_686: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_687: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_688: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_689: Arc<str> = Arc::<str>::from("");
let mut t_690: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_691: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_692: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_693: Arc<str> = Arc::<str>::from("");
let mut t_694: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_695: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_696: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_697: u8 = 0u8;
let mut t_698: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_699: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_700: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_701: u8 = 0u8;
let mut t_702: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_703: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_704: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_705: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_706: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_707: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_708: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_709: u8 = 0u8;
let mut t_710: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut t_711: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_712: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_713: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_714: Arc<str> = Arc::<str>::from("");
let mut t_715: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_716: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_717: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_718: Arc<str> = Arc::<str>::from("");
let mut t_719: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_720: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_721: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_722: Arc<str> = Arc::<str>::from("");
let mut t_723: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_724: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_725: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_726: u8 = 0u8;
let mut t_727: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_728: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_729: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_730: u8 = 0u8;
let mut t_731: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_732: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_733: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_734: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_735: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_736: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_737: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_738: u8 = 0u8;
let mut t_739: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut t_740: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_741: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_742: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_743: Arc<str> = Arc::<str>::from("");
let mut t_744: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_745: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_746: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_747: Arc<str> = Arc::<str>::from("");
let mut t_748: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_749: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_750: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_751: Arc<str> = Arc::<str>::from("");
let mut t_752: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_753: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_754: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_755: u8 = 0u8;
let mut t_756: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_757: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_758: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_759: u8 = 0u8;
let mut t_760: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_761: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_762: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_763: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_764: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_765: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_766: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_767: u8 = 0u8;
let mut t_768: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_769: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_770: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_771: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_772: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_773: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_774: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_775: u8 = 0u8;
let mut t_776: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_777: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_778: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_779: Arc<str> = Arc::<str>::from("");
let mut t_780: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_781: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_782: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_783: Arc<str> = Arc::<str>::from("");
let mut t_784: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_785: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_786: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_787: Arc<str> = Arc::<str>::from("");
let mut t_788: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_789: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_790: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_791: Arc<str> = Arc::<str>::from("");
let mut t_792: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_793: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_794: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_795: Arc<str> = Arc::<str>::from("");
let mut t_796: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_797: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_798: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_799: u8 = 0u8;
let mut t_800: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_801: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_802: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_803: u8 = 0u8;
let mut t_804: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_805: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_806: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_807: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_808: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_809: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_810: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_811: u8 = 0u8;
let mut t_812: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_813: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_814: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_815: Arc<str> = Arc::<str>::from("");
let mut t_816: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_817: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_818: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_819: Arc<str> = Arc::<str>::from("");
let mut t_820: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_821: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_822: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_823: Arc<str> = Arc::<str>::from("");
let mut t_824: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_825: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_826: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_827: Arc<str> = Arc::<str>::from("");
let mut t_828: Arc<str> = Arc::<str>::from("");
let mut t_829: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_830: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_831: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_832: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_833: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_834: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_835: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_836: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_837: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_838: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_839: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_840: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_841: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_842: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_843: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_844: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_845: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_846: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_847: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_848: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_849: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_850: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_851: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_852: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_853: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_854: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_855: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_856: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_857: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_858: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_859: i64 = 0i64;
let mut t_860: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_861: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_862: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_863: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_864: Arc<str> = Arc::<str>::from("");
let mut t_865: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_866: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_867: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_868: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_869: Arc<str> = Arc::<str>::from("");
let mut t_870: u8 = 0u8;
let mut t_871: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_872: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_873: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_874: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_875: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_876: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_877: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_878: u8 = 0u8;
let mut t_879: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_880: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_881: Arc<str> = Arc::<str>::from("");
let mut t_882: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_883: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_884: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_885: Arc<str> = Arc::<str>::from("");
let mut t_886: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_887: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_888: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_889: u8 = 0u8;
let mut t_890: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_891: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_892: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>);
let mut t_893: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_894: Arc<str> = Arc::<str>::from("");
let mut t_895: Arc<str> = Arc::<str>::from("");
let mut t_896: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_897: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_898: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_899: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_900: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_901: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b(a0);
t_1 = t_0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
t_2 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>) };
t_3 = t_0.f_0.clone();
t_4 = k_strata_kernel_debug_option_ebf99868_u(t_2, t_3);
t_5 = __nm_cat(&*(Arc::<str>::from("unexpected ")), &*(t_4));
t_6 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_5)) };
t_7 = t_0.f_1.clone();
r_901 = Tstd_Tuple2_47d36745 { f_0: t_6, f_1: t_7 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = v_8;
match &*__nm_s.v {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_9 = __f0.clone();
t_10 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("true")));
if (t_10) != 0 {
t_11 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_11)) };
t_13 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_12)) };
t_14 = t_0.f_1.clone();
r_858 = Tstd_Tuple2_47d36745 { f_0: t_13, f_1: t_14 };
} else {
t_15 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("false")));
if (t_15) != 0 {
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(0u8)) };
t_17 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_16)) };
t_18 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_17)) };
t_19 = t_0.f_1.clone();
r_857 = Tstd_Tuple2_47d36745 { f_0: t_18, f_1: t_19 };
} else {
t_20 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("null")));
if (t_20) != 0 {
t_21 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
t_22 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_21)) };
t_23 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_22)) };
t_24 = t_0.f_1.clone();
r_856 = Tstd_Tuple2_47d36745 { f_0: t_23, f_1: t_24 };
} else {
t_25 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("param")));
if (t_25) != 0 {
t_26 = t_0.f_1.clone();
t_27 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_26, Arc::<str>::from("."));
t_28 = t_27.f_0.clone();
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_29 = __f0.clone();
t_30 = t_27.f_1.clone();
t_31 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_30);
t_32 = t_31.f_0.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_33 = __f0.clone();
t_34 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(v_33)) };
t_35 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_34)) };
t_36 = t_31.f_1.clone();
r_40 = Tstd_Tuple2_47d36745 { f_0: t_35, f_1: t_36 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_37 = __f0.clone();
t_38 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_37)) };
t_39 = t_31.f_1.clone();
r_40 = Tstd_Tuple2_47d36745 { f_0: t_38, f_1: t_39 };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_40;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_41 = __f0.clone();
t_42 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_41)) };
t_43 = t_27.f_1.clone();
r_44 = Tstd_Tuple2_47d36745 { f_0: t_42, f_1: t_43 };
}
_ => {
__nm_trap();
}
}
}
r_855 = r_44;
} else {
t_45 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("now")));
if (t_45) != 0 {
t_46 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C4) };
t_47 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_46)) };
t_48 = t_0.f_1.clone();
r_854 = Tstd_Tuple2_47d36745 { f_0: t_47, f_1: t_48 };
} else {
t_49 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("principal")));
if (t_49) != 0 {
t_50 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
t_51 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_50)) };
t_52 = t_0.f_1.clone();
r_853 = Tstd_Tuple2_47d36745 { f_0: t_51, f_1: t_52 };
} else {
t_53 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("has_role")));
if (t_53) != 0 {
t_54 = t_0.f_1.clone();
t_55 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_54, Arc::<str>::from("("));
t_56 = t_55.f_0.clone();
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_57 = __f0.clone();
t_58 = t_55.f_1.clone();
t_59 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_58);
t_60 = t_59.f_0.clone();
{ let __nm_s = t_60;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_61 = __f0.clone();
t_62 = k_strata_kernel_model_RoleId_new_e9c8ab63(v_61);
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
v_63 = __f0.clone();
t_64 = t_59.f_1.clone();
t_65 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_64, Arc::<str>::from(")"));
t_66 = t_65.f_0.clone();
{ let __nm_s = t_66;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_67 = __f0.clone();
t_68 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C6(v_63)) };
t_69 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_68)) };
t_70 = t_65.f_1.clone();
r_74 = Tstd_Tuple2_47d36745 { f_0: t_69, f_1: t_70 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_71 = __f0.clone();
t_72 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_71)) };
t_73 = t_65.f_1.clone();
r_74 = Tstd_Tuple2_47d36745 { f_0: t_72, f_1: t_73 };
}
_ => {
__nm_trap();
}
}
}
r_79 = r_74;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
v_75 = __f0.clone();
t_76 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_75);
t_77 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_76)) };
t_78 = t_59.f_1.clone();
r_79 = Tstd_Tuple2_47d36745 { f_0: t_77, f_1: t_78 };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_79;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_80 = __f0.clone();
t_81 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_80)) };
t_82 = t_59.f_1.clone();
r_83 = Tstd_Tuple2_47d36745 { f_0: t_81, f_1: t_82 };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_83;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_84 = __f0.clone();
t_85 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_84)) };
t_86 = t_55.f_1.clone();
r_87 = Tstd_Tuple2_47d36745 { f_0: t_85, f_1: t_86 };
}
_ => {
__nm_trap();
}
}
}
r_852 = r_87;
} else {
t_88 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("record")));
if (t_88) != 0 {
t_89 = t_0.f_1.clone();
t_90 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_89, Arc::<str>::from("."));
t_91 = t_90.f_0.clone();
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_92 = __f0.clone();
t_93 = t_90.f_1.clone();
t_94 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_93);
t_95 = t_94.f_0.clone();
{ let __nm_s = t_95;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_96 = __f0.clone();
t_97 = t_94.f_1.clone();
t_98 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_97, Arc::<str>::from("."));
t_99 = t_98.f_0.clone();
if (t_99) != 0 {
t_100 = t_98.f_1.clone();
t_101 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_100);
t_102 = t_101.f_0.clone();
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_103 = __f0.clone();
t_104 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_105 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(t_104, v_96, v_103)) };
t_106 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_105)) };
t_107 = t_101.f_1.clone();
r_111 = Tstd_Tuple2_47d36745 { f_0: t_106, f_1: t_107 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_108 = __f0.clone();
t_109 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_108)) };
t_110 = t_101.f_1.clone();
r_111 = Tstd_Tuple2_47d36745 { f_0: t_109, f_1: t_110 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
} else {
t_112 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_113 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_112, v_96)) };
t_114 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_113)) };
t_115 = t_98.f_1.clone();
r_116 = Tstd_Tuple2_47d36745 { f_0: t_114, f_1: t_115 };
}
r_120 = r_116;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_117 = __f0.clone();
t_118 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_117)) };
t_119 = t_94.f_1.clone();
r_120 = Tstd_Tuple2_47d36745 { f_0: t_118, f_1: t_119 };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_120;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_121 = __f0.clone();
t_122 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_121)) };
t_123 = t_90.f_1.clone();
r_124 = Tstd_Tuple2_47d36745 { f_0: t_122, f_1: t_123 };
}
_ => {
__nm_trap();
}
}
}
r_851 = r_124;
} else {
t_125 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("old")));
if (t_125) != 0 {
t_126 = t_0.f_1.clone();
t_127 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_126, Arc::<str>::from("."));
t_128 = t_127.f_0.clone();
{ let __nm_s = t_128;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_129 = __f0.clone();
t_130 = t_127.f_1.clone();
t_131 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_130);
t_132 = t_131.f_0.clone();
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_133 = __f0.clone();
t_134 = t_131.f_1.clone();
t_135 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_134, Arc::<str>::from("."));
t_136 = t_135.f_0.clone();
if (t_136) != 0 {
t_137 = t_135.f_1.clone();
t_138 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_137);
t_139 = t_138.f_0.clone();
{ let __nm_s = t_139;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_140 = __f0.clone();
t_141 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C1) };
t_142 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(t_141, v_133, v_140)) };
t_143 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_142)) };
t_144 = t_138.f_1.clone();
r_148 = Tstd_Tuple2_47d36745 { f_0: t_143, f_1: t_144 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_145 = __f0.clone();
t_146 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_145)) };
t_147 = t_138.f_1.clone();
r_148 = Tstd_Tuple2_47d36745 { f_0: t_146, f_1: t_147 };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_148;
} else {
t_149 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C1) };
t_150 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_149, v_133)) };
t_151 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_150)) };
t_152 = t_135.f_1.clone();
r_153 = Tstd_Tuple2_47d36745 { f_0: t_151, f_1: t_152 };
}
r_157 = r_153;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_154 = __f0.clone();
t_155 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_154)) };
t_156 = t_131.f_1.clone();
r_157 = Tstd_Tuple2_47d36745 { f_0: t_155, f_1: t_156 };
}
_ => {
__nm_trap();
}
}
}
r_161 = r_157;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_158 = __f0.clone();
t_159 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_158)) };
t_160 = t_127.f_1.clone();
r_161 = Tstd_Tuple2_47d36745 { f_0: t_159, f_1: t_160 };
}
_ => {
__nm_trap();
}
}
}
r_850 = r_161;
} else {
t_162 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("new")));
if (t_162) != 0 {
t_163 = t_0.f_1.clone();
t_164 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_163, Arc::<str>::from("."));
t_165 = t_164.f_0.clone();
{ let __nm_s = t_165;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_166 = __f0.clone();
t_167 = t_164.f_1.clone();
t_168 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_167);
t_169 = t_168.f_0.clone();
{ let __nm_s = t_169;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_170 = __f0.clone();
t_171 = t_168.f_1.clone();
t_172 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_171, Arc::<str>::from("."));
t_173 = t_172.f_0.clone();
if (t_173) != 0 {
t_174 = t_172.f_1.clone();
t_175 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_174);
t_176 = t_175.f_0.clone();
{ let __nm_s = t_176;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_177 = __f0.clone();
t_178 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C2) };
t_179 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(t_178, v_170, v_177)) };
t_180 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_179)) };
t_181 = t_175.f_1.clone();
r_185 = Tstd_Tuple2_47d36745 { f_0: t_180, f_1: t_181 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_182 = __f0.clone();
t_183 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_182)) };
t_184 = t_175.f_1.clone();
r_185 = Tstd_Tuple2_47d36745 { f_0: t_183, f_1: t_184 };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_185;
} else {
t_186 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C2) };
t_187 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_186, v_170)) };
t_188 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_187)) };
t_189 = t_172.f_1.clone();
r_190 = Tstd_Tuple2_47d36745 { f_0: t_188, f_1: t_189 };
}
r_194 = r_190;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_191 = __f0.clone();
t_192 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_191)) };
t_193 = t_168.f_1.clone();
r_194 = Tstd_Tuple2_47d36745 { f_0: t_192, f_1: t_193 };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_194;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_195 = __f0.clone();
t_196 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_195)) };
t_197 = t_164.f_1.clone();
r_198 = Tstd_Tuple2_47d36745 { f_0: t_196, f_1: t_197 };
}
_ => {
__nm_trap();
}
}
}
r_849 = r_198;
} else {
t_199 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("time")));
if (t_199) != 0 {
t_200 = t_0.f_1.clone();
t_201 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f(t_200);
t_202 = t_201.f_0.clone();
{ let __nm_s = t_202;
match &*__nm_s.v {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
v_203 = __f0.clone();
t_204 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_203)) };
t_205 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_204)) };
t_206 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_205)) };
t_207 = t_201.f_1.clone();
r_211 = Tstd_Tuple2_47d36745 { f_0: t_206, f_1: t_207 };
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
v_208 = __f0.clone();
t_209 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_208)) };
t_210 = t_201.f_1.clone();
r_211 = Tstd_Tuple2_47d36745 { f_0: t_209, f_1: t_210 };
}
_ => {
__nm_trap();
}
}
}
r_848 = r_211;
} else {
t_212 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("ref")));
if (t_212) != 0 {
t_213 = t_0.f_1.clone();
t_214 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f(t_213);
t_215 = t_214.f_0.clone();
{ let __nm_s = t_215;
match &*__nm_s.v {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
v_216 = __f0.clone();
t_217 = (((v_216) >= ((0u64 as i64))) as u8);
if (t_217) != 0 {
t_218 = __nm_bofs(((v_216) as i128));
if (((__nm_blt(t_218.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_218.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.primary", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_219 = ((__nm_btos(t_218)) as u64);
t_220 = Tstrata_types_RecordId { f_0: t_219 };
t_221 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_220)) };
t_222 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_221)) };
t_223 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_222)) };
t_224 = t_214.f_1.clone();
r_227 = Tstd_Tuple2_47d36745 { f_0: t_223, f_1: t_224 };
} else {
t_225 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::<str>::from("a record id is not negative"))) };
t_226 = t_214.f_1.clone();
r_227 = Tstd_Tuple2_47d36745 { f_0: t_225, f_1: t_226 };
}
r_231 = r_227;
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
v_228 = __f0.clone();
t_229 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_228)) };
t_230 = t_214.f_1.clone();
r_231 = Tstd_Tuple2_47d36745 { f_0: t_229, f_1: t_230 };
}
_ => {
__nm_trap();
}
}
}
r_847 = r_231;
} else {
t_232 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("is_null")));
if (t_232) != 0 {
t_233 = t_0.f_1.clone();
t_234 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_233, Arc::<str>::from("("));
t_235 = t_234.f_0.clone();
{ let __nm_s = t_235;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_236 = __f0.clone();
t_237 = t_234.f_1.clone();
t_238 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_237);
t_239 = t_238.f_0.clone();
{ let __nm_s = t_239;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_240 = __f0.clone();
t_241 = t_238.f_1.clone();
t_242 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_241, Arc::<str>::from(")"));
t_243 = t_242.f_0.clone();
{ let __nm_s = t_243;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_244 = __f0.clone();
t_245 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_240)) };
t_246 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_245)) };
t_247 = t_242.f_1.clone();
r_251 = Tstd_Tuple2_47d36745 { f_0: t_246, f_1: t_247 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_248 = __f0.clone();
t_249 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_248)) };
t_250 = t_242.f_1.clone();
r_251 = Tstd_Tuple2_47d36745 { f_0: t_249, f_1: t_250 };
}
_ => {
__nm_trap();
}
}
}
r_255 = r_251;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_252 = __f0.clone();
t_253 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_252)) };
t_254 = t_238.f_1.clone();
r_255 = Tstd_Tuple2_47d36745 { f_0: t_253, f_1: t_254 };
}
_ => {
__nm_trap();
}
}
}
r_259 = r_255;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_256 = __f0.clone();
t_257 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_256)) };
t_258 = t_234.f_1.clone();
r_259 = Tstd_Tuple2_47d36745 { f_0: t_257, f_1: t_258 };
}
_ => {
__nm_trap();
}
}
}
r_846 = r_259;
} else {
t_260 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("len")));
if (t_260) != 0 {
t_261 = t_0.f_1.clone();
t_262 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_261, Arc::<str>::from("("));
t_263 = t_262.f_0.clone();
{ let __nm_s = t_263;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_264 = __f0.clone();
t_265 = t_262.f_1.clone();
t_266 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_265);
t_267 = t_266.f_0.clone();
{ let __nm_s = t_267;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_268 = __f0.clone();
t_269 = t_266.f_1.clone();
t_270 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_269, Arc::<str>::from(")"));
t_271 = t_270.f_0.clone();
{ let __nm_s = t_271;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_272 = __f0.clone();
t_273 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_268)) };
t_274 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_273)) };
t_275 = t_270.f_1.clone();
r_279 = Tstd_Tuple2_47d36745 { f_0: t_274, f_1: t_275 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_276 = __f0.clone();
t_277 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_276)) };
t_278 = t_270.f_1.clone();
r_279 = Tstd_Tuple2_47d36745 { f_0: t_277, f_1: t_278 };
}
_ => {
__nm_trap();
}
}
}
r_283 = r_279;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_280 = __f0.clone();
t_281 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_280)) };
t_282 = t_266.f_1.clone();
r_283 = Tstd_Tuple2_47d36745 { f_0: t_281, f_1: t_282 };
}
_ => {
__nm_trap();
}
}
}
r_287 = r_283;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_284 = __f0.clone();
t_285 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_284)) };
t_286 = t_262.f_1.clone();
r_287 = Tstd_Tuple2_47d36745 { f_0: t_285, f_1: t_286 };
}
_ => {
__nm_trap();
}
}
}
r_845 = r_287;
} else {
t_288 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("lower")));
if (t_288) != 0 {
t_289 = t_0.f_1.clone();
t_290 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_289, Arc::<str>::from("("));
t_291 = t_290.f_0.clone();
{ let __nm_s = t_291;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_292 = __f0.clone();
t_293 = t_290.f_1.clone();
t_294 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_293);
t_295 = t_294.f_0.clone();
{ let __nm_s = t_295;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_296 = __f0.clone();
t_297 = t_294.f_1.clone();
t_298 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_297, Arc::<str>::from(")"));
t_299 = t_298.f_0.clone();
{ let __nm_s = t_299;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_300 = __f0.clone();
t_301 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_296)) };
t_302 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_301)) };
t_303 = t_298.f_1.clone();
r_307 = Tstd_Tuple2_47d36745 { f_0: t_302, f_1: t_303 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_304 = __f0.clone();
t_305 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_304)) };
t_306 = t_298.f_1.clone();
r_307 = Tstd_Tuple2_47d36745 { f_0: t_305, f_1: t_306 };
}
_ => {
__nm_trap();
}
}
}
r_311 = r_307;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_308 = __f0.clone();
t_309 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_308)) };
t_310 = t_294.f_1.clone();
r_311 = Tstd_Tuple2_47d36745 { f_0: t_309, f_1: t_310 };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_311;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_312 = __f0.clone();
t_313 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_312)) };
t_314 = t_290.f_1.clone();
r_315 = Tstd_Tuple2_47d36745 { f_0: t_313, f_1: t_314 };
}
_ => {
__nm_trap();
}
}
}
r_844 = r_315;
} else {
t_316 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("contains")));
if (t_316) != 0 {
t_317 = t_0.f_1.clone();
t_318 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_317, Arc::<str>::from("("));
t_319 = t_318.f_0.clone();
{ let __nm_s = t_319;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_320 = __f0.clone();
t_321 = t_318.f_1.clone();
t_322 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_321);
t_323 = t_322.f_0.clone();
{ let __nm_s = t_323;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_324 = __f0.clone();
t_325 = t_322.f_1.clone();
t_326 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_325, Arc::<str>::from(","));
t_327 = t_326.f_0.clone();
{ let __nm_s = t_327;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_328 = __f0.clone();
t_329 = t_326.f_1.clone();
t_330 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_329);
t_331 = t_330.f_0.clone();
{ let __nm_s = t_331;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_332 = __f0.clone();
t_333 = t_330.f_1.clone();
t_334 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_333, Arc::<str>::from(")"));
t_335 = t_334.f_0.clone();
{ let __nm_s = t_335;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_336 = __f0.clone();
t_337 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_324, v_332)) };
t_338 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_337)) };
t_339 = t_334.f_1.clone();
r_343 = Tstd_Tuple2_47d36745 { f_0: t_338, f_1: t_339 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_340 = __f0.clone();
t_341 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_340)) };
t_342 = t_334.f_1.clone();
r_343 = Tstd_Tuple2_47d36745 { f_0: t_341, f_1: t_342 };
}
_ => {
__nm_trap();
}
}
}
r_347 = r_343;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_344 = __f0.clone();
t_345 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_344)) };
t_346 = t_330.f_1.clone();
r_347 = Tstd_Tuple2_47d36745 { f_0: t_345, f_1: t_346 };
}
_ => {
__nm_trap();
}
}
}
r_351 = r_347;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_348 = __f0.clone();
t_349 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_348)) };
t_350 = t_326.f_1.clone();
r_351 = Tstd_Tuple2_47d36745 { f_0: t_349, f_1: t_350 };
}
_ => {
__nm_trap();
}
}
}
r_355 = r_351;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_352 = __f0.clone();
t_353 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_352)) };
t_354 = t_322.f_1.clone();
r_355 = Tstd_Tuple2_47d36745 { f_0: t_353, f_1: t_354 };
}
_ => {
__nm_trap();
}
}
}
r_359 = r_355;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_356 = __f0.clone();
t_357 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_356)) };
t_358 = t_318.f_1.clone();
r_359 = Tstd_Tuple2_47d36745 { f_0: t_357, f_1: t_358 };
}
_ => {
__nm_trap();
}
}
}
r_843 = r_359;
} else {
t_360 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("starts_with")));
if (t_360) != 0 {
t_361 = t_0.f_1.clone();
t_362 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_361, Arc::<str>::from("("));
t_363 = t_362.f_0.clone();
{ let __nm_s = t_363;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_364 = __f0.clone();
t_365 = t_362.f_1.clone();
t_366 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_365);
t_367 = t_366.f_0.clone();
{ let __nm_s = t_367;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_368 = __f0.clone();
t_369 = t_366.f_1.clone();
t_370 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_369, Arc::<str>::from(","));
t_371 = t_370.f_0.clone();
{ let __nm_s = t_371;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_372 = __f0.clone();
t_373 = t_370.f_1.clone();
t_374 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_373);
t_375 = t_374.f_0.clone();
{ let __nm_s = t_375;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_376 = __f0.clone();
t_377 = t_374.f_1.clone();
t_378 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_377, Arc::<str>::from(")"));
t_379 = t_378.f_0.clone();
{ let __nm_s = t_379;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_380 = __f0.clone();
t_381 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_368, v_376)) };
t_382 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_381)) };
t_383 = t_378.f_1.clone();
r_387 = Tstd_Tuple2_47d36745 { f_0: t_382, f_1: t_383 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_384 = __f0.clone();
t_385 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_384)) };
t_386 = t_378.f_1.clone();
r_387 = Tstd_Tuple2_47d36745 { f_0: t_385, f_1: t_386 };
}
_ => {
__nm_trap();
}
}
}
r_391 = r_387;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_388 = __f0.clone();
t_389 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_388)) };
t_390 = t_374.f_1.clone();
r_391 = Tstd_Tuple2_47d36745 { f_0: t_389, f_1: t_390 };
}
_ => {
__nm_trap();
}
}
}
r_395 = r_391;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_392 = __f0.clone();
t_393 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_392)) };
t_394 = t_370.f_1.clone();
r_395 = Tstd_Tuple2_47d36745 { f_0: t_393, f_1: t_394 };
}
_ => {
__nm_trap();
}
}
}
r_399 = r_395;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_396 = __f0.clone();
t_397 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_396)) };
t_398 = t_366.f_1.clone();
r_399 = Tstd_Tuple2_47d36745 { f_0: t_397, f_1: t_398 };
}
_ => {
__nm_trap();
}
}
}
r_403 = r_399;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_400 = __f0.clone();
t_401 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_400)) };
t_402 = t_362.f_1.clone();
r_403 = Tstd_Tuple2_47d36745 { f_0: t_401, f_1: t_402 };
}
_ => {
__nm_trap();
}
}
}
r_842 = r_403;
} else {
t_404 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("is_slug")));
if (t_404) != 0 {
t_405 = t_0.f_1.clone();
t_406 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_405, Arc::<str>::from("("));
t_407 = t_406.f_0.clone();
{ let __nm_s = t_407;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_408 = __f0.clone();
t_409 = t_406.f_1.clone();
t_410 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_409);
t_411 = t_410.f_0.clone();
{ let __nm_s = t_411;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_412 = __f0.clone();
t_413 = t_410.f_1.clone();
t_414 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_413, Arc::<str>::from(")"));
t_415 = t_414.f_0.clone();
{ let __nm_s = t_415;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_416 = __f0.clone();
t_417 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_412)) };
t_418 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_417)) };
t_419 = t_414.f_1.clone();
r_423 = Tstd_Tuple2_47d36745 { f_0: t_418, f_1: t_419 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_420 = __f0.clone();
t_421 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_420)) };
t_422 = t_414.f_1.clone();
r_423 = Tstd_Tuple2_47d36745 { f_0: t_421, f_1: t_422 };
}
_ => {
__nm_trap();
}
}
}
r_427 = r_423;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_424 = __f0.clone();
t_425 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_424)) };
t_426 = t_410.f_1.clone();
r_427 = Tstd_Tuple2_47d36745 { f_0: t_425, f_1: t_426 };
}
_ => {
__nm_trap();
}
}
}
r_431 = r_427;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_428 = __f0.clone();
t_429 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_428)) };
t_430 = t_406.f_1.clone();
r_431 = Tstd_Tuple2_47d36745 { f_0: t_429, f_1: t_430 };
}
_ => {
__nm_trap();
}
}
}
r_841 = r_431;
} else {
t_432 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("graphemes")));
if (t_432) != 0 {
t_433 = t_0.f_1.clone();
t_434 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_433, Arc::<str>::from("("));
t_435 = t_434.f_0.clone();
{ let __nm_s = t_435;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_436 = __f0.clone();
t_437 = t_434.f_1.clone();
t_438 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_437);
t_439 = t_438.f_0.clone();
{ let __nm_s = t_439;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_440 = __f0.clone();
t_441 = t_438.f_1.clone();
t_442 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_441, Arc::<str>::from(")"));
t_443 = t_442.f_0.clone();
{ let __nm_s = t_443;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_444 = __f0.clone();
t_445 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_440)) };
t_446 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_445)) };
t_447 = t_442.f_1.clone();
r_451 = Tstd_Tuple2_47d36745 { f_0: t_446, f_1: t_447 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_448 = __f0.clone();
t_449 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_448)) };
t_450 = t_442.f_1.clone();
r_451 = Tstd_Tuple2_47d36745 { f_0: t_449, f_1: t_450 };
}
_ => {
__nm_trap();
}
}
}
r_455 = r_451;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_452 = __f0.clone();
t_453 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_452)) };
t_454 = t_438.f_1.clone();
r_455 = Tstd_Tuple2_47d36745 { f_0: t_453, f_1: t_454 };
}
_ => {
__nm_trap();
}
}
}
r_459 = r_455;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_456 = __f0.clone();
t_457 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_456)) };
t_458 = t_434.f_1.clone();
r_459 = Tstd_Tuple2_47d36745 { f_0: t_457, f_1: t_458 };
}
_ => {
__nm_trap();
}
}
}
r_840 = r_459;
} else {
t_460 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("is_emoji")));
if (t_460) != 0 {
t_461 = t_0.f_1.clone();
t_462 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_461, Arc::<str>::from("("));
t_463 = t_462.f_0.clone();
{ let __nm_s = t_463;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_464 = __f0.clone();
t_465 = t_462.f_1.clone();
t_466 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_465);
t_467 = t_466.f_0.clone();
{ let __nm_s = t_467;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_468 = __f0.clone();
t_469 = t_466.f_1.clone();
t_470 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_469, Arc::<str>::from(")"));
t_471 = t_470.f_0.clone();
{ let __nm_s = t_471;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_472 = __f0.clone();
t_473 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_468)) };
t_474 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_473)) };
t_475 = t_470.f_1.clone();
r_479 = Tstd_Tuple2_47d36745 { f_0: t_474, f_1: t_475 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_476 = __f0.clone();
t_477 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_476)) };
t_478 = t_470.f_1.clone();
r_479 = Tstd_Tuple2_47d36745 { f_0: t_477, f_1: t_478 };
}
_ => {
__nm_trap();
}
}
}
r_483 = r_479;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_480 = __f0.clone();
t_481 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_480)) };
t_482 = t_466.f_1.clone();
r_483 = Tstd_Tuple2_47d36745 { f_0: t_481, f_1: t_482 };
}
_ => {
__nm_trap();
}
}
}
r_487 = r_483;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_484 = __f0.clone();
t_485 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_484)) };
t_486 = t_462.f_1.clone();
r_487 = Tstd_Tuple2_47d36745 { f_0: t_485, f_1: t_486 };
}
_ => {
__nm_trap();
}
}
}
r_839 = r_487;
} else {
t_488 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("ancestor_of")));
if (t_488) != 0 {
t_489 = t_0.f_1.clone();
t_490 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_489, Arc::<str>::from("("));
t_491 = t_490.f_0.clone();
{ let __nm_s = t_491;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_492 = __f0.clone();
t_493 = t_490.f_1.clone();
t_494 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_493);
t_495 = t_494.f_0.clone();
{ let __nm_s = t_495;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_496 = __f0.clone();
t_497 = t_494.f_1.clone();
t_498 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_497, Arc::<str>::from(","));
t_499 = t_498.f_0.clone();
{ let __nm_s = t_499;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_500 = __f0.clone();
t_501 = t_498.f_1.clone();
t_502 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_501);
t_503 = t_502.f_0.clone();
{ let __nm_s = t_503;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_504 = __f0.clone();
t_505 = t_502.f_1.clone();
t_506 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_505, Arc::<str>::from(","));
t_507 = t_506.f_0.clone();
{ let __nm_s = t_507;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_508 = __f0.clone();
t_509 = t_506.f_1.clone();
t_510 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_509);
t_511 = t_510.f_0.clone();
{ let __nm_s = t_511;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_512 = __f0.clone();
t_513 = t_510.f_1.clone();
t_514 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_513, Arc::<str>::from(","));
t_515 = t_514.f_0.clone();
{ let __nm_s = t_515;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_516 = __f0.clone();
t_517 = t_514.f_1.clone();
t_518 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_517);
t_519 = t_518.f_0.clone();
{ let __nm_s = t_519;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_520 = __f0.clone();
t_521 = t_518.f_1.clone();
t_522 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_521, Arc::<str>::from(")"));
t_523 = t_522.f_0.clone();
{ let __nm_s = t_523;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_524 = __f0.clone();
t_525 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_496, v_504, v_512, v_520)) };
t_526 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_525)) };
t_527 = t_522.f_1.clone();
r_531 = Tstd_Tuple2_47d36745 { f_0: t_526, f_1: t_527 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_528 = __f0.clone();
t_529 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_528)) };
t_530 = t_522.f_1.clone();
r_531 = Tstd_Tuple2_47d36745 { f_0: t_529, f_1: t_530 };
}
_ => {
__nm_trap();
}
}
}
r_535 = r_531;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_532 = __f0.clone();
t_533 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_532)) };
t_534 = t_518.f_1.clone();
r_535 = Tstd_Tuple2_47d36745 { f_0: t_533, f_1: t_534 };
}
_ => {
__nm_trap();
}
}
}
r_539 = r_535;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_536 = __f0.clone();
t_537 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_536)) };
t_538 = t_514.f_1.clone();
r_539 = Tstd_Tuple2_47d36745 { f_0: t_537, f_1: t_538 };
}
_ => {
__nm_trap();
}
}
}
r_543 = r_539;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_540 = __f0.clone();
t_541 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_540)) };
t_542 = t_510.f_1.clone();
r_543 = Tstd_Tuple2_47d36745 { f_0: t_541, f_1: t_542 };
}
_ => {
__nm_trap();
}
}
}
r_547 = r_543;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_544 = __f0.clone();
t_545 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_544)) };
t_546 = t_506.f_1.clone();
r_547 = Tstd_Tuple2_47d36745 { f_0: t_545, f_1: t_546 };
}
_ => {
__nm_trap();
}
}
}
r_551 = r_547;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_548 = __f0.clone();
t_549 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_548)) };
t_550 = t_502.f_1.clone();
r_551 = Tstd_Tuple2_47d36745 { f_0: t_549, f_1: t_550 };
}
_ => {
__nm_trap();
}
}
}
r_555 = r_551;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_552 = __f0.clone();
t_553 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_552)) };
t_554 = t_498.f_1.clone();
r_555 = Tstd_Tuple2_47d36745 { f_0: t_553, f_1: t_554 };
}
_ => {
__nm_trap();
}
}
}
r_559 = r_555;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_556 = __f0.clone();
t_557 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_556)) };
t_558 = t_494.f_1.clone();
r_559 = Tstd_Tuple2_47d36745 { f_0: t_557, f_1: t_558 };
}
_ => {
__nm_trap();
}
}
}
r_563 = r_559;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_560 = __f0.clone();
t_561 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_560)) };
t_562 = t_490.f_1.clone();
r_563 = Tstd_Tuple2_47d36745 { f_0: t_561, f_1: t_562 };
}
_ => {
__nm_trap();
}
}
}
r_838 = r_563;
} else {
t_564 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("if")));
if (t_564) != 0 {
t_565 = t_0.f_1.clone();
t_566 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_565, Arc::<str>::from("("));
t_567 = t_566.f_0.clone();
{ let __nm_s = t_567;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_568 = __f0.clone();
t_569 = t_566.f_1.clone();
t_570 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_569);
t_571 = t_570.f_0.clone();
{ let __nm_s = t_571;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_572 = __f0.clone();
t_573 = t_570.f_1.clone();
t_574 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_573, Arc::<str>::from(","));
t_575 = t_574.f_0.clone();
{ let __nm_s = t_575;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_576 = __f0.clone();
t_577 = t_574.f_1.clone();
t_578 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_577);
t_579 = t_578.f_0.clone();
{ let __nm_s = t_579;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_580 = __f0.clone();
t_581 = t_578.f_1.clone();
t_582 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_581, Arc::<str>::from(","));
t_583 = t_582.f_0.clone();
{ let __nm_s = t_583;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_584 = __f0.clone();
t_585 = t_582.f_1.clone();
t_586 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_585);
t_587 = t_586.f_0.clone();
{ let __nm_s = t_587;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_588 = __f0.clone();
t_589 = t_586.f_1.clone();
t_590 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_589, Arc::<str>::from(")"));
t_591 = t_590.f_0.clone();
{ let __nm_s = t_591;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_592 = __f0.clone();
t_593 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_572, v_580, v_588)) };
t_594 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_593)) };
t_595 = t_590.f_1.clone();
r_599 = Tstd_Tuple2_47d36745 { f_0: t_594, f_1: t_595 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_596 = __f0.clone();
t_597 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_596)) };
t_598 = t_590.f_1.clone();
r_599 = Tstd_Tuple2_47d36745 { f_0: t_597, f_1: t_598 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_599;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_600 = __f0.clone();
t_601 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_600)) };
t_602 = t_586.f_1.clone();
r_603 = Tstd_Tuple2_47d36745 { f_0: t_601, f_1: t_602 };
}
_ => {
__nm_trap();
}
}
}
r_607 = r_603;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_604 = __f0.clone();
t_605 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_604)) };
t_606 = t_582.f_1.clone();
r_607 = Tstd_Tuple2_47d36745 { f_0: t_605, f_1: t_606 };
}
_ => {
__nm_trap();
}
}
}
r_611 = r_607;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_608 = __f0.clone();
t_609 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_608)) };
t_610 = t_578.f_1.clone();
r_611 = Tstd_Tuple2_47d36745 { f_0: t_609, f_1: t_610 };
}
_ => {
__nm_trap();
}
}
}
r_615 = r_611;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_612 = __f0.clone();
t_613 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_612)) };
t_614 = t_574.f_1.clone();
r_615 = Tstd_Tuple2_47d36745 { f_0: t_613, f_1: t_614 };
}
_ => {
__nm_trap();
}
}
}
r_619 = r_615;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_616 = __f0.clone();
t_617 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_616)) };
t_618 = t_570.f_1.clone();
r_619 = Tstd_Tuple2_47d36745 { f_0: t_617, f_1: t_618 };
}
_ => {
__nm_trap();
}
}
}
r_623 = r_619;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_620 = __f0.clone();
t_621 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_620)) };
t_622 = t_566.f_1.clone();
r_623 = Tstd_Tuple2_47d36745 { f_0: t_621, f_1: t_622 };
}
_ => {
__nm_trap();
}
}
}
r_837 = r_623;
} else {
t_624 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("ms_between")));
if (t_624) != 0 {
t_625 = t_0.f_1.clone();
t_626 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_625, Arc::<str>::from("("));
t_627 = t_626.f_0.clone();
{ let __nm_s = t_627;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_628 = __f0.clone();
t_629 = t_626.f_1.clone();
t_630 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_629);
t_631 = t_630.f_0.clone();
{ let __nm_s = t_631;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_632 = __f0.clone();
t_633 = t_630.f_1.clone();
t_634 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_633, Arc::<str>::from(","));
t_635 = t_634.f_0.clone();
{ let __nm_s = t_635;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_636 = __f0.clone();
t_637 = t_634.f_1.clone();
t_638 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_637);
t_639 = t_638.f_0.clone();
{ let __nm_s = t_639;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_640 = __f0.clone();
t_641 = t_638.f_1.clone();
t_642 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_641, Arc::<str>::from(")"));
t_643 = t_642.f_0.clone();
{ let __nm_s = t_643;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_644 = __f0.clone();
t_645 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_632, v_640)) };
t_646 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_645)) };
t_647 = t_642.f_1.clone();
r_651 = Tstd_Tuple2_47d36745 { f_0: t_646, f_1: t_647 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_648 = __f0.clone();
t_649 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_648)) };
t_650 = t_642.f_1.clone();
r_651 = Tstd_Tuple2_47d36745 { f_0: t_649, f_1: t_650 };
}
_ => {
__nm_trap();
}
}
}
r_655 = r_651;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_652 = __f0.clone();
t_653 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_652)) };
t_654 = t_638.f_1.clone();
r_655 = Tstd_Tuple2_47d36745 { f_0: t_653, f_1: t_654 };
}
_ => {
__nm_trap();
}
}
}
r_659 = r_655;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_656 = __f0.clone();
t_657 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_656)) };
t_658 = t_634.f_1.clone();
r_659 = Tstd_Tuple2_47d36745 { f_0: t_657, f_1: t_658 };
}
_ => {
__nm_trap();
}
}
}
r_663 = r_659;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_660 = __f0.clone();
t_661 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_660)) };
t_662 = t_630.f_1.clone();
r_663 = Tstd_Tuple2_47d36745 { f_0: t_661, f_1: t_662 };
}
_ => {
__nm_trap();
}
}
}
r_667 = r_663;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_664 = __f0.clone();
t_665 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_664)) };
t_666 = t_626.f_1.clone();
r_667 = Tstd_Tuple2_47d36745 { f_0: t_665, f_1: t_666 };
}
_ => {
__nm_trap();
}
}
}
r_836 = r_667;
} else {
t_668 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("days")));
if (t_668) != 0 {
t_669 = t_0.f_1.clone();
t_670 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_669, Arc::<str>::from("("));
t_671 = t_670.f_0.clone();
{ let __nm_s = t_671;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_672 = __f0.clone();
t_673 = t_670.f_1.clone();
t_674 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_673);
t_675 = t_674.f_0.clone();
{ let __nm_s = t_675;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_676 = __f0.clone();
t_677 = t_674.f_1.clone();
t_678 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_677, Arc::<str>::from(")"));
t_679 = t_678.f_0.clone();
{ let __nm_s = t_679;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_680 = __f0.clone();
t_681 = Tstrata_types_DurationUnit { v: Arc::new(__nm_Tstrata_types_DurationUnit::C0) };
t_682 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(t_681, v_676)) };
t_683 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_682)) };
t_684 = t_678.f_1.clone();
r_688 = Tstd_Tuple2_47d36745 { f_0: t_683, f_1: t_684 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_685 = __f0.clone();
t_686 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_685)) };
t_687 = t_678.f_1.clone();
r_688 = Tstd_Tuple2_47d36745 { f_0: t_686, f_1: t_687 };
}
_ => {
__nm_trap();
}
}
}
r_692 = r_688;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_689 = __f0.clone();
t_690 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_689)) };
t_691 = t_674.f_1.clone();
r_692 = Tstd_Tuple2_47d36745 { f_0: t_690, f_1: t_691 };
}
_ => {
__nm_trap();
}
}
}
r_696 = r_692;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_693 = __f0.clone();
t_694 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_693)) };
t_695 = t_670.f_1.clone();
r_696 = Tstd_Tuple2_47d36745 { f_0: t_694, f_1: t_695 };
}
_ => {
__nm_trap();
}
}
}
r_835 = r_696;
} else {
t_697 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("hours")));
if (t_697) != 0 {
t_698 = t_0.f_1.clone();
t_699 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_698, Arc::<str>::from("("));
t_700 = t_699.f_0.clone();
{ let __nm_s = t_700;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_701 = __f0.clone();
t_702 = t_699.f_1.clone();
t_703 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_702);
t_704 = t_703.f_0.clone();
{ let __nm_s = t_704;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_705 = __f0.clone();
t_706 = t_703.f_1.clone();
t_707 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_706, Arc::<str>::from(")"));
t_708 = t_707.f_0.clone();
{ let __nm_s = t_708;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_709 = __f0.clone();
t_710 = Tstrata_types_DurationUnit { v: Arc::new(__nm_Tstrata_types_DurationUnit::C1) };
t_711 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(t_710, v_705)) };
t_712 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_711)) };
t_713 = t_707.f_1.clone();
r_717 = Tstd_Tuple2_47d36745 { f_0: t_712, f_1: t_713 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_714 = __f0.clone();
t_715 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_714)) };
t_716 = t_707.f_1.clone();
r_717 = Tstd_Tuple2_47d36745 { f_0: t_715, f_1: t_716 };
}
_ => {
__nm_trap();
}
}
}
r_721 = r_717;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_718 = __f0.clone();
t_719 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_718)) };
t_720 = t_703.f_1.clone();
r_721 = Tstd_Tuple2_47d36745 { f_0: t_719, f_1: t_720 };
}
_ => {
__nm_trap();
}
}
}
r_725 = r_721;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_722 = __f0.clone();
t_723 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_722)) };
t_724 = t_699.f_1.clone();
r_725 = Tstd_Tuple2_47d36745 { f_0: t_723, f_1: t_724 };
}
_ => {
__nm_trap();
}
}
}
r_834 = r_725;
} else {
t_726 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("minutes")));
if (t_726) != 0 {
t_727 = t_0.f_1.clone();
t_728 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_727, Arc::<str>::from("("));
t_729 = t_728.f_0.clone();
{ let __nm_s = t_729;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_730 = __f0.clone();
t_731 = t_728.f_1.clone();
t_732 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_731);
t_733 = t_732.f_0.clone();
{ let __nm_s = t_733;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_734 = __f0.clone();
t_735 = t_732.f_1.clone();
t_736 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_735, Arc::<str>::from(")"));
t_737 = t_736.f_0.clone();
{ let __nm_s = t_737;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_738 = __f0.clone();
t_739 = Tstrata_types_DurationUnit { v: Arc::new(__nm_Tstrata_types_DurationUnit::C2) };
t_740 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(t_739, v_734)) };
t_741 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_740)) };
t_742 = t_736.f_1.clone();
r_746 = Tstd_Tuple2_47d36745 { f_0: t_741, f_1: t_742 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_743 = __f0.clone();
t_744 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_743)) };
t_745 = t_736.f_1.clone();
r_746 = Tstd_Tuple2_47d36745 { f_0: t_744, f_1: t_745 };
}
_ => {
__nm_trap();
}
}
}
r_750 = r_746;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_747 = __f0.clone();
t_748 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_747)) };
t_749 = t_732.f_1.clone();
r_750 = Tstd_Tuple2_47d36745 { f_0: t_748, f_1: t_749 };
}
_ => {
__nm_trap();
}
}
}
r_754 = r_750;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_751 = __f0.clone();
t_752 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_751)) };
t_753 = t_728.f_1.clone();
r_754 = Tstd_Tuple2_47d36745 { f_0: t_752, f_1: t_753 };
}
_ => {
__nm_trap();
}
}
}
r_833 = r_754;
} else {
t_755 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("concat")));
if (t_755) != 0 {
t_756 = t_0.f_1.clone();
t_757 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_756, Arc::<str>::from("("));
t_758 = t_757.f_0.clone();
{ let __nm_s = t_758;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_759 = __f0.clone();
t_760 = t_757.f_1.clone();
t_761 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_760);
t_762 = t_761.f_0.clone();
{ let __nm_s = t_762;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_763 = __f0.clone();
t_764 = t_761.f_1.clone();
t_765 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_764, Arc::<str>::from(","));
t_766 = t_765.f_0.clone();
{ let __nm_s = t_766;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_767 = __f0.clone();
t_768 = t_765.f_1.clone();
t_769 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_768);
t_770 = t_769.f_0.clone();
{ let __nm_s = t_770;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_771 = __f0.clone();
t_772 = t_769.f_1.clone();
t_773 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_772, Arc::<str>::from(")"));
t_774 = t_773.f_0.clone();
{ let __nm_s = t_774;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_775 = __f0.clone();
t_776 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_763, v_771)) };
t_777 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_776)) };
t_778 = t_773.f_1.clone();
r_782 = Tstd_Tuple2_47d36745 { f_0: t_777, f_1: t_778 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_779 = __f0.clone();
t_780 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_779)) };
t_781 = t_773.f_1.clone();
r_782 = Tstd_Tuple2_47d36745 { f_0: t_780, f_1: t_781 };
}
_ => {
__nm_trap();
}
}
}
r_786 = r_782;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_783 = __f0.clone();
t_784 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_783)) };
t_785 = t_769.f_1.clone();
r_786 = Tstd_Tuple2_47d36745 { f_0: t_784, f_1: t_785 };
}
_ => {
__nm_trap();
}
}
}
r_790 = r_786;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_787 = __f0.clone();
t_788 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_787)) };
t_789 = t_765.f_1.clone();
r_790 = Tstd_Tuple2_47d36745 { f_0: t_788, f_1: t_789 };
}
_ => {
__nm_trap();
}
}
}
r_794 = r_790;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_791 = __f0.clone();
t_792 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_791)) };
t_793 = t_761.f_1.clone();
r_794 = Tstd_Tuple2_47d36745 { f_0: t_792, f_1: t_793 };
}
_ => {
__nm_trap();
}
}
}
r_798 = r_794;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_795 = __f0.clone();
t_796 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_795)) };
t_797 = t_757.f_1.clone();
r_798 = Tstd_Tuple2_47d36745 { f_0: t_796, f_1: t_797 };
}
_ => {
__nm_trap();
}
}
}
r_832 = r_798;
} else {
t_799 = __nm_seq(&*(v_9.clone()), &*(Arc::<str>::from("text")));
if (t_799) != 0 {
t_800 = t_0.f_1.clone();
t_801 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_800, Arc::<str>::from("("));
t_802 = t_801.f_0.clone();
{ let __nm_s = t_802;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_803 = __f0.clone();
t_804 = t_801.f_1.clone();
t_805 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_804);
t_806 = t_805.f_0.clone();
{ let __nm_s = t_806;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_807 = __f0.clone();
t_808 = t_805.f_1.clone();
t_809 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_808, Arc::<str>::from(")"));
t_810 = t_809.f_0.clone();
{ let __nm_s = t_810;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_811 = __f0.clone();
t_812 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C26(v_807)) };
t_813 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_812)) };
t_814 = t_809.f_1.clone();
r_818 = Tstd_Tuple2_47d36745 { f_0: t_813, f_1: t_814 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_815 = __f0.clone();
t_816 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_815)) };
t_817 = t_809.f_1.clone();
r_818 = Tstd_Tuple2_47d36745 { f_0: t_816, f_1: t_817 };
}
_ => {
__nm_trap();
}
}
}
r_822 = r_818;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_819 = __f0.clone();
t_820 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_819)) };
t_821 = t_805.f_1.clone();
r_822 = Tstd_Tuple2_47d36745 { f_0: t_820, f_1: t_821 };
}
_ => {
__nm_trap();
}
}
}
r_826 = r_822;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_823 = __f0.clone();
t_824 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_823)) };
t_825 = t_801.f_1.clone();
r_826 = Tstd_Tuple2_47d36745 { f_0: t_824, f_1: t_825 };
}
_ => {
__nm_trap();
}
}
}
r_831 = r_826;
} else {
t_827 = k_strata_kernel_debug_str_366768f8(v_9);
t_828 = __nm_cat(&*(Arc::<str>::from("unknown name ")), &*(t_827));
t_829 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_828)) };
t_830 = t_0.f_1.clone();
r_831 = Tstd_Tuple2_47d36745 { f_0: t_829, f_1: t_830 };
}
r_832 = r_831;
}
r_833 = r_832;
}
r_834 = r_833;
}
r_835 = r_834;
}
r_836 = r_835;
}
r_837 = r_836;
}
r_838 = r_837;
}
r_839 = r_838;
}
r_840 = r_839;
}
r_841 = r_840;
}
r_842 = r_841;
}
r_843 = r_842;
}
r_844 = r_843;
}
r_845 = r_844;
}
r_846 = r_845;
}
r_847 = r_846;
}
r_848 = r_847;
}
r_849 = r_848;
}
r_850 = r_849;
}
r_851 = r_850;
}
r_852 = r_851;
}
r_853 = r_852;
}
r_854 = r_853;
}
r_855 = r_854;
}
r_856 = r_855;
}
r_857 = r_856;
}
r_858 = r_857;
}
r_900 = r_858;
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_859 = __f0.clone();
t_860 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_859)) };
t_861 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_860)) };
t_862 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_861)) };
t_863 = t_0.f_1.clone();
r_900 = Tstd_Tuple2_47d36745 { f_0: t_862, f_1: t_863 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_864 = __f0.clone();
t_865 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_864)) };
t_866 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_865)) };
t_867 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_866)) };
t_868 = t_0.f_1.clone();
r_900 = Tstd_Tuple2_47d36745 { f_0: t_867, f_1: t_868 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_869 = __f0.clone();
t_870 = __nm_seq(&*(v_869.clone()), &*(Arc::<str>::from("(")));
if (t_870) != 0 {
t_871 = t_0.f_1.clone();
t_872 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_871);
t_873 = t_872.f_0.clone();
{ let __nm_s = t_873;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_874 = __f0.clone();
t_875 = t_872.f_1.clone();
t_876 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_875, Arc::<str>::from(")"));
t_877 = t_876.f_0.clone();
{ let __nm_s = t_877;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_878 = __f0.clone();
t_879 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_874)) };
t_880 = t_876.f_1.clone();
r_884 = Tstd_Tuple2_47d36745 { f_0: t_879, f_1: t_880 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_881 = __f0.clone();
t_882 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_881)) };
t_883 = t_876.f_1.clone();
r_884 = Tstd_Tuple2_47d36745 { f_0: t_882, f_1: t_883 };
}
_ => {
__nm_trap();
}
}
}
r_888 = r_884;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_885 = __f0.clone();
t_886 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_885)) };
t_887 = t_872.f_1.clone();
r_888 = Tstd_Tuple2_47d36745 { f_0: t_886, f_1: t_887 };
}
_ => {
__nm_trap();
}
}
}
r_899 = r_888;
} else {
t_889 = __nm_seq(&*(v_869), &*(Arc::<str>::from("[")));
if (t_889) != 0 {
t_890 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_891 = t_0.f_1.clone();
r_898 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u(t_890, t_891);
} else {
t_892 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>) };
t_893 = t_0.f_0.clone();
t_894 = k_strata_kernel_debug_option_ebf99868_u(t_892, t_893);
t_895 = __nm_cat(&*(Arc::<str>::from("unexpected ")), &*(t_894));
t_896 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_895)) };
t_897 = t_0.f_1.clone();
r_898 = Tstd_Tuple2_47d36745 { f_0: t_896, f_1: t_897 };
}
r_899 = r_898;
}
r_900 = r_899;
}
_ => {
__nm_trap();
}
}
}
r_901 = r_900;
}
_ => {
__nm_trap();
}
}
}
return r_901;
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u(mut a0: Arc<Vec<Tstrata_types_Value>>, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_5: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_10: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut t_11: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_12: u8 = 0u8;
let mut t_13: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_14: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_15: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_19: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_20: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_25: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_26: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_32: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_37: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_41: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_45: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_46: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_50: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_55: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_56: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_60: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_61: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_65: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_66: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_72: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_78: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_83: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_88: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_93: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_99: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_105: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_110: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_115: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_120: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_128: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_129: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_135: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_136: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_138: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_142: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_143: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_144: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_148: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_149: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_154: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_155: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_156: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_160: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_161: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_165: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_166: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_169: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_170: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_173: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_174: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_175: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_176: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_177: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_178: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_179: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_180: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_181: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_182: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_187: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_188: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_189: Arc<str> = Arc::<str>::from("");
let mut v_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_194: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_199: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_203: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Arc<str> = Arc::<str>::from("");
let mut t_206: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_207: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_208: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_212: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_213: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_217: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_218: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_222: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_223: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_227: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_228: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_229: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_230: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_234: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_235: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_236: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_240: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_241: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_245: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_246: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_247: Arc<str> = Arc::<str>::from("");
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_250: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_251: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_255: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_256: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_257: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_261: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_262: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_263: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_267: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_268: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_272: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_273: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_277: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_278: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_282: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_283: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_284: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_285: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_286: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_290: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_291: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_292: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_293: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Arc<str> = Arc::<str>::from("");
let mut t_296: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_297: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_298: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_299: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_300: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_301: Arc<str> = Arc::<str>::from("");
let mut t_302: Arc<str> = Arc::<str>::from("");
let mut t_303: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_304: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_305: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_306: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_310: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_311: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_312: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Arc<str> = Arc::<str>::from("");
let mut t_315: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_316: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_317: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_318: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_319: Arc<str> = Arc::<str>::from("");
let mut t_320: Arc<str> = Arc::<str>::from("");
let mut t_321: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_322: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_323: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_324: Arc<str> = Arc::<str>::from("");
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_327: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_328: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_331: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_332: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_333: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_334: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.primary/loop0");
t_0 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a1, Arc::<str>::from("]"));
t_1 = t_0.f_0.clone();
if (t_1) != 0 {
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(a0)) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_2)) };
t_4 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_3)) };
t_5 = t_0.f_1.clone();
r_334 = Tstd_Tuple2_47d36745 { f_0: t_4, f_1: t_5 };
} else {
t_6 = Big::S(0i64);
t_7 = __nm_bofu((((a0.len() as u64)) as u128));
t_8 = __nm_blt(t_6, t_7);
if (t_8) != 0 {
t_9 = t_0.f_1.clone();
t_10 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_9, Arc::<str>::from(","));
t_11 = t_10.f_0.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_12 = __f0.clone();
t_13 = t_10.f_1.clone();
t_14 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(t_13);
t_15 = t_14.f_0.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_16 = __f0.clone();
{ let __nm_s = v_16.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_17 = __f0.clone();
t_18 = { let mut __t = a0; let __v = v_17; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.primary/loop0", &mut __t, __v); __t };
t_19 = t_14.f_1.clone();
tcp_a0 = t_18;
tcp_a1 = t_19;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
t_22 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_23 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_22));
t_24 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_23)) };
t_25 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_24, f_1: t_25 };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
t_29 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_30 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_29));
t_31 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_30)) };
t_32 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_31, f_1: t_32 };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_33 = __f0.clone();
t_34 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_35 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_34));
t_36 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_35)) };
t_37 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_36, f_1: t_37 };
}
__nm_Tstrata_types_Expr::C4 => {
t_38 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_39 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_38));
t_40 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_39)) };
t_41 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_40, f_1: t_41 };
}
__nm_Tstrata_types_Expr::C5 => {
t_42 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_43 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_42));
t_44 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_43)) };
t_45 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_44, f_1: t_45 };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_46 = __f0.clone();
t_47 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_48 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_47));
t_49 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_48)) };
t_50 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_49, f_1: t_50 };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_53 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_52));
t_54 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_53)) };
t_55 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_54, f_1: t_55 };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_56 = __f0.clone();
t_57 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_58 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_57));
t_59 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_58)) };
t_60 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_59, f_1: t_60 };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_61 = __f0.clone();
t_62 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_63 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_62));
t_64 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_63)) };
t_65 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_64, f_1: t_65 };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
v_68 = __f2.clone();
t_69 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_70 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_69));
t_71 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_70)) };
t_72 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_71, f_1: t_72 };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
t_75 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_76 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_75));
t_77 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_76)) };
t_78 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_77, f_1: t_78 };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_79 = __f0.clone();
t_80 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_81 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_80));
t_82 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_81)) };
t_83 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_82, f_1: t_83 };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_84 = __f0.clone();
t_85 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_86 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_85));
t_87 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_86)) };
t_88 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_87, f_1: t_88 };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_89 = __f0.clone();
t_90 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_91 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_90));
t_92 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_91)) };
t_93 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_92, f_1: t_93 };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
t_96 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_97 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_96));
t_98 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_97)) };
t_99 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_98, f_1: t_99 };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
t_102 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_103 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_102));
t_104 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_103)) };
t_105 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_104, f_1: t_105 };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_106 = __f0.clone();
t_107 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_108 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_107));
t_109 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_108)) };
t_110 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_109, f_1: t_110 };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_111 = __f0.clone();
t_112 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_113 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_112));
t_114 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_113)) };
t_115 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_114, f_1: t_115 };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_116 = __f0.clone();
t_117 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_118 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_117));
t_119 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_118)) };
t_120 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_119, f_1: t_120 };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
v_123 = __f2.clone();
v_124 = __f3.clone();
t_125 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_126 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_125));
t_127 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_126)) };
t_128 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_127, f_1: t_128 };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
v_131 = __f2.clone();
t_132 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_133 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_132));
t_134 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_133)) };
t_135 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_134, f_1: t_135 };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_136 = __f0.clone();
v_137 = __f1.clone();
v_138 = __f2.clone();
t_139 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_140 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_139));
t_141 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_140)) };
t_142 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_141, f_1: t_142 };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
t_145 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_146 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_145));
t_147 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_146)) };
t_148 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_147, f_1: t_148 };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_149 = __f0.clone();
v_150 = __f1.clone();
t_151 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_152 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_151));
t_153 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_152)) };
t_154 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_153, f_1: t_154 };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_155 = __f0.clone();
v_156 = __f1.clone();
t_157 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_158 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_157));
t_159 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_158)) };
t_160 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_159, f_1: t_160 };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_161 = __f0.clone();
t_162 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_16);
t_163 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_162));
t_164 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_163)) };
t_165 = t_14.f_1.clone();
r_166 = Tstd_Tuple2_47d36745 { f_0: t_164, f_1: t_165 };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_166;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_167 = __f0.clone();
t_168 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_167)) };
t_169 = t_14.f_1.clone();
r_170 = Tstd_Tuple2_47d36745 { f_0: t_168, f_1: t_169 };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_170;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_171 = __f0.clone();
t_172 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_171)) };
t_173 = t_10.f_1.clone();
r_174 = Tstd_Tuple2_47d36745 { f_0: t_172, f_1: t_173 };
}
_ => {
__nm_trap();
}
}
}
r_333 = r_174;
} else {
t_175 = t_0.f_1.clone();
t_176 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(t_175);
t_177 = t_176.f_0.clone();
{ let __nm_s = t_177;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_178 = __f0.clone();
{ let __nm_s = v_178.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_179 = __f0.clone();
t_180 = { let mut __t = a0; let __v = v_179; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.primary/loop0", &mut __t, __v); __t };
t_181 = t_176.f_1.clone();
tcp_a0 = t_180;
tcp_a1 = t_181;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_182 = __f0.clone();
v_183 = __f1.clone();
t_184 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_185 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_184));
t_186 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_185)) };
t_187 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_186, f_1: t_187 };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_188 = __f0.clone();
v_189 = __f1.clone();
v_190 = __f2.clone();
t_191 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_192 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_191));
t_193 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_192)) };
t_194 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_193, f_1: t_194 };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_195 = __f0.clone();
t_196 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_197 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_196));
t_198 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_197)) };
t_199 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_198, f_1: t_199 };
}
__nm_Tstrata_types_Expr::C4 => {
t_200 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_201 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_200));
t_202 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_201)) };
t_203 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_202, f_1: t_203 };
}
__nm_Tstrata_types_Expr::C5 => {
t_204 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_205 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_204));
t_206 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_205)) };
t_207 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_206, f_1: t_207 };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_208 = __f0.clone();
t_209 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_210 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_209));
t_211 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_210)) };
t_212 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_211, f_1: t_212 };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_213 = __f0.clone();
t_214 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_215 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_214));
t_216 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_215)) };
t_217 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_216, f_1: t_217 };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_218 = __f0.clone();
t_219 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_220 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_219));
t_221 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_220)) };
t_222 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_221, f_1: t_222 };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_223 = __f0.clone();
t_224 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_225 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_224));
t_226 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_225)) };
t_227 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_226, f_1: t_227 };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_228 = __f0.clone();
v_229 = __f1.clone();
v_230 = __f2.clone();
t_231 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_232 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_231));
t_233 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_232)) };
t_234 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_233, f_1: t_234 };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_235 = __f0.clone();
v_236 = __f1.clone();
t_237 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_238 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_237));
t_239 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_238)) };
t_240 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_239, f_1: t_240 };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_241 = __f0.clone();
t_242 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_243 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_242));
t_244 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_243)) };
t_245 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_244, f_1: t_245 };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_246 = __f0.clone();
t_247 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_248 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_247));
t_249 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_248)) };
t_250 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_249, f_1: t_250 };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_251 = __f0.clone();
t_252 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_253 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_252));
t_254 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_253)) };
t_255 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_254, f_1: t_255 };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_256 = __f0.clone();
v_257 = __f1.clone();
t_258 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_259 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_258));
t_260 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_259)) };
t_261 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_260, f_1: t_261 };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_262 = __f0.clone();
v_263 = __f1.clone();
t_264 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_265 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_264));
t_266 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_265)) };
t_267 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_266, f_1: t_267 };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_268 = __f0.clone();
t_269 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_270 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_269));
t_271 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_270)) };
t_272 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_271, f_1: t_272 };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_273 = __f0.clone();
t_274 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_275 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_274));
t_276 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_275)) };
t_277 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_276, f_1: t_277 };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_278 = __f0.clone();
t_279 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_280 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_279));
t_281 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_280)) };
t_282 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_281, f_1: t_282 };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_283 = __f0.clone();
v_284 = __f1.clone();
v_285 = __f2.clone();
v_286 = __f3.clone();
t_287 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_288 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_287));
t_289 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_288)) };
t_290 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_289, f_1: t_290 };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_291 = __f0.clone();
v_292 = __f1.clone();
v_293 = __f2.clone();
t_294 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_295 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_294));
t_296 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_295)) };
t_297 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_296, f_1: t_297 };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_298 = __f0.clone();
v_299 = __f1.clone();
v_300 = __f2.clone();
t_301 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_302 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_301));
t_303 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_302)) };
t_304 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_303, f_1: t_304 };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_305 = __f0.clone();
v_306 = __f1.clone();
t_307 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_308 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_307));
t_309 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_308)) };
t_310 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_309, f_1: t_310 };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_311 = __f0.clone();
v_312 = __f1.clone();
t_313 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_314 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_313));
t_315 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_314)) };
t_316 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_315, f_1: t_316 };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_317 = __f0.clone();
v_318 = __f1.clone();
t_319 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_320 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_319));
t_321 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_320)) };
t_322 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_321, f_1: t_322 };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_323 = __f0.clone();
t_324 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_178);
t_325 = __nm_cat(&*(Arc::<str>::from("a list holds literals only, found ")), &*(t_324));
t_326 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_325)) };
t_327 = t_176.f_1.clone();
r_328 = Tstd_Tuple2_47d36745 { f_0: t_326, f_1: t_327 };
}
_ => {
__nm_trap();
}
}
}
r_332 = r_328;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_329 = __f0.clone();
t_330 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_329)) };
t_331 = t_176.f_1.clone();
r_332 = Tstd_Tuple2_47d36745 { f_0: t_330, f_1: t_331 };
}
_ => {
__nm_trap();
}
}
}
r_333 = r_332;
}
r_334 = r_333;
}
return r_334;
}
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_a02415b7(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_1: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_5: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_8: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_9: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_8d466fb3(a0);
t_1 = t_0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_2 = __f0.clone();
t_3 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_4 = { let mut __t = t_3; let __v = v_2; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_0", &mut __t, __v); __t };
t_5 = t_0.f_1.clone();
r_9 = k_strata_kernel_model_core_tenant_rule_lan_b8bf4ea6_u(t_4, t_5);
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_6 = __f0.clone();
t_7 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_6)) };
t_8 = t_0.f_1.clone();
r_9 = Tstd_Tuple2_47d36745 { f_0: t_7, f_1: t_8 };
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_3: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_4: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_7: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_8: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_11: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_12: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_13: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_14: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(a0, Arc::<str>::from("not"));
t_1 = t_0.f_0.clone();
if (t_1) != 0 {
t_2 = t_0.f_1.clone();
t_3 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(t_2);
t_4 = t_3.f_0.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_5 = __f0.clone();
t_6 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_5)) };
t_7 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_6)) };
t_8 = t_3.f_1.clone();
r_12 = Tstd_Tuple2_47d36745 { f_0: t_7, f_1: t_8 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_9)) };
t_11 = t_3.f_1.clone();
r_12 = Tstd_Tuple2_47d36745 { f_0: t_10, f_1: t_11 };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_12;
} else {
t_13 = t_0.f_1.clone();
r_14 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1(t_13);
}
return r_14;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_a8ad84eb(mut a0: u8) -> i64 {
return (9007199254740991u64 as i64);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_aa42b699_u(mut a0: Arc<Vec<u32>>, mut a1: Big, mut a2: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: u32 = 0u32;
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut r_6: Big = Big::default();
let mut r_7: Big = Big::default();
let mut tcp_a0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Big = Big::default();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop1");
t_0 = __nm_blt(a2.clone(), a1.clone());
if (t_0) != 0 {
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_1, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop1", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_3 = k_std_char_is_ascii_digit_17c11b4a(t_2);
if (t_3) != 0 {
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
let mut t_0: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_3: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_4: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_7: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_10: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_11: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut r_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_18: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_19: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_20: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_1/loop0");
t_0 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(a1, Arc::<str>::from("and"));
t_1 = t_0.f_0.clone();
if (t_1) != 0 {
t_2 = t_0.f_1.clone();
t_3 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(t_2);
t_4 = t_3.f_0.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_5 = __f0.clone();
t_6 = { let mut __t = a0; let __v = v_5; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_1/loop0", &mut __t, __v); __t };
t_7 = t_3.f_1.clone();
tcp_a0 = t_6;
tcp_a1 = t_7;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_8 = __f0.clone();
t_9 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_8)) };
t_10 = t_3.f_1.clone();
r_11 = Tstd_Tuple2_47d36745 { f_0: t_9, f_1: t_10 };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_11;
} else {
t_12 = __nm_bofu((((a0.len() as u64)) as u128));
t_13 = Big::S(1i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
t_15 = Big::S(0i64);
t_16 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.level_1/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_17 = a0[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
} else {
r_17 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(a0)) };
}
t_18 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(r_17)) };
t_19 = t_0.f_1.clone();
r_20 = Tstd_Tuple2_47d36745 { f_0: t_18, f_1: t_19 };
}
return r_20;
}
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_b643c33d(mut a0: u32) -> u8 {
return k_std_char_is_emoji_modifier_base_30ed1578(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_b8bf4ea6_u(mut a0: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_3: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_4: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_7: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_10: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_11: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut r_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_18: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_19: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_20: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_0/loop0");
t_0 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(a1, Arc::<str>::from("or"));
t_1 = t_0.f_0.clone();
if (t_1) != 0 {
t_2 = t_0.f_1.clone();
t_3 = k_strata_kernel_model_core_tenant_rule_lan_8d466fb3(t_2);
t_4 = t_3.f_0.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_5 = __f0.clone();
t_6 = { let mut __t = a0; let __v = v_5; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_0/loop0", &mut __t, __v); __t };
t_7 = t_3.f_1.clone();
tcp_a0 = t_6;
tcp_a1 = t_7;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_8 = __f0.clone();
t_9 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_8)) };
t_10 = t_3.f_1.clone();
r_11 = Tstd_Tuple2_47d36745 { f_0: t_9, f_1: t_10 };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_11;
} else {
t_12 = __nm_bofu((((a0.len() as u64)) as u128));
t_13 = Big::S(1i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
t_15 = Big::S(0i64);
t_16 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.level_0/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_17 = a0[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
} else {
r_17 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(a0)) };
}
t_18 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(r_17)) };
t_19 = t_0.f_1.clone();
r_20 = Tstd_Tuple2_47d36745 { f_0: t_18, f_1: t_19 };
}
return r_20;
}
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_3: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_4: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut t_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_8: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_11: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_12: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_13: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_14: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_17: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_18: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_20: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut t_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_25: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_26: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_27: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_28: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_29: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_30: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_4/loop0");
t_0 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a1, Arc::<str>::from("+"));
t_1 = t_0.f_0.clone();
if (t_1) != 0 {
t_2 = t_0.f_1.clone();
t_3 = k_strata_kernel_model_core_tenant_rule_lan_87621417(t_2);
t_4 = t_3.f_0.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_5 = __f0.clone();
t_6 = Tstrata_types_ArithOp { v: Arc::new(__nm_Tstrata_types_ArithOp::C0) };
t_7 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(t_6, a0, v_5)) };
t_8 = t_3.f_1.clone();
tcp_a0 = t_7;
tcp_a1 = t_8;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_9)) };
t_11 = t_3.f_1.clone();
r_12 = Tstd_Tuple2_47d36745 { f_0: t_10, f_1: t_11 };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_12;
} else {
t_13 = t_0.f_1.clone();
t_14 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_13, Arc::<str>::from("-"));
t_15 = t_14.f_0.clone();
if (t_15) != 0 {
t_16 = t_14.f_1.clone();
t_17 = k_strata_kernel_model_core_tenant_rule_lan_87621417(t_16);
t_18 = t_17.f_0.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_19 = __f0.clone();
t_20 = Tstrata_types_ArithOp { v: Arc::new(__nm_Tstrata_types_ArithOp::C1) };
t_21 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(t_20, a0, v_19)) };
t_22 = t_17.f_1.clone();
tcp_a0 = t_21;
tcp_a1 = t_22;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_23 = __f0.clone();
t_24 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_23)) };
t_25 = t_17.f_1.clone();
r_26 = Tstd_Tuple2_47d36745 { f_0: t_24, f_1: t_25 };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_26;
} else {
t_27 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a0)) };
t_28 = t_14.f_1.clone();
r_29 = Tstd_Tuple2_47d36745 { f_0: t_27, f_1: t_28 };
}
r_30 = r_29;
}
return r_30;
}
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c52634fa(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Option_2ae9e396 {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut r_8: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = a0.f_0.clone();
t_2 = __nm_bofu((((t_1.len() as u64)) as u128));
t_3 = __nm_blt(t_0, t_2);
if (t_3) != 0 {
t_4 = a0.f_0.clone();
t_5 = a0.f_1.clone();
t_6 = __nm_bofu((((t_4.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.peek", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = t_4[__nm_ix(((__nm_btos(t_5)) as u64))].clone();
r_8 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C1(t_7)) };
} else {
r_8 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C0) };
}
return r_8;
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_6: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_9: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_6525f067 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>);
let mut t_13: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_14: u8 = 0u8;
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_16: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_17: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut r_21: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_28: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_29: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_30: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_31: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_32: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_39: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_41: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_42: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_44: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_45: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_46: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_47: u8 = 0u8;
let mut t_48: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut r_50: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_53: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_54: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_55: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut v_60: u8 = 0u8;
let mut t_61: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_62: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_63: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_64: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut v_66: Arc<str> = Arc::<str>::from("");
let mut r_67: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_68: Arc<str> = Arc::<str>::from("");
let mut r_69: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_70: u8 = 0u8;
let mut t_71: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_72: Arc<str> = Arc::<str>::from("");
let mut r_73: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_74: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_75: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_76: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_78: u64 = 0u64;
let mut t_79: u64 = 0u64;
let mut v_81: u8 = 0u8;
let mut t_82: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_83: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_84: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_85: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_86: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut r_88: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_89: Arc<str> = Arc::<str>::from("");
let mut r_90: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_91: u8 = 0u8;
let mut t_92: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut r_94: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_95: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_98: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_99: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_100: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_101: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_102: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_103: u8 = 0u8;
let mut t_104: u8 = 0u8;
let mut t_105: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_106: u8 = 0u8;
let mut t_107: u8 = 0u8;
let mut t_108: u8 = 0u8;
let mut t_109: u8 = 0u8;
let mut t_110: u8 = 0u8;
let mut t_111: u8 = 0u8;
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_118: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_119: Arc<str> = Arc::<str>::from("");
let mut r_120: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_121: Arc<str> = Arc::<str>::from("");
let mut r_122: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_123: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_124: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_125: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_126: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_127: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_128: u8 = 0u8;
let mut t_129: u8 = 0u8;
let mut t_130: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_131: u8 = 0u8;
let mut t_132: u8 = 0u8;
let mut t_133: u8 = 0u8;
let mut t_134: u8 = 0u8;
let mut t_135: u8 = 0u8;
let mut t_136: u8 = 0u8;
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_143: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_144: Arc<str> = Arc::<str>::from("");
let mut r_145: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_146: Arc<str> = Arc::<str>::from("");
let mut r_147: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_148: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_149: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_150: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_151: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_152: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_153: u8 = 0u8;
let mut t_154: u8 = 0u8;
let mut t_155: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_156: u8 = 0u8;
let mut t_157: u8 = 0u8;
let mut t_158: u8 = 0u8;
let mut t_159: u8 = 0u8;
let mut t_160: u8 = 0u8;
let mut t_161: u8 = 0u8;
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_168: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_169: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_170: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_171: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_172: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_173: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_174: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_175: u8 = 0u8;
let mut t_176: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_177: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_178: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_179: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_180: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_181: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_182: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_183: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_184: u8 = 0u8;
let mut t_185: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_186: Arc<str> = Arc::<str>::from("");
let mut r_187: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_188: Arc<str> = Arc::<str>::from("");
let mut r_189: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_190: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_191: Arc<str> = Arc::<str>::from("");
let mut r_192: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_193: Arc<str> = Arc::<str>::from("");
let mut r_194: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_195: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_196: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_197: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_198: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_199: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_200: u8 = 0u8;
let mut t_201: u8 = 0u8;
let mut t_202: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_203: u8 = 0u8;
let mut t_204: u8 = 0u8;
let mut t_205: u8 = 0u8;
let mut t_206: u8 = 0u8;
let mut t_207: u8 = 0u8;
let mut t_208: u8 = 0u8;
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_215: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_216: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_217: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_218: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_219: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_220: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_221: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_222: u8 = 0u8;
let mut t_223: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_224: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_225: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_226: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_227: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_228: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_229: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_230: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_231: u8 = 0u8;
let mut t_232: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_233: Arc<str> = Arc::<str>::from("");
let mut r_234: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_235: Arc<str> = Arc::<str>::from("");
let mut r_236: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_237: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_238: Arc<str> = Arc::<str>::from("");
let mut r_239: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_240: Arc<str> = Arc::<str>::from("");
let mut r_241: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_242: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_243: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_244: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_245: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_246: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_247: u8 = 0u8;
let mut t_248: u8 = 0u8;
let mut t_249: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_250: u8 = 0u8;
let mut t_251: u8 = 0u8;
let mut t_252: u8 = 0u8;
let mut t_253: u8 = 0u8;
let mut t_254: u8 = 0u8;
let mut t_255: u8 = 0u8;
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_262: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_263: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_264: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_265: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_266: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_267: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_268: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_269: u8 = 0u8;
let mut t_270: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_271: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_272: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_273: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_274: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_275: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_276: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_277: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_278: u8 = 0u8;
let mut t_279: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_280: Arc<str> = Arc::<str>::from("");
let mut r_281: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_282: Arc<str> = Arc::<str>::from("");
let mut r_283: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_284: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_285: Arc<str> = Arc::<str>::from("");
let mut r_286: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_287: Arc<str> = Arc::<str>::from("");
let mut r_288: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_289: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_290: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_291: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_292: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_293: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_294: u8 = 0u8;
let mut t_295: u8 = 0u8;
let mut t_296: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_297: u8 = 0u8;
let mut t_298: u8 = 0u8;
let mut t_299: u8 = 0u8;
let mut t_300: u8 = 0u8;
let mut t_301: u8 = 0u8;
let mut t_302: u8 = 0u8;
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut t_306: Arc<str> = Arc::<str>::from("");
let mut t_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_309: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_310: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_311: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_312: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_313: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_314: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_315: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_316: u8 = 0u8;
let mut t_317: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_318: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_319: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_320: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_321: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_322: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_323: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_324: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_325: u8 = 0u8;
let mut t_326: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_327: Arc<str> = Arc::<str>::from("");
let mut r_328: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_329: Arc<str> = Arc::<str>::from("");
let mut r_330: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_331: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_332: Arc<str> = Arc::<str>::from("");
let mut r_333: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_334: Arc<str> = Arc::<str>::from("");
let mut r_335: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_336: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_337: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_338: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_339: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_340: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_341: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_342: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_343: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_344: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_345: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_346: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_347: u8 = 0u8;
let mut t_348: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_349: Arc<str> = Arc::<str>::from("");
let mut r_350: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_351: Arc<str> = Arc::<str>::from("");
let mut r_352: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_353: Arc<str> = Arc::<str>::from("");
let mut r_354: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_355: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_356: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_357: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_358: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_359: Arc<str> = Arc::<str>::from("");
let mut r_360: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_361: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_362: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_363: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_364: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_365: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_366: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_367: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_368: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_369: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_370: u8 = 0u8;
let mut t_371: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_372: Arc<str> = Arc::<str>::from("");
let mut r_373: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_374: Arc<str> = Arc::<str>::from("");
let mut r_375: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_376: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_377: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_378: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_379: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_380: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_381: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_382: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_383: u8 = 0u8;
let mut t_384: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_385: Arc<str> = Arc::<str>::from("");
let mut r_386: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_387: Arc<str> = Arc::<str>::from("");
let mut r_388: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_389: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_390: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_391: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_392: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_393: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_394: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_395: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_396: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_397: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_398: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_399: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_400: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_401: u8 = 0u8;
let mut t_402: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_403: u8 = 0u8;
let mut t_404: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_405: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_406: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_407: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_408: u8 = 0u8;
let mut t_409: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_410: Arc<str> = Arc::<str>::from("");
let mut r_411: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_412: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_413: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_414: Arc<str> = Arc::<str>::from("");
let mut r_415: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_416: Arc<str> = Arc::<str>::from("");
let mut r_417: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_418: Arc<str> = Arc::<str>::from("");
let mut r_419: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_420: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_421: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_422: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_423: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_424: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_425: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_426: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_427: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_428: u8 = 0u8;
let mut t_429: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_430: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_431: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_432: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_433: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_434: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_435: u8 = 0u8;
let mut t_436: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_437: Arc<str> = Arc::<str>::from("");
let mut r_438: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_439: Arc<str> = Arc::<str>::from("");
let mut r_440: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_441: Arc<str> = Arc::<str>::from("");
let mut r_442: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_443: Arc<str> = Arc::<str>::from("");
let mut r_444: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_445: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_446: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_447: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_448: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_449: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_450: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_451: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_452: u8 = 0u8;
let mut t_453: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_454: Arc<str> = Arc::<str>::from("");
let mut r_455: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_456: Arc<str> = Arc::<str>::from("");
let mut r_457: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_458: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_459: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_460: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_461: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_462: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_463: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_464: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_465: u8 = 0u8;
let mut t_466: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_467: Arc<str> = Arc::<str>::from("");
let mut r_468: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_469: Arc<str> = Arc::<str>::from("");
let mut r_470: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_471: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_472: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_473: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_474: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_475: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_476: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_477: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_478: u8 = 0u8;
let mut t_479: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_480: Arc<str> = Arc::<str>::from("");
let mut r_481: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_482: Arc<str> = Arc::<str>::from("");
let mut r_483: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_484: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_485: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_486: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_487: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_488: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_489: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_490: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_491: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_492: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_493: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_494: u8 = 0u8;
let mut t_495: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_496: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_497: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_498: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_499: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_500: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_501: u8 = 0u8;
let mut t_502: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_503: Arc<str> = Arc::<str>::from("");
let mut t_504: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_505: Arc<str> = Arc::<str>::from("");
let mut t_506: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>>);
let mut t_507: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_6525f067 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>);
let mut t_508: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_509: u8 = 0u8;
let mut t_510: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_511: Arc<str> = Arc::<str>::from("");
let mut r_512: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_513: Arc<str> = Arc::<str>::from("");
let mut r_514: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_515: Arc<str> = Arc::<str>::from("");
let mut r_516: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_517: Arc<str> = Arc::<str>::from("");
let mut r_518: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_519: Arc<str> = Arc::<str>::from("");
let mut r_520: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_521: Arc<str> = Arc::<str>::from("");
let mut r_522: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_523: Arc<str> = Arc::<str>::from("");
let mut r_524: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_525: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_526: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_527: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_528: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_529: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_530: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_531: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_532: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_533: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_534: u8 = 0u8;
let mut t_535: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_536: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_537: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_538: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_539: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_540: u8 = 0u8;
let mut t_541: u8 = 0u8;
let mut t_542: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_543: u8 = 0u8;
let mut t_544: u8 = 0u8;
let mut t_545: u8 = 0u8;
let mut t_546: u8 = 0u8;
let mut t_547: u8 = 0u8;
let mut t_548: u8 = 0u8;
let mut t_549: Arc<str> = Arc::<str>::from("");
let mut t_550: Arc<str> = Arc::<str>::from("");
let mut t_551: Arc<str> = Arc::<str>::from("");
let mut t_552: Arc<str> = Arc::<str>::from("");
let mut t_553: Arc<str> = Arc::<str>::from("");
let mut t_554: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_555: u8 = 0u8;
let mut r_556: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_557: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_558: Arc<str> = Arc::<str>::from("");
let mut r_559: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_560: Arc<str> = Arc::<str>::from("");
let mut r_561: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_562: Arc<str> = Arc::<str>::from("");
let mut r_563: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_564: Arc<str> = Arc::<str>::from("");
let mut r_565: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_566: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_567: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_568: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_569: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_570: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_571: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_572: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_573: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_574: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_575: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_576: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_577: u8 = 0u8;
let mut t_578: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_579: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_580: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_581: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_582: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_583: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_584: u8 = 0u8;
let mut v_585: Arc<str> = Arc::<str>::from("");
let mut r_586: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_587: Arc<str> = Arc::<str>::from("");
let mut r_588: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_589: Arc<str> = Arc::<str>::from("");
let mut r_590: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_591: Arc<str> = Arc::<str>::from("");
let mut r_592: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_593: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_594: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_595: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_596: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_597: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_598: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_599: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_600: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_601: u8 = 0u8;
let mut t_602: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_603: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_604: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_605: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_606: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_607: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_608: u8 = 0u8;
let mut v_609: Arc<str> = Arc::<str>::from("");
let mut r_610: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_611: Arc<str> = Arc::<str>::from("");
let mut r_612: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_613: Arc<str> = Arc::<str>::from("");
let mut r_614: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_615: Arc<str> = Arc::<str>::from("");
let mut r_616: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_617: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_618: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_619: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_620: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_621: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_622: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_623: u8 = 0u8;
let mut t_624: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_625: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_626: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_627: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_628: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_629: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_630: u8 = 0u8;
let mut t_631: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_632: Arc<str> = Arc::<str>::from("");
let mut r_633: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_634: Arc<str> = Arc::<str>::from("");
let mut r_635: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_636: Arc<str> = Arc::<str>::from("");
let mut r_637: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_638: Arc<str> = Arc::<str>::from("");
let mut r_639: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_640: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_641: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_642: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_643: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_644: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_645: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_646: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_647: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_648: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_649: u8 = 0u8;
let mut t_650: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_651: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_652: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_653: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_654: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_655: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_656: u8 = 0u8;
let mut t_657: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_658: Arc<str> = Arc::<str>::from("");
let mut r_659: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_660: Arc<str> = Arc::<str>::from("");
let mut r_661: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_662: Arc<str> = Arc::<str>::from("");
let mut r_663: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_664: Arc<str> = Arc::<str>::from("");
let mut r_665: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_666: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_667: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_668: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_669: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_670: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_671: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_672: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_673: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_674: u8 = 0u8;
let mut t_675: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_676: Arc<str> = Arc::<str>::from("");
let mut r_677: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_678: Arc<str> = Arc::<str>::from("");
let mut r_679: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_680: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_681: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_682: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_683: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_684: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_685: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_686: u8 = 0u8;
let mut t_687: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_688: Arc<str> = Arc::<str>::from("");
let mut r_689: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_690: Arc<str> = Arc::<str>::from("");
let mut r_691: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_692: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_693: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_694: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_695: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_696: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_697: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_698: u8 = 0u8;
let mut t_699: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_700: Arc<str> = Arc::<str>::from("");
let mut r_701: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_702: Arc<str> = Arc::<str>::from("");
let mut r_703: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_704: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_705: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_706: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_707: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_708: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_709: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_710: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_711: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_712: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_713: u8 = 0u8;
let mut t_714: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_715: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_716: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_717: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_718: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_719: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_720: u8 = 0u8;
let mut t_721: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_722: Arc<str> = Arc::<str>::from("");
let mut r_723: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_724: Arc<str> = Arc::<str>::from("");
let mut r_725: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_726: Arc<str> = Arc::<str>::from("");
let mut r_727: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_728: Arc<str> = Arc::<str>::from("");
let mut r_729: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_730: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_731: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_732: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_733: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_734: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_735: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_736: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_737: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_738: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_739: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_740: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_741: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_742: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_743: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_744: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_745: u8 = 0u8;
let mut t_746: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_747: Arc<str> = Arc::<str>::from("");
let mut r_748: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_749: Arc<str> = Arc::<str>::from("");
let mut r_750: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_751: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_78636de6(v_0);
r_751 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_1)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
t_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_5 = k_strata_kernel_model_core_tenant_rule_lan_0a42b42b_u(a1, t_4, v_2, v_3);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_6 = __f0.clone();
r_8 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_6)) };
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_7 = __f0.clone();
r_8 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_7)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
t_12 = a1.f_1.clone();
t_13 = (&*(t_12))(v_10.clone());
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_14 = __f0.clone();
t_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_10)) };
t_16 = k_strata_kernel_model_core_tenant_rule_lan_0a42b42b_u(a1, t_15, v_9, v_11);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_17 = __f0.clone();
r_19 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_17)) };
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_18 = __f0.clone();
r_19 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_20 = __f0.clone();
r_21 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_21;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_22 = __f0.clone();
t_23 = a1.f_3.clone();
t_24 = (&*(t_23))(v_22.clone());
t_25 = ((t_24) ^ (1u8));
if (t_25) != 0 {
t_26 = __nm_cat(&*(Arc::<str>::from("undeclared parameter ")), &*(v_22));
r_28 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_26)) };
} else {
t_27 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
r_28 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_27)) };
}
r_751 = r_28;
}
__nm_Tstrata_types_Expr::C4 => {
t_29 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
r_751 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_29)) };
}
__nm_Tstrata_types_Expr::C5 => {
t_30 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
r_751 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_30)) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_31 = __f0.clone();
t_32 = a1.f_4.clone();
t_33 = v_31.f_0.clone();
t_34 = (&*(t_32))(t_33);
t_35 = ((t_34) ^ (1u8));
if (t_35) != 0 {
t_36 = v_31.f_0.clone();
t_37 = __nm_cat(&*(Arc::<str>::from("unknown role ")), &*(t_36));
r_39 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_37)) };
} else {
t_38 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_39 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_38)) };
}
r_751 = r_39;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_40 = __f0.clone();
t_41 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_40, a1);
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_42 = __f0.clone();
t_43 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_44 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
t_45 = { let mut __t = t_43; let __v = t_44; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_46 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_42, t_45, Arc::<str>::from("not"));
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_47 = __f0.clone();
t_48 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_50 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_48)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_49 = __f0.clone();
r_50 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_49)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_50;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_51 = __f0.clone();
r_52 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_52;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_53 = __f0.clone();
t_54 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_55 = t_54;
t_57 = 0u64;
t_58 = (v_53.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.check");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = v_53[__nm_ix(t_57)].clone();
{ let __nm_s = t_55.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_60 = __f0.clone();
t_61 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_56, a1.clone());
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_62 = __f0.clone();
t_63 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_64 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
t_65 = { let mut __t = t_63; let __v = t_64; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
r_67 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_62, t_65, Arc::<str>::from("and/or"));
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_66 = __f0.clone();
r_67 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_67;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_68 = __f0.clone();
r_69 = t_55;
}
_ => {
__nm_trap();
}
}
}
t_55 = r_69;
t_57 = (t_57).wrapping_add(1u64);
}
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_70 = __f0.clone();
t_71 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_73 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_71)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_72 = __f0.clone();
r_73 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_72)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_73;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_74 = __f0.clone();
t_75 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_76 = t_75;
t_78 = 0u64;
t_79 = (v_74.len() as u64);
'l_L_80: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.check");
if ((((t_78) >= (t_79)) as u8)) != 0 {
break 'l_L_80;
} else {
}
t_77 = v_74[__nm_ix(t_78)].clone();
{ let __nm_s = t_76.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_81 = __f0.clone();
t_82 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_77, a1.clone());
{ let __nm_s = t_82;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_83 = __f0.clone();
t_84 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_85 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
t_86 = { let mut __t = t_84; let __v = t_85; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
r_88 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_83, t_86, Arc::<str>::from("and/or"));
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_87 = __f0.clone();
r_88 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_89 = __f0.clone();
r_90 = t_76;
}
_ => {
__nm_trap();
}
}
}
t_76 = r_90;
t_78 = (t_78).wrapping_add(1u64);
}
{ let __nm_s = t_76;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_91 = __f0.clone();
t_92 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_94 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_92)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_93 = __f0.clone();
r_94 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_94;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
v_97 = __f2.clone();
{ let __nm_s = v_95;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_98 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_96, a1.clone());
{ let __nm_s = t_98;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_99 = __f0.clone();
t_100 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_97, a1);
{ let __nm_s = t_100;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_101 = __f0.clone();
t_102 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_103 = k_strata_types_Shape_eq_003b5d33_u(v_99.clone(), t_102);
t_104 = ((t_103) ^ (1u8));
t_105 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_106 = k_strata_types_Shape_eq_003b5d33_u(v_101.clone(), t_105);
t_107 = ((t_106) ^ (1u8));
t_108 = ((t_104) & (t_107));
t_109 = k_strata_types_Shape_eq_003b5d33_u(v_99.clone(), v_101.clone());
t_110 = ((t_109) ^ (1u8));
t_111 = ((t_108) & (t_110));
if (t_111) != 0 {
t_112 = k_strata_kernel_debug_types_Shape_d236c0b5(v_99);
t_113 = __nm_cat(&*(Arc::<str>::from("cannot compare ")), &*(t_112));
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" with ")));
t_115 = k_strata_kernel_debug_types_Shape_d236c0b5(v_101);
t_116 = __nm_cat(&*(t_114), &*(t_115));
r_118 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_116)) };
} else {
t_117 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_118 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_117)) };
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_119 = __f0.clone();
r_120 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_121 = __f0.clone();
r_122 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_336 = r_122;
}
__nm_Tstrata_types_CmpOp::C1 => {
t_123 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_96, a1.clone());
{ let __nm_s = t_123;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_124 = __f0.clone();
t_125 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_97, a1);
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_126 = __f0.clone();
t_127 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_128 = k_strata_types_Shape_eq_003b5d33_u(v_124.clone(), t_127);
t_129 = ((t_128) ^ (1u8));
t_130 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_131 = k_strata_types_Shape_eq_003b5d33_u(v_126.clone(), t_130);
t_132 = ((t_131) ^ (1u8));
t_133 = ((t_129) & (t_132));
t_134 = k_strata_types_Shape_eq_003b5d33_u(v_124.clone(), v_126.clone());
t_135 = ((t_134) ^ (1u8));
t_136 = ((t_133) & (t_135));
if (t_136) != 0 {
t_137 = k_strata_kernel_debug_types_Shape_d236c0b5(v_124);
t_138 = __nm_cat(&*(Arc::<str>::from("cannot compare ")), &*(t_137));
t_139 = __nm_cat(&*(t_138), &*(Arc::<str>::from(" with ")));
t_140 = k_strata_kernel_debug_types_Shape_d236c0b5(v_126);
t_141 = __nm_cat(&*(t_139), &*(t_140));
r_143 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_141)) };
} else {
t_142 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_143 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_142)) };
}
r_145 = r_143;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_144 = __f0.clone();
r_145 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_144)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_145;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_146 = __f0.clone();
r_147 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_146)) };
}
_ => {
__nm_trap();
}
}
}
r_336 = r_147;
}
__nm_Tstrata_types_CmpOp::C2 => {
t_148 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_96, a1.clone());
{ let __nm_s = t_148;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_149 = __f0.clone();
t_150 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_97, a1);
{ let __nm_s = t_150;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_151 = __f0.clone();
t_152 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_153 = k_strata_types_Shape_eq_003b5d33_u(v_149.clone(), t_152);
t_154 = ((t_153) ^ (1u8));
t_155 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_156 = k_strata_types_Shape_eq_003b5d33_u(v_151.clone(), t_155);
t_157 = ((t_156) ^ (1u8));
t_158 = ((t_154) & (t_157));
t_159 = k_strata_types_Shape_eq_003b5d33_u(v_149.clone(), v_151.clone());
t_160 = ((t_159) ^ (1u8));
t_161 = ((t_158) & (t_160));
if (t_161) != 0 {
t_162 = k_strata_kernel_debug_types_Shape_d236c0b5(v_149);
t_163 = __nm_cat(&*(Arc::<str>::from("cannot compare ")), &*(t_162));
t_164 = __nm_cat(&*(t_163), &*(Arc::<str>::from(" with ")));
t_165 = k_strata_kernel_debug_types_Shape_d236c0b5(v_151);
t_166 = __nm_cat(&*(t_164), &*(t_165));
r_190 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_166)) };
} else {
t_167 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_168 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_169 = { let mut __t = t_167; let __v = t_168; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_170 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_171 = { let mut __t = t_169; let __v = t_170; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_172 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_173 = { let mut __t = t_171; let __v = t_172; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_174 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_149, t_173, Arc::<str>::from("ordering"));
{ let __nm_s = t_174;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_175 = __f0.clone();
t_176 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_177 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_178 = { let mut __t = t_176; let __v = t_177; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_179 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_180 = { let mut __t = t_178; let __v = t_179; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_181 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_182 = { let mut __t = t_180; let __v = t_181; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_183 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_151, t_182, Arc::<str>::from("ordering"));
{ let __nm_s = t_183;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_184 = __f0.clone();
t_185 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_187 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_185)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_186 = __f0.clone();
r_187 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_186)) };
}
_ => {
__nm_trap();
}
}
}
r_189 = r_187;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_188 = __f0.clone();
r_189 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_188)) };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
}
r_192 = r_190;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_191 = __f0.clone();
r_192 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_191)) };
}
_ => {
__nm_trap();
}
}
}
r_194 = r_192;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_193 = __f0.clone();
r_194 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_193)) };
}
_ => {
__nm_trap();
}
}
}
r_336 = r_194;
}
__nm_Tstrata_types_CmpOp::C3 => {
t_195 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_96, a1.clone());
{ let __nm_s = t_195;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_196 = __f0.clone();
t_197 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_97, a1);
{ let __nm_s = t_197;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_198 = __f0.clone();
t_199 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_200 = k_strata_types_Shape_eq_003b5d33_u(v_196.clone(), t_199);
t_201 = ((t_200) ^ (1u8));
t_202 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_203 = k_strata_types_Shape_eq_003b5d33_u(v_198.clone(), t_202);
t_204 = ((t_203) ^ (1u8));
t_205 = ((t_201) & (t_204));
t_206 = k_strata_types_Shape_eq_003b5d33_u(v_196.clone(), v_198.clone());
t_207 = ((t_206) ^ (1u8));
t_208 = ((t_205) & (t_207));
if (t_208) != 0 {
t_209 = k_strata_kernel_debug_types_Shape_d236c0b5(v_196);
t_210 = __nm_cat(&*(Arc::<str>::from("cannot compare ")), &*(t_209));
t_211 = __nm_cat(&*(t_210), &*(Arc::<str>::from(" with ")));
t_212 = k_strata_kernel_debug_types_Shape_d236c0b5(v_198);
t_213 = __nm_cat(&*(t_211), &*(t_212));
r_237 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_213)) };
} else {
t_214 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_215 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_216 = { let mut __t = t_214; let __v = t_215; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_217 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_218 = { let mut __t = t_216; let __v = t_217; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_219 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_220 = { let mut __t = t_218; let __v = t_219; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_221 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_196, t_220, Arc::<str>::from("ordering"));
{ let __nm_s = t_221;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_222 = __f0.clone();
t_223 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_224 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_225 = { let mut __t = t_223; let __v = t_224; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_226 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_227 = { let mut __t = t_225; let __v = t_226; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_228 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_229 = { let mut __t = t_227; let __v = t_228; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_230 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_198, t_229, Arc::<str>::from("ordering"));
{ let __nm_s = t_230;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_231 = __f0.clone();
t_232 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_234 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_232)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_233 = __f0.clone();
r_234 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_233)) };
}
_ => {
__nm_trap();
}
}
}
r_236 = r_234;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_235 = __f0.clone();
r_236 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_235)) };
}
_ => {
__nm_trap();
}
}
}
r_237 = r_236;
}
r_239 = r_237;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_238 = __f0.clone();
r_239 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_238)) };
}
_ => {
__nm_trap();
}
}
}
r_241 = r_239;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_240 = __f0.clone();
r_241 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_240)) };
}
_ => {
__nm_trap();
}
}
}
r_336 = r_241;
}
__nm_Tstrata_types_CmpOp::C4 => {
t_242 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_96, a1.clone());
{ let __nm_s = t_242;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_243 = __f0.clone();
t_244 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_97, a1);
{ let __nm_s = t_244;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_245 = __f0.clone();
t_246 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_247 = k_strata_types_Shape_eq_003b5d33_u(v_243.clone(), t_246);
t_248 = ((t_247) ^ (1u8));
t_249 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_250 = k_strata_types_Shape_eq_003b5d33_u(v_245.clone(), t_249);
t_251 = ((t_250) ^ (1u8));
t_252 = ((t_248) & (t_251));
t_253 = k_strata_types_Shape_eq_003b5d33_u(v_243.clone(), v_245.clone());
t_254 = ((t_253) ^ (1u8));
t_255 = ((t_252) & (t_254));
if (t_255) != 0 {
t_256 = k_strata_kernel_debug_types_Shape_d236c0b5(v_243);
t_257 = __nm_cat(&*(Arc::<str>::from("cannot compare ")), &*(t_256));
t_258 = __nm_cat(&*(t_257), &*(Arc::<str>::from(" with ")));
t_259 = k_strata_kernel_debug_types_Shape_d236c0b5(v_245);
t_260 = __nm_cat(&*(t_258), &*(t_259));
r_284 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_260)) };
} else {
t_261 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_262 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_263 = { let mut __t = t_261; let __v = t_262; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_264 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_265 = { let mut __t = t_263; let __v = t_264; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_266 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_267 = { let mut __t = t_265; let __v = t_266; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_268 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_243, t_267, Arc::<str>::from("ordering"));
{ let __nm_s = t_268;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_269 = __f0.clone();
t_270 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_271 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_272 = { let mut __t = t_270; let __v = t_271; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_273 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_274 = { let mut __t = t_272; let __v = t_273; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_275 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_276 = { let mut __t = t_274; let __v = t_275; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_277 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_245, t_276, Arc::<str>::from("ordering"));
{ let __nm_s = t_277;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_278 = __f0.clone();
t_279 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_281 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_279)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_280 = __f0.clone();
r_281 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_280)) };
}
_ => {
__nm_trap();
}
}
}
r_283 = r_281;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_282 = __f0.clone();
r_283 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_282)) };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_283;
}
r_286 = r_284;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_285 = __f0.clone();
r_286 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_285)) };
}
_ => {
__nm_trap();
}
}
}
r_288 = r_286;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_287 = __f0.clone();
r_288 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_287)) };
}
_ => {
__nm_trap();
}
}
}
r_336 = r_288;
}
__nm_Tstrata_types_CmpOp::C5 => {
t_289 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_96, a1.clone());
{ let __nm_s = t_289;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_290 = __f0.clone();
t_291 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_97, a1);
{ let __nm_s = t_291;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_292 = __f0.clone();
t_293 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_294 = k_strata_types_Shape_eq_003b5d33_u(v_290.clone(), t_293);
t_295 = ((t_294) ^ (1u8));
t_296 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_297 = k_strata_types_Shape_eq_003b5d33_u(v_292.clone(), t_296);
t_298 = ((t_297) ^ (1u8));
t_299 = ((t_295) & (t_298));
t_300 = k_strata_types_Shape_eq_003b5d33_u(v_290.clone(), v_292.clone());
t_301 = ((t_300) ^ (1u8));
t_302 = ((t_299) & (t_301));
if (t_302) != 0 {
t_303 = k_strata_kernel_debug_types_Shape_d236c0b5(v_290);
t_304 = __nm_cat(&*(Arc::<str>::from("cannot compare ")), &*(t_303));
t_305 = __nm_cat(&*(t_304), &*(Arc::<str>::from(" with ")));
t_306 = k_strata_kernel_debug_types_Shape_d236c0b5(v_292);
t_307 = __nm_cat(&*(t_305), &*(t_306));
r_331 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_307)) };
} else {
t_308 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_309 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_310 = { let mut __t = t_308; let __v = t_309; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_311 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_312 = { let mut __t = t_310; let __v = t_311; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_313 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_314 = { let mut __t = t_312; let __v = t_313; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_315 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_290, t_314, Arc::<str>::from("ordering"));
{ let __nm_s = t_315;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_316 = __f0.clone();
t_317 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_318 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_319 = { let mut __t = t_317; let __v = t_318; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_320 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_321 = { let mut __t = t_319; let __v = t_320; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_322 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_323 = { let mut __t = t_321; let __v = t_322; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_324 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_292, t_323, Arc::<str>::from("ordering"));
{ let __nm_s = t_324;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_325 = __f0.clone();
t_326 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_328 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_326)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_327 = __f0.clone();
r_328 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_327)) };
}
_ => {
__nm_trap();
}
}
}
r_330 = r_328;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_329 = __f0.clone();
r_330 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_329)) };
}
_ => {
__nm_trap();
}
}
}
r_331 = r_330;
}
r_333 = r_331;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_332 = __f0.clone();
r_333 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_332)) };
}
_ => {
__nm_trap();
}
}
}
r_335 = r_333;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_334 = __f0.clone();
r_335 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_334)) };
}
_ => {
__nm_trap();
}
}
}
r_336 = r_335;
}
_ => {
__nm_trap();
}
}
}
r_751 = r_336;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_337 = __f0.clone();
v_338 = __f1.clone();
t_339 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_337, a1.clone());
{ let __nm_s = t_339;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_340 = __f0.clone();
t_341 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_338, a1);
{ let __nm_s = t_341;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_342 = __f0.clone();
t_343 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_344 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
t_345 = { let mut __t = t_343; let __v = t_344; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_346 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_342, t_345, Arc::<str>::from("in"));
{ let __nm_s = t_346;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_347 = __f0.clone();
t_348 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_350 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_348)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_349 = __f0.clone();
r_350 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_349)) };
}
_ => {
__nm_trap();
}
}
}
r_352 = r_350;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_351 = __f0.clone();
r_352 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_351)) };
}
_ => {
__nm_trap();
}
}
}
r_354 = r_352;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_353 = __f0.clone();
r_354 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_353)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_354;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_355 = __f0.clone();
t_356 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_355, a1);
{ let __nm_s = t_356;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_357 = __f0.clone();
t_358 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_360 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_358)) };
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_359 = __f0.clone();
r_360 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_359)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_360;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_361 = __f0.clone();
t_362 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_361, a1);
{ let __nm_s = t_362;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_363 = __f0.clone();
t_364 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_365 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_366 = { let mut __t = t_364; let __v = t_365; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_367 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
t_368 = { let mut __t = t_366; let __v = t_367; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_369 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_363, t_368, Arc::<str>::from("len"));
{ let __nm_s = t_369;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_370 = __f0.clone();
t_371 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
r_373 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_371)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_372 = __f0.clone();
r_373 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_372)) };
}
_ => {
__nm_trap();
}
}
}
r_375 = r_373;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_374 = __f0.clone();
r_375 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_374)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_375;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_376 = __f0.clone();
t_377 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_376, a1);
{ let __nm_s = t_377;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_378 = __f0.clone();
t_379 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_380 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_381 = { let mut __t = t_379; let __v = t_380; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_382 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_378, t_381, Arc::<str>::from("lower"));
{ let __nm_s = t_382;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_383 = __f0.clone();
t_384 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
r_386 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_384)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_385 = __f0.clone();
r_386 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_385)) };
}
_ => {
__nm_trap();
}
}
}
r_388 = r_386;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_387 = __f0.clone();
r_388 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_387)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_388;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_389 = __f0.clone();
v_390 = __f1.clone();
t_391 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_389, a1.clone());
{ let __nm_s = t_391;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_392 = __f0.clone();
t_393 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_390, a1);
{ let __nm_s = t_393;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_394 = __f0.clone();
t_395 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_396 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_397 = { let mut __t = t_395; let __v = t_396; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_398 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
t_399 = { let mut __t = t_397; let __v = t_398; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_400 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_392.clone(), t_399, Arc::<str>::from("contains"));
{ let __nm_s = t_400;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_401 = __f0.clone();
t_402 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_403 = k_strata_types_Shape_eq_003b5d33_u(v_392, t_402);
if (t_403) != 0 {
t_404 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_405 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_406 = { let mut __t = t_404; let __v = t_405; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_407 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_394, t_406, Arc::<str>::from("contains"));
{ let __nm_s = t_407;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_408 = __f0.clone();
t_409 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_411 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_409)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_410 = __f0.clone();
r_411 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_410)) };
}
_ => {
__nm_trap();
}
}
}
r_413 = r_411;
} else {
t_412 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_413 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_412)) };
}
r_415 = r_413;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_414 = __f0.clone();
r_415 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_414)) };
}
_ => {
__nm_trap();
}
}
}
r_417 = r_415;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_416 = __f0.clone();
r_417 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_416)) };
}
_ => {
__nm_trap();
}
}
}
r_419 = r_417;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_418 = __f0.clone();
r_419 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_418)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_419;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_420 = __f0.clone();
v_421 = __f1.clone();
t_422 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_420, a1.clone());
{ let __nm_s = t_422;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_423 = __f0.clone();
t_424 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_425 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_426 = { let mut __t = t_424; let __v = t_425; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_427 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_423, t_426, Arc::<str>::from("starts_with"));
{ let __nm_s = t_427;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_428 = __f0.clone();
t_429 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_421, a1);
{ let __nm_s = t_429;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_430 = __f0.clone();
t_431 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_432 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_433 = { let mut __t = t_431; let __v = t_432; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_434 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_430, t_433, Arc::<str>::from("starts_with"));
{ let __nm_s = t_434;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_435 = __f0.clone();
t_436 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_438 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_436)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_437 = __f0.clone();
r_438 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_437)) };
}
_ => {
__nm_trap();
}
}
}
r_440 = r_438;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_439 = __f0.clone();
r_440 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_439)) };
}
_ => {
__nm_trap();
}
}
}
r_442 = r_440;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_441 = __f0.clone();
r_442 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_441)) };
}
_ => {
__nm_trap();
}
}
}
r_444 = r_442;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_443 = __f0.clone();
r_444 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_443)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_444;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_445 = __f0.clone();
t_446 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_445, a1);
{ let __nm_s = t_446;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_447 = __f0.clone();
t_448 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_449 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_450 = { let mut __t = t_448; let __v = t_449; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_451 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_447, t_450, Arc::<str>::from("is_slug"));
{ let __nm_s = t_451;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_452 = __f0.clone();
t_453 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_455 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_453)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_454 = __f0.clone();
r_455 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_454)) };
}
_ => {
__nm_trap();
}
}
}
r_457 = r_455;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_456 = __f0.clone();
r_457 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_456)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_457;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_458 = __f0.clone();
t_459 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_458, a1);
{ let __nm_s = t_459;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_460 = __f0.clone();
t_461 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_462 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_463 = { let mut __t = t_461; let __v = t_462; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_464 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_460, t_463, Arc::<str>::from("graphemes"));
{ let __nm_s = t_464;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_465 = __f0.clone();
t_466 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
r_468 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_466)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_467 = __f0.clone();
r_468 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_467)) };
}
_ => {
__nm_trap();
}
}
}
r_470 = r_468;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_469 = __f0.clone();
r_470 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_469)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_470;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_471 = __f0.clone();
t_472 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_471, a1);
{ let __nm_s = t_472;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_473 = __f0.clone();
t_474 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_475 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_476 = { let mut __t = t_474; let __v = t_475; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_477 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_473, t_476, Arc::<str>::from("is_emoji"));
{ let __nm_s = t_477;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_478 = __f0.clone();
t_479 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_481 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_479)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_480 = __f0.clone();
r_481 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_480)) };
}
_ => {
__nm_trap();
}
}
}
r_483 = r_481;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_482 = __f0.clone();
r_483 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_482)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_483;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_484 = __f0.clone();
v_485 = __f1.clone();
v_486 = __f2.clone();
v_487 = __f3.clone();
t_488 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_484, a1.clone());
{ let __nm_s = t_488;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_489 = __f0.clone();
t_490 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_491 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
t_492 = { let mut __t = t_490; let __v = t_491; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_493 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_489, t_492, Arc::<str>::from("ancestor_of"));
{ let __nm_s = t_493;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_494 = __f0.clone();
t_495 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_485, a1.clone());
{ let __nm_s = t_495;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_496 = __f0.clone();
t_497 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_498 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
t_499 = { let mut __t = t_497; let __v = t_498; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_500 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_496, t_499, Arc::<str>::from("ancestor_of"));
{ let __nm_s = t_500;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_501 = __f0.clone();
t_502 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_486);
{ let __nm_s = t_502;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_503 = __f0.clone();
t_504 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_487);
{ let __nm_s = t_504;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_505 = __f0.clone();
t_506 = a1.f_2.clone();
t_507 = (&*(t_506))(v_503);
t_508 = (&*(t_507))(v_505);
{ let __nm_s = t_508;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_509 = __f0.clone();
t_510 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
r_512 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_510)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_511 = __f0.clone();
r_512 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_511)) };
}
_ => {
__nm_trap();
}
}
}
r_514 = r_512;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_513 = __f0.clone();
r_514 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_513)) };
}
_ => {
__nm_trap();
}
}
}
r_516 = r_514;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_515 = __f0.clone();
r_516 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_515)) };
}
_ => {
__nm_trap();
}
}
}
r_518 = r_516;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_517 = __f0.clone();
r_518 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_517)) };
}
_ => {
__nm_trap();
}
}
}
r_520 = r_518;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_519 = __f0.clone();
r_520 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_519)) };
}
_ => {
__nm_trap();
}
}
}
r_522 = r_520;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_521 = __f0.clone();
r_522 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_521)) };
}
_ => {
__nm_trap();
}
}
}
r_524 = r_522;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_523 = __f0.clone();
r_524 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_523)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_524;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_525 = __f0.clone();
v_526 = __f1.clone();
v_527 = __f2.clone();
t_528 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_525, a1.clone());
{ let __nm_s = t_528;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_529 = __f0.clone();
t_530 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_531 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
t_532 = { let mut __t = t_530; let __v = t_531; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_533 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_529, t_532, Arc::<str>::from("if"));
{ let __nm_s = t_533;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_534 = __f0.clone();
t_535 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_526, a1.clone());
{ let __nm_s = t_535;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_536 = __f0.clone();
t_537 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_527, a1);
{ let __nm_s = t_537;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_538 = __f0.clone();
t_539 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_540 = k_strata_types_Shape_eq_003b5d33_u(v_536.clone(), t_539);
t_541 = ((t_540) ^ (1u8));
t_542 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_543 = k_strata_types_Shape_eq_003b5d33_u(v_538.clone(), t_542);
t_544 = ((t_543) ^ (1u8));
t_545 = ((t_541) & (t_544));
t_546 = k_strata_types_Shape_eq_003b5d33_u(v_536.clone(), v_538.clone());
t_547 = ((t_546) ^ (1u8));
t_548 = ((t_545) & (t_547));
if (t_548) != 0 {
t_549 = k_strata_kernel_debug_types_Shape_d236c0b5(v_536);
t_550 = __nm_cat(&*(Arc::<str>::from("if branches differ: ")), &*(t_549));
t_551 = __nm_cat(&*(t_550), &*(Arc::<str>::from(" and ")));
t_552 = k_strata_kernel_debug_types_Shape_d236c0b5(v_538);
t_553 = __nm_cat(&*(t_551), &*(t_552));
r_557 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_553)) };
} else {
t_554 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_555 = k_strata_types_Shape_eq_003b5d33_u(v_536.clone(), t_554);
if (t_555) != 0 {
r_556 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_538)) };
} else {
r_556 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_536)) };
}
r_557 = r_556;
}
r_559 = r_557;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_558 = __f0.clone();
r_559 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_558)) };
}
_ => {
__nm_trap();
}
}
}
r_561 = r_559;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_560 = __f0.clone();
r_561 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_560)) };
}
_ => {
__nm_trap();
}
}
}
r_563 = r_561;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_562 = __f0.clone();
r_563 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_562)) };
}
_ => {
__nm_trap();
}
}
}
r_565 = r_563;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_564 = __f0.clone();
r_565 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_564)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_565;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_566 = __f0.clone();
v_567 = __f1.clone();
v_568 = __f2.clone();
{ let __nm_s = v_566;
match &*__nm_s.v {
__nm_Tstrata_types_ArithOp::C0 => {
t_569 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_567, a1.clone());
{ let __nm_s = t_569;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_570 = __f0.clone();
t_571 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_572 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_573 = { let mut __t = t_571; let __v = t_572; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_574 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_575 = { let mut __t = t_573; let __v = t_574; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_576 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_570.clone(), t_575, Arc::<str>::from("+"));
{ let __nm_s = t_576;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_577 = __f0.clone();
t_578 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_568, a1);
{ let __nm_s = t_578;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_579 = __f0.clone();
t_580 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_581 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_582 = { let mut __t = t_580; let __v = t_581; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_583 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_579, t_582, Arc::<str>::from("+"));
{ let __nm_s = t_583;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_584 = __f0.clone();
r_586 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_570)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_585 = __f0.clone();
r_586 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_585)) };
}
_ => {
__nm_trap();
}
}
}
r_588 = r_586;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_587 = __f0.clone();
r_588 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_587)) };
}
_ => {
__nm_trap();
}
}
}
r_590 = r_588;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_589 = __f0.clone();
r_590 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_589)) };
}
_ => {
__nm_trap();
}
}
}
r_592 = r_590;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_591 = __f0.clone();
r_592 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_591)) };
}
_ => {
__nm_trap();
}
}
}
r_640 = r_592;
}
__nm_Tstrata_types_ArithOp::C1 => {
t_593 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_567, a1.clone());
{ let __nm_s = t_593;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_594 = __f0.clone();
t_595 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_596 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_597 = { let mut __t = t_595; let __v = t_596; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_598 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_599 = { let mut __t = t_597; let __v = t_598; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_600 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_594.clone(), t_599, Arc::<str>::from("-"));
{ let __nm_s = t_600;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_601 = __f0.clone();
t_602 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_568, a1);
{ let __nm_s = t_602;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_603 = __f0.clone();
t_604 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_605 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_606 = { let mut __t = t_604; let __v = t_605; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_607 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_603, t_606, Arc::<str>::from("-"));
{ let __nm_s = t_607;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_608 = __f0.clone();
r_610 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_594)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_609 = __f0.clone();
r_610 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_609)) };
}
_ => {
__nm_trap();
}
}
}
r_612 = r_610;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_611 = __f0.clone();
r_612 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_611)) };
}
_ => {
__nm_trap();
}
}
}
r_614 = r_612;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_613 = __f0.clone();
r_614 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_613)) };
}
_ => {
__nm_trap();
}
}
}
r_616 = r_614;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_615 = __f0.clone();
r_616 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_615)) };
}
_ => {
__nm_trap();
}
}
}
r_640 = r_616;
}
__nm_Tstrata_types_ArithOp::C2 => {
t_617 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_567, a1.clone());
{ let __nm_s = t_617;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_618 = __f0.clone();
t_619 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_620 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_621 = { let mut __t = t_619; let __v = t_620; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_622 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_618, t_621, Arc::<str>::from("*"));
{ let __nm_s = t_622;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_623 = __f0.clone();
t_624 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_568, a1);
{ let __nm_s = t_624;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_625 = __f0.clone();
t_626 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_627 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_628 = { let mut __t = t_626; let __v = t_627; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_629 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_625, t_628, Arc::<str>::from("*"));
{ let __nm_s = t_629;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_630 = __f0.clone();
t_631 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
r_633 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_631)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_632 = __f0.clone();
r_633 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_632)) };
}
_ => {
__nm_trap();
}
}
}
r_635 = r_633;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_634 = __f0.clone();
r_635 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_634)) };
}
_ => {
__nm_trap();
}
}
}
r_637 = r_635;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_636 = __f0.clone();
r_637 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_636)) };
}
_ => {
__nm_trap();
}
}
}
r_639 = r_637;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_638 = __f0.clone();
r_639 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_638)) };
}
_ => {
__nm_trap();
}
}
}
r_640 = r_639;
}
_ => {
__nm_trap();
}
}
}
r_751 = r_640;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_641 = __f0.clone();
v_642 = __f1.clone();
t_643 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_641, a1.clone());
{ let __nm_s = t_643;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_644 = __f0.clone();
t_645 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_646 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_647 = { let mut __t = t_645; let __v = t_646; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_648 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_644, t_647, Arc::<str>::from("ms_between"));
{ let __nm_s = t_648;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_649 = __f0.clone();
t_650 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_642, a1);
{ let __nm_s = t_650;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_651 = __f0.clone();
t_652 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_653 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_654 = { let mut __t = t_652; let __v = t_653; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_655 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_651, t_654, Arc::<str>::from("ms_between"));
{ let __nm_s = t_655;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_656 = __f0.clone();
t_657 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
r_659 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_657)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_658 = __f0.clone();
r_659 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_658)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_659;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_660 = __f0.clone();
r_661 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_660)) };
}
_ => {
__nm_trap();
}
}
}
r_663 = r_661;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_662 = __f0.clone();
r_663 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_662)) };
}
_ => {
__nm_trap();
}
}
}
r_665 = r_663;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_664 = __f0.clone();
r_665 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_664)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_665;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_666 = __f0.clone();
v_667 = __f1.clone();
{ let __nm_s = v_666;
match &*__nm_s.v {
__nm_Tstrata_types_DurationUnit::C0 => {
t_668 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_667, a1);
{ let __nm_s = t_668;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_669 = __f0.clone();
t_670 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_671 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_672 = { let mut __t = t_670; let __v = t_671; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_673 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_669, t_672, Arc::<str>::from("days"));
{ let __nm_s = t_673;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_674 = __f0.clone();
t_675 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
r_677 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_675)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_676 = __f0.clone();
r_677 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_676)) };
}
_ => {
__nm_trap();
}
}
}
r_679 = r_677;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_678 = __f0.clone();
r_679 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_678)) };
}
_ => {
__nm_trap();
}
}
}
r_704 = r_679;
}
__nm_Tstrata_types_DurationUnit::C1 => {
t_680 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_667, a1);
{ let __nm_s = t_680;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_681 = __f0.clone();
t_682 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_683 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_684 = { let mut __t = t_682; let __v = t_683; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_685 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_681, t_684, Arc::<str>::from("hours"));
{ let __nm_s = t_685;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_686 = __f0.clone();
t_687 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
r_689 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_687)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_688 = __f0.clone();
r_689 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_688)) };
}
_ => {
__nm_trap();
}
}
}
r_691 = r_689;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_690 = __f0.clone();
r_691 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_690)) };
}
_ => {
__nm_trap();
}
}
}
r_704 = r_691;
}
__nm_Tstrata_types_DurationUnit::C2 => {
t_692 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_667, a1);
{ let __nm_s = t_692;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_693 = __f0.clone();
t_694 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_695 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_696 = { let mut __t = t_694; let __v = t_695; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_697 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_693, t_696, Arc::<str>::from("minutes"));
{ let __nm_s = t_697;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_698 = __f0.clone();
t_699 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
r_701 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_699)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_700 = __f0.clone();
r_701 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_700)) };
}
_ => {
__nm_trap();
}
}
}
r_703 = r_701;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_702 = __f0.clone();
r_703 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_702)) };
}
_ => {
__nm_trap();
}
}
}
r_704 = r_703;
}
_ => {
__nm_trap();
}
}
}
r_751 = r_704;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_705 = __f0.clone();
v_706 = __f1.clone();
t_707 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_705, a1.clone());
{ let __nm_s = t_707;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_708 = __f0.clone();
t_709 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_710 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_711 = { let mut __t = t_709; let __v = t_710; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_712 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_708, t_711, Arc::<str>::from("concat"));
{ let __nm_s = t_712;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_713 = __f0.clone();
t_714 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_706, a1);
{ let __nm_s = t_714;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_715 = __f0.clone();
t_716 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_717 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_718 = { let mut __t = t_716; let __v = t_717; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_719 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_715, t_718, Arc::<str>::from("concat"));
{ let __nm_s = t_719;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_720 = __f0.clone();
t_721 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
r_723 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_721)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_722 = __f0.clone();
r_723 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_722)) };
}
_ => {
__nm_trap();
}
}
}
r_725 = r_723;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_724 = __f0.clone();
r_725 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_724)) };
}
_ => {
__nm_trap();
}
}
}
r_727 = r_725;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_726 = __f0.clone();
r_727 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_726)) };
}
_ => {
__nm_trap();
}
}
}
r_729 = r_727;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_728 = __f0.clone();
r_729 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_728)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_729;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_730 = __f0.clone();
t_731 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_730, a1);
{ let __nm_s = t_731;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_732 = __f0.clone();
t_733 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_734 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_735 = { let mut __t = t_733; let __v = t_734; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_736 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_737 = { let mut __t = t_735; let __v = t_736; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_738 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
t_739 = { let mut __t = t_737; let __v = t_738; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_740 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
t_741 = { let mut __t = t_739; let __v = t_740; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_742 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_743 = { let mut __t = t_741; let __v = t_742; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_744 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_732, t_743, Arc::<str>::from("text"));
{ let __nm_s = t_744;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_745 = __f0.clone();
t_746 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
r_748 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_746)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_747 = __f0.clone();
r_748 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_747)) };
}
_ => {
__nm_trap();
}
}
}
r_750 = r_748;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_749 = __f0.clone();
r_750 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_749)) };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_750;
}
_ => {
__nm_trap();
}
}
}
return r_751;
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u(mut a0: Arc<Vec<u32>>, mut a1: Big, mut a2: Big, mut a3: Arc<str>) -> Tstrata_types_Result_30827ff8 {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut x_2: u32 = 0u32;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Tstd_Tuple2_95bd9b77 = Tstd_Tuple2_95bd9b77::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut x_16: u32 = 0u32;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_25: Big = Big::default();
let mut t_26: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_41: Big = Big::default();
let mut t_42: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut r_48: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut r_49: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut r_50: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_54: Big = Big::default();
let mut t_55: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut r_58: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut r_59: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut r_60: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut tcp_a0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Big = Big::default();
let mut tcp_a3: Arc<str> = Arc::<str>::from("");
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2");
t_0 = __nm_blt(a2.clone(), a1.clone());
if (t_0) != 0 {
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_1, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_2 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_3 = k_std_char_code_b1b749bb(x_2);
t_4 = Big::S(39i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
t_6 = Tstd_Tuple2_95bd9b77 { f_0: a2, f_1: a3 };
r_59 = Tstrata_types_Result_30827ff8 { v: Arc::new(__nm_Tstrata_types_Result_30827ff8::C0(t_6)) };
} else {
t_7 = k_std_char_code_b1b749bb(x_2);
t_8 = Big::S(92i64);
t_9 = __nm_beq(t_7, t_8);
if (t_9) != 0 {
t_10 = Big::S(1i64);
t_11 = __nm_badd(a2.clone(), t_10);
t_12 = __nm_ble(a1.clone(), t_11);
if (t_12) != 0 {
r_50 = Tstrata_types_Result_30827ff8 { v: Arc::new(__nm_Tstrata_types_Result_30827ff8::C1(Arc::<str>::from("bad escape: None"))) };
} else {
t_13 = Big::S(1i64);
t_14 = __nm_badd(a2.clone(), t_13);
t_15 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (__nm_ble(t_15, t_14.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_16 = a0[__nm_ix(((__nm_btos(t_14)) as u64))].clone();
t_17 = k_std_char_code_b1b749bb(x_16);
t_18 = Big::S(110i64);
t_19 = __nm_beq(t_17, t_18);
if (t_19) != 0 {
t_20 = Big::S(1i64);
t_21 = __nm_badd(a2, t_20);
t_22 = Big::S(1i64);
t_23 = __nm_badd(t_21, t_22);
t_24 = Arc::new(Vec::<Big>::new());
t_25 = Big::S(10i64);
t_26 = { let mut __t = t_24; let __v = t_25; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &mut __t, __v); __t };
t_27 = k_std_unicode_encode_7dd1ca56(t_26);
t_28 = __nm_cat(&*(a3), &*(t_27));
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_23;
tcp_a3 = t_28;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_29 = k_std_char_code_b1b749bb(x_16);
t_30 = Big::S(39i64);
t_31 = __nm_beq(t_29, t_30);
t_32 = k_std_char_code_b1b749bb(x_16);
t_33 = Big::S(92i64);
t_34 = __nm_beq(t_32, t_33);
t_35 = ((t_31) | (t_34));
if (t_35) != 0 {
t_36 = Big::S(1i64);
t_37 = __nm_badd(a2, t_36);
t_38 = Big::S(1i64);
t_39 = __nm_badd(t_37, t_38);
t_40 = Arc::new(Vec::<Big>::new());
t_41 = k_std_char_code_b1b749bb(x_16);
t_42 = { let mut __t = t_40; let __v = t_41; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &mut __t, __v); __t };
t_43 = k_std_unicode_encode_7dd1ca56(t_42);
t_44 = __nm_cat(&*(a3), &*(t_43));
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_39;
tcp_a3 = t_44;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
t_45 = k_strata_kernel_debug_char_094ea685(x_16);
t_46 = __nm_cat(&*(Arc::<str>::from("bad escape: Some(")), &*(t_45));
t_47 = __nm_cat(&*(t_46), &*(Arc::<str>::from(")")));
r_48 = Tstrata_types_Result_30827ff8 { v: Arc::new(__nm_Tstrata_types_Result_30827ff8::C1(t_47)) };
}
r_49 = r_48;
}
r_50 = r_49;
}
r_58 = r_50;
} else {
t_51 = Big::S(1i64);
t_52 = __nm_badd(a2, t_51);
t_53 = Arc::new(Vec::<Big>::new());
t_54 = k_std_char_code_b1b749bb(x_2);
t_55 = { let mut __t = t_53; let __v = t_54; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &mut __t, __v); __t };
t_56 = k_std_unicode_encode_7dd1ca56(t_55);
t_57 = __nm_cat(&*(a3), &*(t_56));
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_52;
tcp_a3 = t_57;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
r_59 = r_58;
}
r_60 = r_59;
} else {
r_60 = Tstrata_types_Result_30827ff8 { v: Arc::new(__nm_Tstrata_types_Result_30827ff8::C1(Arc::<str>::from("unterminated string"))) };
}
return r_60;
}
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_3: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_4: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut t_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_8: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_11: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_12: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_13: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_14: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_15: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_5/loop0");
t_0 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a1, Arc::<str>::from("*"));
t_1 = t_0.f_0.clone();
if (t_1) != 0 {
t_2 = t_0.f_1.clone();
t_3 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(t_2);
t_4 = t_3.f_0.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_5 = __f0.clone();
t_6 = Tstrata_types_ArithOp { v: Arc::new(__nm_Tstrata_types_ArithOp::C2) };
t_7 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(t_6, a0, v_5)) };
t_8 = t_3.f_1.clone();
tcp_a0 = t_7;
tcp_a1 = t_8;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_9)) };
t_11 = t_3.f_1.clone();
r_12 = Tstd_Tuple2_47d36745 { f_0: t_10, f_1: t_11 };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_12;
} else {
t_13 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a0)) };
t_14 = t_0.f_1.clone();
r_15 = Tstd_Tuple2_47d36745 { f_0: t_13, f_1: t_14 };
}
return r_15;
}
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_1: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_4: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_7: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_8: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_13: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_16: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_17: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_18: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_19: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_22: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_23: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_25: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_27: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_28: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_31: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_32: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_33: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_34: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_35: u8 = 0u8;
let mut t_36: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_37: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_38: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_40: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_42: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_43: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_46: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_47: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_48: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_49: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_50: u8 = 0u8;
let mut t_51: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_52: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_53: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_55: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_57: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_58: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_61: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_62: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_63: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_64: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_65: u8 = 0u8;
let mut t_66: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_67: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_68: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_72: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_73: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_76: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_77: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_78: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_79: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_80: u8 = 0u8;
let mut t_81: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_82: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_83: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_85: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_87: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_88: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_91: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_92: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_93: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_94: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_95: u8 = 0u8;
let mut t_96: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_97: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_98: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_101: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_102: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_105: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_106: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_107: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_108: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_109: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_110: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_111: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_112: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_113: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_114: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_115: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_118: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_119: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(a0);
t_1 = t_0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_2 = __f0.clone();
t_3 = t_0.f_1.clone();
t_4 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_3, Arc::<str>::from("=="));
t_5 = t_4.f_0.clone();
if (t_5) != 0 {
t_6 = t_4.f_1.clone();
t_7 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_6);
t_8 = t_7.f_0.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_10, v_2, v_9)) };
t_12 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_11)) };
t_13 = t_7.f_1.clone();
r_17 = Tstd_Tuple2_47d36745 { f_0: t_12, f_1: t_13 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_14 = __f0.clone();
t_15 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_14)) };
t_16 = t_7.f_1.clone();
r_17 = Tstd_Tuple2_47d36745 { f_0: t_15, f_1: t_16 };
}
_ => {
__nm_trap();
}
}
}
r_115 = r_17;
} else {
t_18 = t_4.f_1.clone();
t_19 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_18, Arc::<str>::from("!="));
t_20 = t_19.f_0.clone();
if (t_20) != 0 {
t_21 = t_19.f_1.clone();
t_22 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_21);
t_23 = t_22.f_0.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_24 = __f0.clone();
t_25 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) };
t_26 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_25, v_2, v_24)) };
t_27 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_26)) };
t_28 = t_22.f_1.clone();
r_32 = Tstd_Tuple2_47d36745 { f_0: t_27, f_1: t_28 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_29 = __f0.clone();
t_30 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_29)) };
t_31 = t_22.f_1.clone();
r_32 = Tstd_Tuple2_47d36745 { f_0: t_30, f_1: t_31 };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_32;
} else {
t_33 = t_19.f_1.clone();
t_34 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_33, Arc::<str>::from("<"));
t_35 = t_34.f_0.clone();
if (t_35) != 0 {
t_36 = t_34.f_1.clone();
t_37 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_36);
t_38 = t_37.f_0.clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_39 = __f0.clone();
t_40 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C2) };
t_41 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_40, v_2, v_39)) };
t_42 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_41)) };
t_43 = t_37.f_1.clone();
r_47 = Tstd_Tuple2_47d36745 { f_0: t_42, f_1: t_43 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_44 = __f0.clone();
t_45 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_44)) };
t_46 = t_37.f_1.clone();
r_47 = Tstd_Tuple2_47d36745 { f_0: t_45, f_1: t_46 };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_47;
} else {
t_48 = t_34.f_1.clone();
t_49 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_48, Arc::<str>::from("<="));
t_50 = t_49.f_0.clone();
if (t_50) != 0 {
t_51 = t_49.f_1.clone();
t_52 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_51);
t_53 = t_52.f_0.clone();
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_54 = __f0.clone();
t_55 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C3) };
t_56 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_55, v_2, v_54)) };
t_57 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_56)) };
t_58 = t_52.f_1.clone();
r_62 = Tstd_Tuple2_47d36745 { f_0: t_57, f_1: t_58 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_59 = __f0.clone();
t_60 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_59)) };
t_61 = t_52.f_1.clone();
r_62 = Tstd_Tuple2_47d36745 { f_0: t_60, f_1: t_61 };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_62;
} else {
t_63 = t_49.f_1.clone();
t_64 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_63, Arc::<str>::from(">"));
t_65 = t_64.f_0.clone();
if (t_65) != 0 {
t_66 = t_64.f_1.clone();
t_67 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_66);
t_68 = t_67.f_0.clone();
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_69 = __f0.clone();
t_70 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) };
t_71 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_70, v_2, v_69)) };
t_72 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_71)) };
t_73 = t_67.f_1.clone();
r_77 = Tstd_Tuple2_47d36745 { f_0: t_72, f_1: t_73 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_74 = __f0.clone();
t_75 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_74)) };
t_76 = t_67.f_1.clone();
r_77 = Tstd_Tuple2_47d36745 { f_0: t_75, f_1: t_76 };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_77;
} else {
t_78 = t_64.f_1.clone();
t_79 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_78, Arc::<str>::from(">="));
t_80 = t_79.f_0.clone();
if (t_80) != 0 {
t_81 = t_79.f_1.clone();
t_82 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_81);
t_83 = t_82.f_0.clone();
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_84 = __f0.clone();
t_85 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
t_86 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_85, v_2, v_84)) };
t_87 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_86)) };
t_88 = t_82.f_1.clone();
r_92 = Tstd_Tuple2_47d36745 { f_0: t_87, f_1: t_88 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_89 = __f0.clone();
t_90 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_89)) };
t_91 = t_82.f_1.clone();
r_92 = Tstd_Tuple2_47d36745 { f_0: t_90, f_1: t_91 };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_92;
} else {
t_93 = t_79.f_1.clone();
t_94 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(t_93, Arc::<str>::from("in"));
t_95 = t_94.f_0.clone();
if (t_95) != 0 {
t_96 = t_94.f_1.clone();
t_97 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_96);
t_98 = t_97.f_0.clone();
{ let __nm_s = t_98;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_99 = __f0.clone();
t_100 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_2, v_99)) };
t_101 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_100)) };
t_102 = t_97.f_1.clone();
r_106 = Tstd_Tuple2_47d36745 { f_0: t_101, f_1: t_102 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_103 = __f0.clone();
t_104 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_103)) };
t_105 = t_97.f_1.clone();
r_106 = Tstd_Tuple2_47d36745 { f_0: t_104, f_1: t_105 };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_106;
} else {
t_107 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_2)) };
t_108 = t_94.f_1.clone();
r_109 = Tstd_Tuple2_47d36745 { f_0: t_107, f_1: t_108 };
}
r_110 = r_109;
}
r_111 = r_110;
}
r_112 = r_111;
}
r_113 = r_112;
}
r_114 = r_113;
}
r_115 = r_114;
}
r_119 = r_115;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_116 = __f0.clone();
t_117 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_116)) };
t_118 = t_0.f_1.clone();
r_119 = Tstd_Tuple2_47d36745 { f_0: t_117, f_1: t_118 };
}
_ => {
__nm_trap();
}
}
}
return r_119;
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_fe32428b(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_9214bf06 {
let mut x_0: Tstd_Tuple2_97668a25 = Tstd_Tuple2_97668a25::__nm_zero();
let mut t_1: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>);
let mut t_3: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_7: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_8: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_11: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_12: i64 = 0i64;
let mut t_13: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>);
let mut t_14: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_18: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>);
let mut t_21: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_25: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>);
let mut t_28: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_32: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_33: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut r_34: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
x_0 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b(a0);
t_1 = x_0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
t_2 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>) };
t_3 = x_0.f_0.clone();
t_4 = k_strata_kernel_debug_option_ebf99868_u(t_2, t_3);
t_5 = __nm_cat(&*(Arc::<str>::from("expected a name, found ")), &*(t_4));
t_6 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_5)) };
t_7 = x_0.f_1.clone();
r_34 = Tstd_Tuple2_9214bf06 { f_0: t_6, f_1: t_7 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = v_8;
match &*__nm_s.v {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_9)) };
t_11 = x_0.f_1.clone();
r_33 = Tstd_Tuple2_9214bf06 { f_0: t_10, f_1: t_11 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>) };
t_14 = x_0.f_0.clone();
t_15 = k_strata_kernel_debug_option_ebf99868_u(t_13, t_14);
t_16 = __nm_cat(&*(Arc::<str>::from("expected a name, found ")), &*(t_15));
t_17 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_16)) };
t_18 = x_0.f_1.clone();
r_33 = Tstd_Tuple2_9214bf06 { f_0: t_17, f_1: t_18 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_19 = __f0.clone();
t_20 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>) };
t_21 = x_0.f_0.clone();
t_22 = k_strata_kernel_debug_option_ebf99868_u(t_20, t_21);
t_23 = __nm_cat(&*(Arc::<str>::from("expected a name, found ")), &*(t_22));
t_24 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_23)) };
t_25 = x_0.f_1.clone();
r_33 = Tstd_Tuple2_9214bf06 { f_0: t_24, f_1: t_25 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_26 = __f0.clone();
t_27 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<str> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<str>>) };
t_28 = x_0.f_0.clone();
t_29 = k_strata_kernel_debug_option_ebf99868_u(t_27, t_28);
t_30 = __nm_cat(&*(Arc::<str>::from("expected a name, found ")), &*(t_29));
t_31 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_30)) };
t_32 = x_0.f_1.clone();
r_33 = Tstd_Tuple2_9214bf06 { f_0: t_31, f_1: t_32 };
}
_ => {
__nm_trap();
}
}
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

