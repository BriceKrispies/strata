#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_model::*;
use nmv_strata_types_1::*;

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

pub fn k_strata_kernel_debug_array_01dc73ff_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_WorkflowTransition>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_01dc73ff_u_k870bbefb();
t_1 = k_strata_kernel_debug_array_01dc73ff_u_k0a9268a5();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_WorkflowTransition;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_01dc73ff_u_k6174152e();
t_10 = __nm_cat(v_8, &*{t_9});
t_11 = __nm_cat(t_10, &*{x_7});
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = k_strata_kernel_debug_array_01dc73ff_u_ke1b09c3b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_01dc73ff_u_k5e933270();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_01dc73ff_u_k5e933270__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_01dc73ff_u_k5e933270() -> Arc<String> { __nm_konst(15903718172270661189u64, "k_strata_kernel_debug_array_01dc73ff_u_k5e933270", k_strata_kernel_debug_array_01dc73ff_u_k5e933270__nm_init) }

fn k_strata_kernel_debug_array_01dc73ff_u_k6174152e__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_01dc73ff_u_k6174152e() -> Arc<String> { __nm_konst(1898851589723671698u64, "k_strata_kernel_debug_array_01dc73ff_u_k6174152e", k_strata_kernel_debug_array_01dc73ff_u_k6174152e__nm_init) }

fn k_strata_kernel_debug_array_01dc73ff_u_k870bbefb__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_01dc73ff_u_k870bbefb() -> Arc<String> { __nm_konst(2796681230283695872u64, "k_strata_kernel_debug_array_01dc73ff_u_k870bbefb", k_strata_kernel_debug_array_01dc73ff_u_k870bbefb__nm_init) }

fn k_strata_kernel_debug_array_01dc73ff_u_ke1b09c3b__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_01dc73ff_u_ke1b09c3b() -> Arc<String> { __nm_konst(12885515577707807255u64, "k_strata_kernel_debug_array_01dc73ff_u_ke1b09c3b", k_strata_kernel_debug_array_01dc73ff_u_ke1b09c3b__nm_init) }

pub fn k_strata_kernel_debug_array_0944478f_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_0944478f_u_k22c70a3f();
t_1 = k_strata_kernel_debug_array_0944478f_u_kd1cf0f53();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_Value;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_0944478f_u_k87dc8e9e();
t_10 = __nm_cat(v_8, &*{t_9});
t_11 = __nm_cat(t_10, &*{x_7});
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = k_strata_kernel_debug_array_0944478f_u_k9eb74fbc();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_0944478f_u_kcbdc2cf9();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_0944478f_u_k22c70a3f__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_0944478f_u_k22c70a3f() -> Arc<String> { __nm_konst(12338455730372707732u64, "k_strata_kernel_debug_array_0944478f_u_k22c70a3f", k_strata_kernel_debug_array_0944478f_u_k22c70a3f__nm_init) }

fn k_strata_kernel_debug_array_0944478f_u_k87dc8e9e__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_0944478f_u_k87dc8e9e() -> Arc<String> { __nm_konst(15109056497445003680u64, "k_strata_kernel_debug_array_0944478f_u_k87dc8e9e", k_strata_kernel_debug_array_0944478f_u_k87dc8e9e__nm_init) }

fn k_strata_kernel_debug_array_0944478f_u_k9eb74fbc__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_0944478f_u_k9eb74fbc() -> Arc<String> { __nm_konst(11334739133553761083u64, "k_strata_kernel_debug_array_0944478f_u_k9eb74fbc", k_strata_kernel_debug_array_0944478f_u_k9eb74fbc__nm_init) }

fn k_strata_kernel_debug_array_0944478f_u_kcbdc2cf9__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_0944478f_u_kcbdc2cf9() -> Arc<String> { __nm_konst(18234869070571830969u64, "k_strata_kernel_debug_array_0944478f_u_kcbdc2cf9", k_strata_kernel_debug_array_0944478f_u_kcbdc2cf9__nm_init) }

pub fn k_strata_kernel_debug_array_0eeff4a1(mut a0: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<String>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<String>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_AggregateDef>>| -> Arc<String> { k_strata_kernel_debug_array_0eeff4a1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<String>>) };
}

fn k_strata_kernel_debug_array_0eeff4a1_k03529755__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_0eeff4a1_k03529755() -> Arc<String> { __nm_konst(3945234847413958731u64, "k_strata_kernel_debug_array_0eeff4a1_k03529755", k_strata_kernel_debug_array_0eeff4a1_k03529755__nm_init) }

fn k_strata_kernel_debug_array_0eeff4a1_k3a05a08a__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_0eeff4a1_k3a05a08a() -> Arc<String> { __nm_konst(16336328622444542165u64, "k_strata_kernel_debug_array_0eeff4a1_k3a05a08a", k_strata_kernel_debug_array_0eeff4a1_k3a05a08a__nm_init) }

fn k_strata_kernel_debug_array_0eeff4a1_k55e25b58__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_0eeff4a1_k55e25b58() -> Arc<String> { __nm_konst(4726547485621213931u64, "k_strata_kernel_debug_array_0eeff4a1_k55e25b58", k_strata_kernel_debug_array_0eeff4a1_k55e25b58__nm_init) }

fn k_strata_kernel_debug_array_0eeff4a1_k95a21266__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_0eeff4a1_k95a21266() -> Arc<String> { __nm_konst(18327177701235181018u64, "k_strata_kernel_debug_array_0eeff4a1_k95a21266", k_strata_kernel_debug_array_0eeff4a1_k95a21266__nm_init) }

pub fn k_strata_kernel_debug_array_0eeff4a1_l_0(mut cp_8: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Arc<String>>, mut a0: Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<String> {
let mut t_1: Arc<String>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_1 = k_strata_kernel_debug_array_0eeff4a1_k3a05a08a();
t_2 = k_strata_kernel_debug_array_0eeff4a1_kfd57196d();
t_3 = t_2;
t_5 = 0u64;
t_6 = (a0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_4: Tstrata_types_AggregateDef;
let mut x_9: Arc<String>;
let mut r_14: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a0[__nm_ix(t_5)].clone();
x_9 = (&*(cp_8.clone()))(t_4);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_9)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_debug_array_0eeff4a1_k55e25b58();
t_12 = __nm_cat(v_10, &*{t_11});
t_13 = __nm_cat(t_12, &*{x_9});
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_13)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_14;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = k_strata_kernel_debug_array_0eeff4a1_k95a21266();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_15: Arc<String>;
v_15 = __f0;
r_16 = v_15;
}
_ => {
__nm_trap();
}
}
}
t_17 = __nm_cat(t_1, &*{r_16});
t_18 = k_strata_kernel_debug_array_0eeff4a1_k03529755();
return __nm_cat(t_17, &*{t_18});
}

pub fn k_strata_kernel_debug_array_1a8ce570_u(mut a0: Arc<dyn Fn(Tstrata_types_OrderKey) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_OrderKey>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_1a8ce570_u_k5a2d5e19();
t_1 = k_strata_kernel_debug_array_1a8ce570_u_k6bc8ffb5();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_OrderKey;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_1a8ce570_u_k1a044250();
t_10 = __nm_cat(v_8, &*{t_9});
t_11 = __nm_cat(t_10, &*{x_7});
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = k_strata_kernel_debug_array_1a8ce570_u_kcabd5480();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_1a8ce570_u_k40b35402();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_1a8ce570_u_k1a044250__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_1a8ce570_u_k1a044250() -> Arc<String> { __nm_konst(16122095742343891063u64, "k_strata_kernel_debug_array_1a8ce570_u_k1a044250", k_strata_kernel_debug_array_1a8ce570_u_k1a044250__nm_init) }

fn k_strata_kernel_debug_array_1a8ce570_u_k40b35402__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_1a8ce570_u_k40b35402() -> Arc<String> { __nm_konst(2864783604010139376u64, "k_strata_kernel_debug_array_1a8ce570_u_k40b35402", k_strata_kernel_debug_array_1a8ce570_u_k40b35402__nm_init) }

fn k_strata_kernel_debug_array_1a8ce570_u_k5a2d5e19__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_1a8ce570_u_k5a2d5e19() -> Arc<String> { __nm_konst(13375563406073491779u64, "k_strata_kernel_debug_array_1a8ce570_u_k5a2d5e19", k_strata_kernel_debug_array_1a8ce570_u_k5a2d5e19__nm_init) }

fn k_strata_kernel_debug_array_1a8ce570_u_kcabd5480__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_1a8ce570_u_kcabd5480() -> Arc<String> { __nm_konst(529018977477956890u64, "k_strata_kernel_debug_array_1a8ce570_u_kcabd5480", k_strata_kernel_debug_array_1a8ce570_u_kcabd5480__nm_init) }

pub fn k_strata_kernel_debug_array_4d3acff7_u(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_4d3acff7_u_k1e9c153b();
t_1 = k_strata_kernel_debug_array_4d3acff7_u_k46175f36();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_Expr;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_4d3acff7_u_k45cc5cd1();
t_10 = __nm_cat(v_8, &*{t_9});
t_11 = __nm_cat(t_10, &*{x_7});
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = k_strata_kernel_debug_array_4d3acff7_u_kbc19ce14();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_4d3acff7_u_k85f6c4f8();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_4d3acff7_u_k1e9c153b__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_4d3acff7_u_k1e9c153b() -> Arc<String> { __nm_konst(15448552015110198437u64, "k_strata_kernel_debug_array_4d3acff7_u_k1e9c153b", k_strata_kernel_debug_array_4d3acff7_u_k1e9c153b__nm_init) }

fn k_strata_kernel_debug_array_4d3acff7_u_k45cc5cd1__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_4d3acff7_u_k45cc5cd1() -> Arc<String> { __nm_konst(2575754467818403973u64, "k_strata_kernel_debug_array_4d3acff7_u_k45cc5cd1", k_strata_kernel_debug_array_4d3acff7_u_k45cc5cd1__nm_init) }

fn k_strata_kernel_debug_array_4d3acff7_u_k85f6c4f8__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_4d3acff7_u_k85f6c4f8() -> Arc<String> { __nm_konst(3811701584435184087u64, "k_strata_kernel_debug_array_4d3acff7_u_k85f6c4f8", k_strata_kernel_debug_array_4d3acff7_u_k85f6c4f8__nm_init) }

fn k_strata_kernel_debug_array_4d3acff7_u_kbc19ce14__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_4d3acff7_u_kbc19ce14() -> Arc<String> { __nm_konst(14696777314697949297u64, "k_strata_kernel_debug_array_4d3acff7_u_kbc19ce14", k_strata_kernel_debug_array_4d3acff7_u_kbc19ce14__nm_init) }

pub fn k_strata_kernel_debug_array_c5ae3805_u(mut a0: Arc<dyn Fn(Tstrata_types_Permission) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Permission>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_c5ae3805_u_k90d97a09();
t_1 = k_strata_kernel_debug_array_c5ae3805_u_kdb564ec4();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_Permission;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_c5ae3805_u_kecf30f0e();
t_10 = __nm_cat(v_8, &*{t_9});
t_11 = __nm_cat(t_10, &*{x_7});
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = k_strata_kernel_debug_array_c5ae3805_u_k7d75ea38();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_c5ae3805_u_k1fb7e12f();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_c5ae3805_u_k1fb7e12f__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_c5ae3805_u_k1fb7e12f() -> Arc<String> { __nm_konst(8348327185946904050u64, "k_strata_kernel_debug_array_c5ae3805_u_k1fb7e12f", k_strata_kernel_debug_array_c5ae3805_u_k1fb7e12f__nm_init) }

fn k_strata_kernel_debug_array_c5ae3805_u_k7d75ea38__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_c5ae3805_u_k7d75ea38() -> Arc<String> { __nm_konst(4429097542434931012u64, "k_strata_kernel_debug_array_c5ae3805_u_k7d75ea38", k_strata_kernel_debug_array_c5ae3805_u_k7d75ea38__nm_init) }

fn k_strata_kernel_debug_array_c5ae3805_u_k90d97a09__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_c5ae3805_u_k90d97a09() -> Arc<String> { __nm_konst(11986881935720622210u64, "k_strata_kernel_debug_array_c5ae3805_u_k90d97a09", k_strata_kernel_debug_array_c5ae3805_u_k90d97a09__nm_init) }

fn k_strata_kernel_debug_array_c5ae3805_u_kecf30f0e__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_c5ae3805_u_kecf30f0e() -> Arc<String> { __nm_konst(14701968523655196616u64, "k_strata_kernel_debug_array_c5ae3805_u_kecf30f0e", k_strata_kernel_debug_array_c5ae3805_u_kecf30f0e__nm_init) }

pub fn k_strata_kernel_debug_array_ce32e12b_u(mut a0: Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_RenditionDef>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_ce32e12b_u_kafe86dad();
t_1 = k_strata_kernel_debug_array_ce32e12b_u_kd1269230();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Tstrata_types_RenditionDef;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_ce32e12b_u_k52b682bd();
t_10 = __nm_cat(v_8, &*{t_9});
t_11 = __nm_cat(t_10, &*{x_7});
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = k_strata_kernel_debug_array_ce32e12b_u_k1c1e25df();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_ce32e12b_u_k0139df5c();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_ce32e12b_u_k0139df5c__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_ce32e12b_u_k0139df5c() -> Arc<String> { __nm_konst(8451317050926491222u64, "k_strata_kernel_debug_array_ce32e12b_u_k0139df5c", k_strata_kernel_debug_array_ce32e12b_u_k0139df5c__nm_init) }

fn k_strata_kernel_debug_array_ce32e12b_u_k1c1e25df__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_ce32e12b_u_k1c1e25df() -> Arc<String> { __nm_konst(7661399527731653169u64, "k_strata_kernel_debug_array_ce32e12b_u_k1c1e25df", k_strata_kernel_debug_array_ce32e12b_u_k1c1e25df__nm_init) }

fn k_strata_kernel_debug_array_ce32e12b_u_k52b682bd__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_ce32e12b_u_k52b682bd() -> Arc<String> { __nm_konst(10371214061765549765u64, "k_strata_kernel_debug_array_ce32e12b_u_k52b682bd", k_strata_kernel_debug_array_ce32e12b_u_k52b682bd__nm_init) }

fn k_strata_kernel_debug_array_ce32e12b_u_kafe86dad__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_ce32e12b_u_kafe86dad() -> Arc<String> { __nm_konst(11464469652635337150u64, "k_strata_kernel_debug_array_ce32e12b_u_kafe86dad", k_strata_kernel_debug_array_ce32e12b_u_kafe86dad__nm_init) }

pub fn k_strata_kernel_debug_array_daa2c553_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a1: Arc<Vec<Arc<String>>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_0 = k_strata_kernel_debug_array_daa2c553_u_k2cfc812a();
t_1 = k_strata_kernel_debug_array_daa2c553_u_k7048204c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_3: Arc<String>;
let mut x_7: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
x_7 = (&*(a0.clone()))(t_3);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_debug_array_daa2c553_u_k9d70cdd1();
t_10 = __nm_cat(v_8, &*{t_9});
t_11 = __nm_cat(t_10, &*{x_7});
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = k_strata_kernel_debug_array_daa2c553_u_kc46cfe87();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
t_15 = __nm_cat(t_0, &*{r_14});
t_16 = k_strata_kernel_debug_array_daa2c553_u_keb674bd8();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_daa2c553_u_k2cfc812a__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_daa2c553_u_k2cfc812a() -> Arc<String> { __nm_konst(16103620515757400424u64, "k_strata_kernel_debug_array_daa2c553_u_k2cfc812a", k_strata_kernel_debug_array_daa2c553_u_k2cfc812a__nm_init) }

fn k_strata_kernel_debug_array_daa2c553_u_k9d70cdd1__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_daa2c553_u_k9d70cdd1() -> Arc<String> { __nm_konst(15700217753639352538u64, "k_strata_kernel_debug_array_daa2c553_u_k9d70cdd1", k_strata_kernel_debug_array_daa2c553_u_k9d70cdd1__nm_init) }

fn k_strata_kernel_debug_array_daa2c553_u_kc46cfe87__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_daa2c553_u_kc46cfe87() -> Arc<String> { __nm_konst(6760196301609301568u64, "k_strata_kernel_debug_array_daa2c553_u_kc46cfe87", k_strata_kernel_debug_array_daa2c553_u_kc46cfe87__nm_init) }

fn k_strata_kernel_debug_array_daa2c553_u_keb674bd8__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_daa2c553_u_keb674bd8() -> Arc<String> { __nm_konst(7663336065651375234u64, "k_strata_kernel_debug_array_daa2c553_u_keb674bd8", k_strata_kernel_debug_array_daa2c553_u_keb674bd8__nm_init) }

pub fn k_strata_kernel_debug_array_fa74faa7(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<String>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_FieldId>>| -> Arc<String> { k_strata_kernel_debug_array_fa74faa7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<String>>) };
}

fn k_strata_kernel_debug_array_fa74faa7_k2937035c__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_fa74faa7_k2937035c() -> Arc<String> { __nm_konst(18216050377706017140u64, "k_strata_kernel_debug_array_fa74faa7_k2937035c", k_strata_kernel_debug_array_fa74faa7_k2937035c__nm_init) }

fn k_strata_kernel_debug_array_fa74faa7_k2aaff10b__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_fa74faa7_k2aaff10b() -> Arc<String> { __nm_konst(3724887979936019638u64, "k_strata_kernel_debug_array_fa74faa7_k2aaff10b", k_strata_kernel_debug_array_fa74faa7_k2aaff10b__nm_init) }

fn k_strata_kernel_debug_array_fa74faa7_k2ce15293__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_fa74faa7_k2ce15293() -> Arc<String> { __nm_konst(14142068865365361023u64, "k_strata_kernel_debug_array_fa74faa7_k2ce15293", k_strata_kernel_debug_array_fa74faa7_k2ce15293__nm_init) }

fn k_strata_kernel_debug_array_fa74faa7_ke4e860b8__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_fa74faa7_ke4e860b8() -> Arc<String> { __nm_konst(15665291519671755817u64, "k_strata_kernel_debug_array_fa74faa7_ke4e860b8", k_strata_kernel_debug_array_fa74faa7_ke4e860b8__nm_init) }

pub fn k_strata_kernel_debug_array_fa74faa7_l_0(mut cp_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>, mut a0: Arc<Vec<Tstrata_types_FieldId>>) -> Arc<String> {
let mut t_1: Arc<String>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_1 = k_strata_kernel_debug_array_fa74faa7_k2ce15293();
t_2 = k_strata_kernel_debug_array_fa74faa7_ka2c9ed00();
t_3 = t_2;
t_5 = 0u64;
t_6 = (a0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.array");
let mut t_4: Tstrata_types_FieldId;
let mut x_9: Arc<String>;
let mut r_14: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a0[__nm_ix(t_5)].clone();
x_9 = (&*(cp_8.clone()))(t_4);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_9)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_debug_array_fa74faa7_ke4e860b8();
t_12 = __nm_cat(v_10, &*{t_11});
t_13 = __nm_cat(t_12, &*{x_9});
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_13)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_14;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = k_strata_kernel_debug_array_fa74faa7_k2937035c();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_15: Arc<String>;
v_15 = __f0;
r_16 = v_15;
}
_ => {
__nm_trap();
}
}
}
t_17 = __nm_cat(t_1, &*{r_16});
t_18 = k_strata_kernel_debug_array_fa74faa7_k2aaff10b();
return __nm_cat(t_17, &*{t_18});
}

pub fn k_strata_kernel_debug_bool_a84b00b3(mut a0: u8) -> Arc<String> {
let mut r_0: Arc<String>;
if (a0) != 0 {
r_0 = k_strata_kernel_debug_bool_a84b00b3_kb9ac8469();
} else {
r_0 = k_strata_kernel_debug_bool_a84b00b3_k4c3d2ffb();
}
return r_0;
}

fn k_strata_kernel_debug_bool_a84b00b3_k4c3d2ffb__nm_init() -> Arc<String> {
return Arc::new(String::from("false"));
}

pub fn k_strata_kernel_debug_bool_a84b00b3_k4c3d2ffb() -> Arc<String> { __nm_konst(16548745542936185462u64, "k_strata_kernel_debug_bool_a84b00b3_k4c3d2ffb", k_strata_kernel_debug_bool_a84b00b3_k4c3d2ffb__nm_init) }

fn k_strata_kernel_debug_bool_a84b00b3_kb9ac8469__nm_init() -> Arc<String> {
return Arc::new(String::from("true"));
}

pub fn k_strata_kernel_debug_bool_a84b00b3_kb9ac8469() -> Arc<String> { __nm_konst(9051779736135957709u64, "k_strata_kernel_debug_bool_a84b00b3_kb9ac8469", k_strata_kernel_debug_bool_a84b00b3_kb9ac8469__nm_init) }

pub fn k_strata_kernel_debug_char_094ea685(mut a0: u32) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_54: Arc<dyn Fn(Big) -> Arc<String>>;
let mut t_55: Big;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_0 = k_strata_kernel_debug_char_094ea685_k90d3c635();
t_54 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_char_094ea685_l_1(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_55 = k_std_char_code_b1b749bb(a0);
t_56 = (&*(t_54))(t_55);
t_57 = __nm_cat(t_0, &*{t_56});
t_58 = k_strata_kernel_debug_char_094ea685_k90d3c635();
return __nm_cat(t_57, &*{t_58});
}

fn k_strata_kernel_debug_char_094ea685_k09d9ba64__nm_init() -> Arc<String> {
return Arc::new(String::from("\\n"));
}

pub fn k_strata_kernel_debug_char_094ea685_k09d9ba64() -> Arc<String> { __nm_konst(9371004068373023630u64, "k_strata_kernel_debug_char_094ea685_k09d9ba64", k_strata_kernel_debug_char_094ea685_k09d9ba64__nm_init) }

fn k_strata_kernel_debug_char_094ea685_k2453cb14__nm_init() -> Arc<String> {
return Arc::new(String::from("\\t"));
}

pub fn k_strata_kernel_debug_char_094ea685_k2453cb14() -> Arc<String> { __nm_konst(7408420614270445363u64, "k_strata_kernel_debug_char_094ea685_k2453cb14", k_strata_kernel_debug_char_094ea685_k2453cb14__nm_init) }

fn k_strata_kernel_debug_char_094ea685_k2e9a0998__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_debug_char_094ea685_k2e9a0998() -> Arc<Vec<Big>> { __nm_konst(16991716579922512414u64, "k_strata_kernel_debug_char_094ea685_k2e9a0998", k_strata_kernel_debug_char_094ea685_k2e9a0998__nm_init) }

fn k_strata_kernel_debug_char_094ea685_k757417c5__nm_init() -> Arc<String> {
return Arc::new(String::from("\\"));
}

pub fn k_strata_kernel_debug_char_094ea685_k757417c5() -> Arc<String> { __nm_konst(3272701210478933372u64, "k_strata_kernel_debug_char_094ea685_k757417c5", k_strata_kernel_debug_char_094ea685_k757417c5__nm_init) }

fn k_strata_kernel_debug_char_094ea685_k7ca07dde__nm_init() -> Arc<String> {
return Arc::new(String::from("\\\\"));
}

pub fn k_strata_kernel_debug_char_094ea685_k7ca07dde() -> Arc<String> { __nm_konst(14300480770432075123u64, "k_strata_kernel_debug_char_094ea685_k7ca07dde", k_strata_kernel_debug_char_094ea685_k7ca07dde__nm_init) }

fn k_strata_kernel_debug_char_094ea685_k83daf37e__nm_init() -> Arc<String> {
return Arc::new(String::from("\\r"));
}

pub fn k_strata_kernel_debug_char_094ea685_k83daf37e() -> Arc<String> { __nm_konst(5887211532396497192u64, "k_strata_kernel_debug_char_094ea685_k83daf37e", k_strata_kernel_debug_char_094ea685_k83daf37e__nm_init) }

fn k_strata_kernel_debug_char_094ea685_k90d3c635__nm_init() -> Arc<String> {
return Arc::new(String::from("'"));
}

pub fn k_strata_kernel_debug_char_094ea685_k90d3c635() -> Arc<String> { __nm_konst(6164209685544519295u64, "k_strata_kernel_debug_char_094ea685_k90d3c635", k_strata_kernel_debug_char_094ea685_k90d3c635__nm_init) }

fn k_strata_kernel_debug_char_094ea685_kcc3cc8a6__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_char_094ea685_kcc3cc8a6() -> Arc<String> { __nm_konst(2261028496853383532u64, "k_strata_kernel_debug_char_094ea685_kcc3cc8a6", k_strata_kernel_debug_char_094ea685_kcc3cc8a6__nm_init) }

fn k_strata_kernel_debug_char_094ea685_kf30a59dc__nm_init() -> Arc<String> {
return Arc::new(String::from("\\0"));
}

pub fn k_strata_kernel_debug_char_094ea685_kf30a59dc() -> Arc<String> { __nm_konst(9071932193349195477u64, "k_strata_kernel_debug_char_094ea685_kf30a59dc", k_strata_kernel_debug_char_094ea685_kf30a59dc__nm_init) }

fn k_strata_kernel_debug_char_094ea685_kf97fc024__nm_init() -> Arc<String> {
return Arc::new(String::from("\\u{"));
}

pub fn k_strata_kernel_debug_char_094ea685_kf97fc024() -> Arc<String> { __nm_konst(15103100484421738155u64, "k_strata_kernel_debug_char_094ea685_kf97fc024", k_strata_kernel_debug_char_094ea685_kf97fc024__nm_init) }

pub fn k_strata_kernel_debug_char_094ea685_l_1(mut a0: Big) -> Arc<String> {
let mut t_2: Big;
let mut t_3: u8;
let mut r_53: Arc<String>;
t_2 = Big::S(0i64);
t_3 = __nm_beq(a0.clone(), t_2);
if (t_3) != 0 {
r_53 = k_strata_kernel_debug_char_094ea685_kf30a59dc();
} else {
let mut t_4: Big;
let mut t_5: u8;
let mut r_52: Arc<String>;
t_4 = Big::S(9i64);
t_5 = __nm_beq(a0.clone(), t_4);
if (t_5) != 0 {
r_52 = k_strata_kernel_debug_char_094ea685_k2453cb14();
} else {
let mut t_6: Big;
let mut t_7: u8;
let mut r_51: Arc<String>;
t_6 = Big::S(10i64);
t_7 = __nm_beq(a0.clone(), t_6);
if (t_7) != 0 {
r_51 = k_strata_kernel_debug_char_094ea685_k09d9ba64();
} else {
let mut t_8: Big;
let mut t_9: u8;
let mut r_50: Arc<String>;
t_8 = Big::S(13i64);
t_9 = __nm_beq(a0.clone(), t_8);
if (t_9) != 0 {
r_50 = k_strata_kernel_debug_char_094ea685_k83daf37e();
} else {
let mut t_10: Big;
let mut t_11: u8;
let mut r_49: Arc<String>;
t_10 = Big::S(92i64);
t_11 = __nm_beq(a0.clone(), t_10);
if (t_11) != 0 {
r_49 = k_strata_kernel_debug_char_094ea685_k7ca07dde();
} else {
let mut t_12: Big;
let mut t_13: u8;
let mut r_48: Arc<String>;
t_12 = Big::S(39i64);
t_13 = __nm_beq(a0.clone(), t_12);
if (t_13) != 0 {
let mut t_14: Arc<String>;
let mut t_15: Arc<Vec<Big>>;
let mut t_16: Arc<Vec<Big>>;
let mut t_17: Arc<String>;
t_14 = k_strata_kernel_debug_char_094ea685_k757417c5();
t_15 = k_strata_kernel_debug_char_094ea685_k2e9a0998();
t_16 = { let mut __t = t_15; let __v = a0; __nm_push("strata.kernel.debug.char", &mut __t, __v); __t };
t_17 = k_std_unicode_encode_7dd1ca56(t_16);
r_48 = __nm_cat(t_14, &*{t_17});
} else {
let mut t_18: Big;
let mut t_19: u8;
let mut t_20: Big;
let mut t_21: u8;
let mut t_22: u8;
let mut r_47: Arc<String>;
t_18 = Big::S(32i64);
t_19 = __nm_blt(a0.clone(), t_18);
t_20 = Big::S(127i64);
t_21 = __nm_beq(a0.clone(), t_20);
t_22 = ((t_19) | (t_21));
if (t_22) != 0 {
let mut t_23: Arc<String>;
let mut t_41: Arc<dyn Fn(Big) -> Arc<String>>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
t_23 = k_strata_kernel_debug_char_094ea685_kf97fc024();
t_41 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_char_094ea685_l_24(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_42 = (&*(t_41))(a0);
t_43 = __nm_cat(t_23, &*{t_42});
t_44 = k_strata_kernel_debug_char_094ea685_kcc3cc8a6();
r_47 = __nm_cat(t_43, &*{t_44});
} else {
let mut t_45: Arc<Vec<Big>>;
let mut t_46: Arc<Vec<Big>>;
t_45 = k_strata_kernel_debug_char_094ea685_k2e9a0998();
t_46 = { let mut __t = t_45; let __v = a0; __nm_push("strata.kernel.debug.char", &mut __t, __v); __t };
r_47 = k_std_unicode_encode_7dd1ca56(t_46);
}
r_48 = r_47;
}
r_49 = r_48;
}
r_50 = r_49;
}
r_51 = r_50;
}
r_52 = r_51;
}
r_53 = r_52;
}
return r_53;
}

pub fn k_strata_kernel_debug_char_094ea685_l_24(mut a0: Big) -> Arc<String> {
let mut t_25: Big;
let mut t_26: u8;
let mut r_40: Arc<String>;
let mut slf: Arc<dyn Fn(Big) -> Arc<String>>;
slf = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_char_094ea685_l_24(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_25 = Big::S(16i64);
t_26 = __nm_blt(a0.clone(), t_25);
if (t_26) != 0 {
let mut t_27: Arc<Vec<Big>>;
let mut t_28: Big;
let mut t_29: u8;
let mut r_32: Big;
let mut t_33: Arc<Vec<Big>>;
t_27 = k_strata_kernel_debug_char_094ea685_k2e9a0998();
t_28 = Big::S(10i64);
t_29 = __nm_blt(a0.clone(), t_28);
if (t_29) != 0 {
let mut t_30: Big;
t_30 = Big::S(48i64);
r_32 = __nm_badd(a0, t_30);
} else {
let mut t_31: Big;
t_31 = Big::S(87i64);
r_32 = __nm_badd(a0, t_31);
}
t_33 = { let mut __t = t_27; let __v = r_32; __nm_push("strata.kernel.debug.char", &mut __t, __v); __t };
r_40 = k_std_unicode_encode_7dd1ca56(t_33);
} else {
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Arc<String>;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Arc<String>;
t_34 = Big::S(16i64);
if (__nm_beq(t_34.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.char", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_35 = __nm_bediv(a0.clone(), t_34);
t_36 = (&*(slf.clone()))(t_35);
t_37 = Big::S(16i64);
if (__nm_beq(t_37.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.char", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_38 = __nm_bemod(a0, t_37);
t_39 = (&*(slf))(t_38);
r_40 = __nm_cat(t_36, &*{t_39});
}
return r_40;
}

pub fn k_strata_kernel_debug_i64_83d260ae(mut a0: i64) -> Arc<String> {
let mut t_0: Big;
t_0 = __nm_bofs(((a0) as i128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_map_44232892_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>, mut a1: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a2: Tstd_Map_53439446) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_0 = k_strata_kernel_debug_map_44232892_u_k664255ca();
t_1 = k_std_map_entries_53c3aff2(a2);
t_2 = k_strata_kernel_debug_map_44232892_u_ka178d27a();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.map");
let mut t_4: Tstd_Tuple2_dbd99d95;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut x_12: Arc<String>;
let mut r_17: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = (&*(a0.clone()))(t_4.f_0);
t_9 = k_strata_kernel_debug_map_44232892_u_k23a976c2();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = (&*(a1.clone()))(t_4.f_1);
x_12 = __nm_cat(t_10, &*{t_11});
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
v_13 = __f0;
t_14 = k_strata_kernel_debug_map_44232892_u_k7282d1b7();
t_15 = __nm_cat(v_13, &*{t_14});
t_16 = __nm_cat(t_15, &*{x_12});
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_16)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_17;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = k_strata_kernel_debug_map_44232892_u_k87b4aee1();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = v_18;
}
_ => {
__nm_trap();
}
}
}
t_20 = __nm_cat(t_0, &*{r_19});
t_21 = k_strata_kernel_debug_map_44232892_u_kd731316f();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_map_44232892_u_k23a976c2__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_44232892_u_k23a976c2() -> Arc<String> { __nm_konst(8982334616135652733u64, "k_strata_kernel_debug_map_44232892_u_k23a976c2", k_strata_kernel_debug_map_44232892_u_k23a976c2__nm_init) }

fn k_strata_kernel_debug_map_44232892_u_k664255ca__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_44232892_u_k664255ca() -> Arc<String> { __nm_konst(5005520836858488165u64, "k_strata_kernel_debug_map_44232892_u_k664255ca", k_strata_kernel_debug_map_44232892_u_k664255ca__nm_init) }

fn k_strata_kernel_debug_map_44232892_u_k7282d1b7__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_44232892_u_k7282d1b7() -> Arc<String> { __nm_konst(17144477152677295816u64, "k_strata_kernel_debug_map_44232892_u_k7282d1b7", k_strata_kernel_debug_map_44232892_u_k7282d1b7__nm_init) }

fn k_strata_kernel_debug_map_44232892_u_k87b4aee1__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_44232892_u_k87b4aee1() -> Arc<String> { __nm_konst(12919588631455862415u64, "k_strata_kernel_debug_map_44232892_u_k87b4aee1", k_strata_kernel_debug_map_44232892_u_k87b4aee1__nm_init) }

fn k_strata_kernel_debug_map_44232892_u_kd731316f__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_44232892_u_kd731316f() -> Arc<String> { __nm_konst(9231925312530005013u64, "k_strata_kernel_debug_map_44232892_u_kd731316f", k_strata_kernel_debug_map_44232892_u_kd731316f__nm_init) }

pub fn k_strata_kernel_debug_map_dd8188b6_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>, mut a2: Tstd_Map_43abfc77) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_0 = k_strata_kernel_debug_map_dd8188b6_u_k3ef6d6ff();
t_1 = k_std_map_entries_72a575c4(a2);
t_2 = k_strata_kernel_debug_map_dd8188b6_u_k312c240c();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.map");
let mut t_4: Tstd_Tuple2_a2ca5eaf;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut x_12: Arc<String>;
let mut r_17: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = (&*(a0.clone()))(t_4.f_0);
t_9 = k_strata_kernel_debug_map_dd8188b6_u_kd2ab8e8e();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = (&*(a1.clone()))(t_4.f_1);
x_12 = __nm_cat(t_10, &*{t_11});
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_12)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
v_13 = __f0;
t_14 = k_strata_kernel_debug_map_dd8188b6_u_k920fafdc();
t_15 = __nm_cat(v_13, &*{t_14});
t_16 = __nm_cat(t_15, &*{x_12});
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_16)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_17;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = k_strata_kernel_debug_map_dd8188b6_u_k1ce99110();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = v_18;
}
_ => {
__nm_trap();
}
}
}
t_20 = __nm_cat(t_0, &*{r_19});
t_21 = k_strata_kernel_debug_map_dd8188b6_u_kff2ab9bb();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_map_dd8188b6_u_k1ce99110__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_dd8188b6_u_k1ce99110() -> Arc<String> { __nm_konst(4851689166211487020u64, "k_strata_kernel_debug_map_dd8188b6_u_k1ce99110", k_strata_kernel_debug_map_dd8188b6_u_k1ce99110__nm_init) }

fn k_strata_kernel_debug_map_dd8188b6_u_k3ef6d6ff__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_dd8188b6_u_k3ef6d6ff() -> Arc<String> { __nm_konst(15791070405552841883u64, "k_strata_kernel_debug_map_dd8188b6_u_k3ef6d6ff", k_strata_kernel_debug_map_dd8188b6_u_k3ef6d6ff__nm_init) }

fn k_strata_kernel_debug_map_dd8188b6_u_k920fafdc__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_dd8188b6_u_k920fafdc() -> Arc<String> { __nm_konst(8799481085338879844u64, "k_strata_kernel_debug_map_dd8188b6_u_k920fafdc", k_strata_kernel_debug_map_dd8188b6_u_k920fafdc__nm_init) }

fn k_strata_kernel_debug_map_dd8188b6_u_kd2ab8e8e__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_dd8188b6_u_kd2ab8e8e() -> Arc<String> { __nm_konst(8723004156088519992u64, "k_strata_kernel_debug_map_dd8188b6_u_kd2ab8e8e", k_strata_kernel_debug_map_dd8188b6_u_kd2ab8e8e__nm_init) }

fn k_strata_kernel_debug_map_dd8188b6_u_kff2ab9bb__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_dd8188b6_u_kff2ab9bb() -> Arc<String> { __nm_konst(4931830165873525122u64, "k_strata_kernel_debug_map_dd8188b6_u_kff2ab9bb", k_strata_kernel_debug_map_dd8188b6_u_kff2ab9bb__nm_init) }

pub fn k_strata_kernel_debug_model_core_tenant_ru_eb124835(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String> {
let mut r_20: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
let mut v_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_k56daff56();
t_2 = k_strata_kernel_debug_str_366768f8(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_ka0bb4b8b();
r_20 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
let mut v_5: i64;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_5 = __f0;
t_6 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_kc2c1a530();
t_7 = k_strata_kernel_debug_i64_83d260ae(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_ka0bb4b8b();
r_20 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_k4d10327b();
t_12 = k_strata_kernel_debug_str_366768f8(v_10);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_ka0bb4b8b();
r_20 = __nm_cat(t_13, &*{t_14});
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
let mut v_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
v_15 = __f0;
t_16 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_k5d43e6bc();
t_17 = k_strata_kernel_debug_str_366768f8(v_15);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_ka0bb4b8b();
r_20 = __nm_cat(t_18, &*{t_19});
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

fn k_strata_kernel_debug_model_core_tenant_ru_eb124835_k4d10327b__nm_init() -> Arc<String> {
return Arc::new(String::from("Str("));
}

pub fn k_strata_kernel_debug_model_core_tenant_ru_eb124835_k4d10327b() -> Arc<String> { __nm_konst(3244417846881305383u64, "k_strata_kernel_debug_model_core_tenant_ru_eb124835_k4d10327b", k_strata_kernel_debug_model_core_tenant_ru_eb124835_k4d10327b__nm_init) }

fn k_strata_kernel_debug_model_core_tenant_ru_eb124835_k56daff56__nm_init() -> Arc<String> {
return Arc::new(String::from("Ident("));
}

pub fn k_strata_kernel_debug_model_core_tenant_ru_eb124835_k56daff56() -> Arc<String> { __nm_konst(6875310486780355097u64, "k_strata_kernel_debug_model_core_tenant_ru_eb124835_k56daff56", k_strata_kernel_debug_model_core_tenant_ru_eb124835_k56daff56__nm_init) }

fn k_strata_kernel_debug_model_core_tenant_ru_eb124835_k5d43e6bc__nm_init() -> Arc<String> {
return Arc::new(String::from("Sym("));
}

pub fn k_strata_kernel_debug_model_core_tenant_ru_eb124835_k5d43e6bc() -> Arc<String> { __nm_konst(13504788634237768878u64, "k_strata_kernel_debug_model_core_tenant_ru_eb124835_k5d43e6bc", k_strata_kernel_debug_model_core_tenant_ru_eb124835_k5d43e6bc__nm_init) }

fn k_strata_kernel_debug_model_core_tenant_ru_eb124835_ka0bb4b8b__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_model_core_tenant_ru_eb124835_ka0bb4b8b() -> Arc<String> { __nm_konst(10231453480701238842u64, "k_strata_kernel_debug_model_core_tenant_ru_eb124835_ka0bb4b8b", k_strata_kernel_debug_model_core_tenant_ru_eb124835_ka0bb4b8b__nm_init) }

fn k_strata_kernel_debug_model_core_tenant_ru_eb124835_kc2c1a530__nm_init() -> Arc<String> {
return Arc::new(String::from("Int("));
}

pub fn k_strata_kernel_debug_model_core_tenant_ru_eb124835_kc2c1a530() -> Arc<String> { __nm_konst(10803492533245090814u64, "k_strata_kernel_debug_model_core_tenant_ru_eb124835_kc2c1a530", k_strata_kernel_debug_model_core_tenant_ru_eb124835_kc2c1a530__nm_init) }

pub fn k_strata_kernel_debug_option_0099c69c_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>>, mut a1: Tstd_Option_9c2dd50d) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_5 = k_strata_kernel_debug_option_0099c69c_u_k1f44ba5f();
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
let mut v_0: Tstrata_types_RecordId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_0099c69c_u_ke248dd98();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_0099c69c_u_k6a61a054();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_0099c69c_u_k1f44ba5f__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_0099c69c_u_k1f44ba5f() -> Arc<String> { __nm_konst(3257858660827099869u64, "k_strata_kernel_debug_option_0099c69c_u_k1f44ba5f", k_strata_kernel_debug_option_0099c69c_u_k1f44ba5f__nm_init) }

fn k_strata_kernel_debug_option_0099c69c_u_k6a61a054__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_0099c69c_u_k6a61a054() -> Arc<String> { __nm_konst(5714443343249652279u64, "k_strata_kernel_debug_option_0099c69c_u_k6a61a054", k_strata_kernel_debug_option_0099c69c_u_k6a61a054__nm_init) }

fn k_strata_kernel_debug_option_0099c69c_u_ke248dd98__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_0099c69c_u_ke248dd98() -> Arc<String> { __nm_konst(9009295341204004446u64, "k_strata_kernel_debug_option_0099c69c_u_ke248dd98", k_strata_kernel_debug_option_0099c69c_u_ke248dd98__nm_init) }

pub fn k_strata_kernel_debug_option_0d732686_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_AggregateDef>>) -> Arc<String>>, mut a1: Tstd_Option_b7a94a80) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_5 = k_strata_kernel_debug_option_0d732686_u_k6a2a964e();
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_0d732686_u_kf61bcd2f();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_0d732686_u_k00f4dcb3();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_0d732686_u_k00f4dcb3__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_0d732686_u_k00f4dcb3() -> Arc<String> { __nm_konst(11284372316631098828u64, "k_strata_kernel_debug_option_0d732686_u_k00f4dcb3", k_strata_kernel_debug_option_0d732686_u_k00f4dcb3__nm_init) }

fn k_strata_kernel_debug_option_0d732686_u_k6a2a964e__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_0d732686_u_k6a2a964e() -> Arc<String> { __nm_konst(7805262218361727829u64, "k_strata_kernel_debug_option_0d732686_u_k6a2a964e", k_strata_kernel_debug_option_0d732686_u_k6a2a964e__nm_init) }

fn k_strata_kernel_debug_option_0d732686_u_kf61bcd2f__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_0d732686_u_kf61bcd2f() -> Arc<String> { __nm_konst(17950853438887191767u64, "k_strata_kernel_debug_option_0d732686_u_kf61bcd2f", k_strata_kernel_debug_option_0d732686_u_kf61bcd2f__nm_init) }

pub fn k_strata_kernel_debug_option_1500d187_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>, mut a1: Tstd_Option_1e37c2cf) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e37c2cf::C0 => {
r_5 = k_strata_kernel_debug_option_1500d187_u_ka4d34adf();
}
__nm_Tstd_Option_1e37c2cf::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerUnit;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_1500d187_u_k27be31fe();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_1500d187_u_kac20aece();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_1500d187_u_k27be31fe__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_1500d187_u_k27be31fe() -> Arc<String> { __nm_konst(12203385166937655923u64, "k_strata_kernel_debug_option_1500d187_u_k27be31fe", k_strata_kernel_debug_option_1500d187_u_k27be31fe__nm_init) }

fn k_strata_kernel_debug_option_1500d187_u_ka4d34adf__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_1500d187_u_ka4d34adf() -> Arc<String> { __nm_konst(5208674709669792804u64, "k_strata_kernel_debug_option_1500d187_u_ka4d34adf", k_strata_kernel_debug_option_1500d187_u_ka4d34adf__nm_init) }

fn k_strata_kernel_debug_option_1500d187_u_kac20aece__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_1500d187_u_kac20aece() -> Arc<String> { __nm_konst(12773253957556778100u64, "k_strata_kernel_debug_option_1500d187_u_kac20aece", k_strata_kernel_debug_option_1500d187_u_kac20aece__nm_init) }

pub fn k_strata_kernel_debug_option_1def8fc2_u(mut a0: Arc<dyn Fn(Tstrata_types_TreeDef) -> Arc<String>>, mut a1: Tstd_Option_1397fb54) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1397fb54::C0 => {
r_5 = k_strata_kernel_debug_option_1def8fc2_u_k152165eb();
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
let mut v_0: Tstrata_types_TreeDef;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_1def8fc2_u_kd9852643();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_1def8fc2_u_kd402f2e0();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_1def8fc2_u_k152165eb__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_1def8fc2_u_k152165eb() -> Arc<String> { __nm_konst(3770906581820018333u64, "k_strata_kernel_debug_option_1def8fc2_u_k152165eb", k_strata_kernel_debug_option_1def8fc2_u_k152165eb__nm_init) }

fn k_strata_kernel_debug_option_1def8fc2_u_kd402f2e0__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_1def8fc2_u_kd402f2e0() -> Arc<String> { __nm_konst(13839951441238098772u64, "k_strata_kernel_debug_option_1def8fc2_u_kd402f2e0", k_strata_kernel_debug_option_1def8fc2_u_kd402f2e0__nm_init) }

fn k_strata_kernel_debug_option_1def8fc2_u_kd9852643__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_1def8fc2_u_kd9852643() -> Arc<String> { __nm_konst(10756371526282362749u64, "k_strata_kernel_debug_option_1def8fc2_u_kd9852643", k_strata_kernel_debug_option_1def8fc2_u_kd9852643__nm_init) }

pub fn k_strata_kernel_debug_option_1f5f57a2_u(mut a0: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>, mut a1: Tstd_Option_28e54c83) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_5 = k_strata_kernel_debug_option_1f5f57a2_u_ke928a3b9();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_0: Tstrata_types_Expr;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_1f5f57a2_u_kb91a76dc();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_1f5f57a2_u_k1e0953b6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_1f5f57a2_u_k1e0953b6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_1f5f57a2_u_k1e0953b6() -> Arc<String> { __nm_konst(7174388000351282010u64, "k_strata_kernel_debug_option_1f5f57a2_u_k1e0953b6", k_strata_kernel_debug_option_1f5f57a2_u_k1e0953b6__nm_init) }

fn k_strata_kernel_debug_option_1f5f57a2_u_kb91a76dc__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_1f5f57a2_u_kb91a76dc() -> Arc<String> { __nm_konst(17048012335840049459u64, "k_strata_kernel_debug_option_1f5f57a2_u_kb91a76dc", k_strata_kernel_debug_option_1f5f57a2_u_kb91a76dc__nm_init) }

fn k_strata_kernel_debug_option_1f5f57a2_u_ke928a3b9__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_1f5f57a2_u_ke928a3b9() -> Arc<String> { __nm_konst(9766580882173444103u64, "k_strata_kernel_debug_option_1f5f57a2_u_ke928a3b9", k_strata_kernel_debug_option_1f5f57a2_u_ke928a3b9__nm_init) }

pub fn k_strata_kernel_debug_option_20a64c27_u(mut a0: Arc<dyn Fn(u32) -> Arc<String>>, mut a1: Tstd_Option_e029f5cd) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_5 = k_strata_kernel_debug_option_20a64c27_u_kfcdd3aa2();
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_0: u32;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_20a64c27_u_k77c4f969();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_20a64c27_u_k1c1457d7();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_20a64c27_u_k1c1457d7__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_20a64c27_u_k1c1457d7() -> Arc<String> { __nm_konst(11315991080593413115u64, "k_strata_kernel_debug_option_20a64c27_u_k1c1457d7", k_strata_kernel_debug_option_20a64c27_u_k1c1457d7__nm_init) }

fn k_strata_kernel_debug_option_20a64c27_u_k77c4f969__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_20a64c27_u_k77c4f969() -> Arc<String> { __nm_konst(16547569066807341951u64, "k_strata_kernel_debug_option_20a64c27_u_k77c4f969", k_strata_kernel_debug_option_20a64c27_u_k77c4f969__nm_init) }

fn k_strata_kernel_debug_option_20a64c27_u_kfcdd3aa2__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_20a64c27_u_kfcdd3aa2() -> Arc<String> { __nm_konst(4341642111049243535u64, "k_strata_kernel_debug_option_20a64c27_u_kfcdd3aa2", k_strata_kernel_debug_option_20a64c27_u_kfcdd3aa2__nm_init) }

pub fn k_strata_kernel_debug_option_248b9a38_u(mut a0: Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<String>>, mut a1: Tstd_Option_d2b846bf) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2b846bf::C0 => {
r_5 = k_strata_kernel_debug_option_248b9a38_u_k0ecfb586();
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
let mut v_0: Tstrata_types_TimeBucket;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_248b9a38_u_k764f00d8();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_248b9a38_u_kbeb6f75e();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_248b9a38_u_k0ecfb586__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_248b9a38_u_k0ecfb586() -> Arc<String> { __nm_konst(16748807644871128835u64, "k_strata_kernel_debug_option_248b9a38_u_k0ecfb586", k_strata_kernel_debug_option_248b9a38_u_k0ecfb586__nm_init) }

fn k_strata_kernel_debug_option_248b9a38_u_k764f00d8__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_248b9a38_u_k764f00d8() -> Arc<String> { __nm_konst(3776319291251839439u64, "k_strata_kernel_debug_option_248b9a38_u_k764f00d8", k_strata_kernel_debug_option_248b9a38_u_k764f00d8__nm_init) }

fn k_strata_kernel_debug_option_248b9a38_u_kbeb6f75e__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_248b9a38_u_kbeb6f75e() -> Arc<String> { __nm_konst(6759431491709358611u64, "k_strata_kernel_debug_option_248b9a38_u_kbeb6f75e", k_strata_kernel_debug_option_248b9a38_u_kbeb6f75e__nm_init) }

pub fn k_strata_kernel_debug_option_38f43224_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>, mut a1: Tstd_Option_e67dac91) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_5 = k_strata_kernel_debug_option_38f43224_u_k7632faec();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_0: Tstrata_types_FieldId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_38f43224_u_k977d3909();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_38f43224_u_kbcf1de07();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_38f43224_u_k7632faec__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_38f43224_u_k7632faec() -> Arc<String> { __nm_konst(2296477071761688253u64, "k_strata_kernel_debug_option_38f43224_u_k7632faec", k_strata_kernel_debug_option_38f43224_u_k7632faec__nm_init) }

fn k_strata_kernel_debug_option_38f43224_u_k977d3909__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_38f43224_u_k977d3909() -> Arc<String> { __nm_konst(3925953205713452117u64, "k_strata_kernel_debug_option_38f43224_u_k977d3909", k_strata_kernel_debug_option_38f43224_u_k977d3909__nm_init) }

fn k_strata_kernel_debug_option_38f43224_u_kbcf1de07__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_38f43224_u_kbcf1de07() -> Arc<String> { __nm_konst(8380934666169365070u64, "k_strata_kernel_debug_option_38f43224_u_kbcf1de07", k_strata_kernel_debug_option_38f43224_u_kbcf1de07__nm_init) }

pub fn k_strata_kernel_debug_option_44252ed0_u(mut a0: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<String>>, mut a1: Tstd_Option_b2614e51) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_5 = k_strata_kernel_debug_option_44252ed0_u_ka0e689aa();
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
let mut v_0: Tstrata_types_Timestamp;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_44252ed0_u_kd2d1323c();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_44252ed0_u_k3c31e38d();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_44252ed0_u_k3c31e38d__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_44252ed0_u_k3c31e38d() -> Arc<String> { __nm_konst(3291358001858451319u64, "k_strata_kernel_debug_option_44252ed0_u_k3c31e38d", k_strata_kernel_debug_option_44252ed0_u_k3c31e38d__nm_init) }

fn k_strata_kernel_debug_option_44252ed0_u_ka0e689aa__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_44252ed0_u_ka0e689aa() -> Arc<String> { __nm_konst(12500918392812910366u64, "k_strata_kernel_debug_option_44252ed0_u_ka0e689aa", k_strata_kernel_debug_option_44252ed0_u_ka0e689aa__nm_init) }

fn k_strata_kernel_debug_option_44252ed0_u_kd2d1323c__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_44252ed0_u_kd2d1323c() -> Arc<String> { __nm_konst(17089511934014803199u64, "k_strata_kernel_debug_option_44252ed0_u_kd2d1323c", k_strata_kernel_debug_option_44252ed0_u_kd2d1323c__nm_init) }

pub fn k_strata_kernel_debug_option_4e17a5b7_u(mut a0: Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<String>>, mut a1: Tstd_Option_d492c3dc) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_5 = k_strata_kernel_debug_option_4e17a5b7_u_kcfbef208();
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_0: Tstrata_types_PersonalDeclaration;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_4e17a5b7_u_k9aa36fda();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_4e17a5b7_u_k09274b0b();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_4e17a5b7_u_k09274b0b__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_4e17a5b7_u_k09274b0b() -> Arc<String> { __nm_konst(4790987393650103362u64, "k_strata_kernel_debug_option_4e17a5b7_u_k09274b0b", k_strata_kernel_debug_option_4e17a5b7_u_k09274b0b__nm_init) }

fn k_strata_kernel_debug_option_4e17a5b7_u_k9aa36fda__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_4e17a5b7_u_k9aa36fda() -> Arc<String> { __nm_konst(11876549864881808304u64, "k_strata_kernel_debug_option_4e17a5b7_u_k9aa36fda", k_strata_kernel_debug_option_4e17a5b7_u_k9aa36fda__nm_init) }

fn k_strata_kernel_debug_option_4e17a5b7_u_kcfbef208__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_4e17a5b7_u_kcfbef208() -> Arc<String> { __nm_konst(11369950378002676182u64, "k_strata_kernel_debug_option_4e17a5b7_u_kcfbef208", k_strata_kernel_debug_option_4e17a5b7_u_kcfbef208__nm_init) }

pub fn k_strata_kernel_debug_option_538d709b_u(mut a0: Arc<dyn Fn(i64) -> Arc<String>>, mut a1: Tstd_Option_960e8fd3) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_5 = k_strata_kernel_debug_option_538d709b_u_k50c0011f();
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_0: i64;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_538d709b_u_k82513d39();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_538d709b_u_k6f9dd873();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_538d709b_u_k50c0011f__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_538d709b_u_k50c0011f() -> Arc<String> { __nm_konst(10329032880587373486u64, "k_strata_kernel_debug_option_538d709b_u_k50c0011f", k_strata_kernel_debug_option_538d709b_u_k50c0011f__nm_init) }

fn k_strata_kernel_debug_option_538d709b_u_k6f9dd873__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_538d709b_u_k6f9dd873() -> Arc<String> { __nm_konst(6721095174073821364u64, "k_strata_kernel_debug_option_538d709b_u_k6f9dd873", k_strata_kernel_debug_option_538d709b_u_k6f9dd873__nm_init) }

fn k_strata_kernel_debug_option_538d709b_u_k82513d39__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_538d709b_u_k82513d39() -> Arc<String> { __nm_konst(7772139742356881645u64, "k_strata_kernel_debug_option_538d709b_u_k82513d39", k_strata_kernel_debug_option_538d709b_u_k82513d39__nm_init) }

pub fn k_strata_kernel_debug_option_6945fc0d_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<String>>, mut a1: Tstd_Option_a1c65d1b) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_5 = k_strata_kernel_debug_option_6945fc0d_u_k6dac63e3();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_6945fc0d_u_k01f7c3cb();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_6945fc0d_u_kd1d7bb7c();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_6945fc0d_u_k01f7c3cb__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_6945fc0d_u_k01f7c3cb() -> Arc<String> { __nm_konst(16500366123072080995u64, "k_strata_kernel_debug_option_6945fc0d_u_k01f7c3cb", k_strata_kernel_debug_option_6945fc0d_u_k01f7c3cb__nm_init) }

fn k_strata_kernel_debug_option_6945fc0d_u_k6dac63e3__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_6945fc0d_u_k6dac63e3() -> Arc<String> { __nm_konst(2953556232186796510u64, "k_strata_kernel_debug_option_6945fc0d_u_k6dac63e3", k_strata_kernel_debug_option_6945fc0d_u_k6dac63e3__nm_init) }

fn k_strata_kernel_debug_option_6945fc0d_u_kd1d7bb7c__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_6945fc0d_u_kd1d7bb7c() -> Arc<String> { __nm_konst(1104323801922560439u64, "k_strata_kernel_debug_option_6945fc0d_u_kd1d7bb7c", k_strata_kernel_debug_option_6945fc0d_u_kd1d7bb7c__nm_init) }

pub fn k_strata_kernel_debug_option_948d7582_u(mut a0: Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<String>>, mut a1: Tstd_Option_2ff8609c) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_5 = k_strata_kernel_debug_option_948d7582_u_k46c4e40d();
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
let mut v_0: Tstrata_types_SummaryDecl;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_948d7582_u_k278abc06();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_948d7582_u_k5e9a6ffe();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_948d7582_u_k278abc06__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_948d7582_u_k278abc06() -> Arc<String> { __nm_konst(17135838171924582770u64, "k_strata_kernel_debug_option_948d7582_u_k278abc06", k_strata_kernel_debug_option_948d7582_u_k278abc06__nm_init) }

fn k_strata_kernel_debug_option_948d7582_u_k46c4e40d__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_948d7582_u_k46c4e40d() -> Arc<String> { __nm_konst(15814956531987336463u64, "k_strata_kernel_debug_option_948d7582_u_k46c4e40d", k_strata_kernel_debug_option_948d7582_u_k46c4e40d__nm_init) }

fn k_strata_kernel_debug_option_948d7582_u_k5e9a6ffe__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_948d7582_u_k5e9a6ffe() -> Arc<String> { __nm_konst(12469464650015642243u64, "k_strata_kernel_debug_option_948d7582_u_k5e9a6ffe", k_strata_kernel_debug_option_948d7582_u_k5e9a6ffe__nm_init) }

pub fn k_strata_kernel_debug_option_c8c442a3_u(mut a0: Arc<dyn Fn(u64) -> Arc<String>>, mut a1: Tstd_Option_dc91a3d8) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_5 = k_strata_kernel_debug_option_c8c442a3_u_k3fe14bdb();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_0: u64;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_c8c442a3_u_kff95691e();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_c8c442a3_u_k9ed839f2();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_c8c442a3_u_k3fe14bdb__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_c8c442a3_u_k3fe14bdb() -> Arc<String> { __nm_konst(6117507919512128371u64, "k_strata_kernel_debug_option_c8c442a3_u_k3fe14bdb", k_strata_kernel_debug_option_c8c442a3_u_k3fe14bdb__nm_init) }

fn k_strata_kernel_debug_option_c8c442a3_u_k9ed839f2__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_c8c442a3_u_k9ed839f2() -> Arc<String> { __nm_konst(17609581520293056153u64, "k_strata_kernel_debug_option_c8c442a3_u_k9ed839f2", k_strata_kernel_debug_option_c8c442a3_u_k9ed839f2__nm_init) }

fn k_strata_kernel_debug_option_c8c442a3_u_kff95691e__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_c8c442a3_u_kff95691e() -> Arc<String> { __nm_konst(18170144090057722051u64, "k_strata_kernel_debug_option_c8c442a3_u_kff95691e", k_strata_kernel_debug_option_c8c442a3_u_kff95691e__nm_init) }

pub fn k_strata_kernel_debug_option_ebf99868_u(mut a0: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>, mut a1: Tstd_Option_2ae9e396) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_5 = k_strata_kernel_debug_option_ebf99868_u_k89ddc595();
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_0: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_ebf99868_u_k683758c9();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_ebf99868_u_k10abaee6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_ebf99868_u_k10abaee6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_ebf99868_u_k10abaee6() -> Arc<String> { __nm_konst(13683619446317849179u64, "k_strata_kernel_debug_option_ebf99868_u_k10abaee6", k_strata_kernel_debug_option_ebf99868_u_k10abaee6__nm_init) }

fn k_strata_kernel_debug_option_ebf99868_u_k683758c9__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_ebf99868_u_k683758c9() -> Arc<String> { __nm_konst(16148445671017730035u64, "k_strata_kernel_debug_option_ebf99868_u_k683758c9", k_strata_kernel_debug_option_ebf99868_u_k683758c9__nm_init) }

fn k_strata_kernel_debug_option_ebf99868_u_k89ddc595__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_ebf99868_u_k89ddc595() -> Arc<String> { __nm_konst(16792842621167336176u64, "k_strata_kernel_debug_option_ebf99868_u_k89ddc595", k_strata_kernel_debug_option_ebf99868_u_k89ddc595__nm_init) }

pub fn k_strata_kernel_debug_option_ef8088c7_u(mut a0: Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<String>>, mut a1: Tstd_Option_256324a5) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_256324a5::C0 => {
r_5 = k_strata_kernel_debug_option_ef8088c7_u_k82bbc849();
}
__nm_Tstd_Option_256324a5::C1(__f0) => {
let mut v_0: Tstrata_types_Normalisation;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_ef8088c7_u_k5290596d();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_ef8088c7_u_k699e63a5();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_ef8088c7_u_k5290596d__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_ef8088c7_u_k5290596d() -> Arc<String> { __nm_konst(2890853254897507485u64, "k_strata_kernel_debug_option_ef8088c7_u_k5290596d", k_strata_kernel_debug_option_ef8088c7_u_k5290596d__nm_init) }

fn k_strata_kernel_debug_option_ef8088c7_u_k699e63a5__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_ef8088c7_u_k699e63a5() -> Arc<String> { __nm_konst(12744074893361206220u64, "k_strata_kernel_debug_option_ef8088c7_u_k699e63a5", k_strata_kernel_debug_option_ef8088c7_u_k699e63a5__nm_init) }

fn k_strata_kernel_debug_option_ef8088c7_u_k82bbc849__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_ef8088c7_u_k82bbc849() -> Arc<String> { __nm_konst(17425848334218598785u64, "k_strata_kernel_debug_option_ef8088c7_u_k82bbc849", k_strata_kernel_debug_option_ef8088c7_u_k82bbc849__nm_init) }

pub fn k_strata_kernel_debug_option_f6a40fe6_u(mut a0: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>, mut a1: Tstd_Option_7793767e) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
r_5 = k_strata_kernel_debug_option_f6a40fe6_u_kf6b48862();
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
let mut v_0: Tstrata_types_IndexPosition;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_f6a40fe6_u_kfd79935d();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_f6a40fe6_u_k3d0ba1a3();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_f6a40fe6_u_k3d0ba1a3__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_f6a40fe6_u_k3d0ba1a3() -> Arc<String> { __nm_konst(18124805938503120771u64, "k_strata_kernel_debug_option_f6a40fe6_u_k3d0ba1a3", k_strata_kernel_debug_option_f6a40fe6_u_k3d0ba1a3__nm_init) }

fn k_strata_kernel_debug_option_f6a40fe6_u_kf6b48862__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_f6a40fe6_u_kf6b48862() -> Arc<String> { __nm_konst(6844235020161557551u64, "k_strata_kernel_debug_option_f6a40fe6_u_kf6b48862", k_strata_kernel_debug_option_f6a40fe6_u_kf6b48862__nm_init) }

fn k_strata_kernel_debug_option_f6a40fe6_u_kfd79935d__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_f6a40fe6_u_kfd79935d() -> Arc<String> { __nm_konst(11444220610259315935u64, "k_strata_kernel_debug_option_f6a40fe6_u_kfd79935d", k_strata_kernel_debug_option_f6a40fe6_u_kfd79935d__nm_init) }

pub fn k_strata_kernel_debug_set_21f093e8_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a1: Tstd_Set_284063f7) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_0 = k_strata_kernel_debug_set_21f093e8_u_k20cf34bb();
t_1 = k_std_set_elements_d9bfcab4(a1);
t_2 = k_strata_kernel_debug_set_21f093e8_u_k63cc0d24();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.set");
let mut t_4: Arc<String>;
let mut x_8: Arc<String>;
let mut r_13: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
x_8 = (&*(a0.clone()))(t_4);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_8)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
v_9 = __f0;
t_10 = k_strata_kernel_debug_set_21f093e8_u_kaf8be3d9();
t_11 = __nm_cat(v_9, &*{t_10});
t_12 = __nm_cat(t_11, &*{x_8});
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_13;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_15 = k_strata_kernel_debug_set_21f093e8_u_k8cff47ef();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = v_14;
}
_ => {
__nm_trap();
}
}
}
t_16 = __nm_cat(t_0, &*{r_15});
t_17 = k_strata_kernel_debug_set_21f093e8_u_k0e22c181();
return __nm_cat(t_16, &*{t_17});
}

fn k_strata_kernel_debug_set_21f093e8_u_k0e22c181__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_set_21f093e8_u_k0e22c181() -> Arc<String> { __nm_konst(10021070554636222555u64, "k_strata_kernel_debug_set_21f093e8_u_k0e22c181", k_strata_kernel_debug_set_21f093e8_u_k0e22c181__nm_init) }

fn k_strata_kernel_debug_set_21f093e8_u_k20cf34bb__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_set_21f093e8_u_k20cf34bb() -> Arc<String> { __nm_konst(13168903954203998055u64, "k_strata_kernel_debug_set_21f093e8_u_k20cf34bb", k_strata_kernel_debug_set_21f093e8_u_k20cf34bb__nm_init) }

fn k_strata_kernel_debug_set_21f093e8_u_k8cff47ef__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_set_21f093e8_u_k8cff47ef() -> Arc<String> { __nm_konst(14285531185270386930u64, "k_strata_kernel_debug_set_21f093e8_u_k8cff47ef", k_strata_kernel_debug_set_21f093e8_u_k8cff47ef__nm_init) }

fn k_strata_kernel_debug_set_21f093e8_u_kaf8be3d9__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_set_21f093e8_u_kaf8be3d9() -> Arc<String> { __nm_konst(3350069252792107564u64, "k_strata_kernel_debug_set_21f093e8_u_kaf8be3d9", k_strata_kernel_debug_set_21f093e8_u_kaf8be3d9__nm_init) }

pub fn k_strata_kernel_debug_set_75d164ee_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<String>>, mut a1: Tstd_Set_ce3f58bf) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstrata_types_ObjectAction>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_0 = k_strata_kernel_debug_set_75d164ee_u_k1c8f8256();
t_1 = k_std_set_elements_1cbeed7f(a1);
t_2 = k_strata_kernel_debug_set_75d164ee_u_kcde57ad9();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.set");
let mut t_4: Tstrata_types_ObjectAction;
let mut x_8: Arc<String>;
let mut r_13: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
x_8 = (&*(a0.clone()))(t_4);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_8)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
v_9 = __f0;
t_10 = k_strata_kernel_debug_set_75d164ee_u_k75708abf();
t_11 = __nm_cat(v_9, &*{t_10});
t_12 = __nm_cat(t_11, &*{x_8});
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_13;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_15 = k_strata_kernel_debug_set_75d164ee_u_k7c0828ea();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = v_14;
}
_ => {
__nm_trap();
}
}
}
t_16 = __nm_cat(t_0, &*{r_15});
t_17 = k_strata_kernel_debug_set_75d164ee_u_kd0f1b131();
return __nm_cat(t_16, &*{t_17});
}

fn k_strata_kernel_debug_set_75d164ee_u_k1c8f8256__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_set_75d164ee_u_k1c8f8256() -> Arc<String> { __nm_konst(13374563484670565999u64, "k_strata_kernel_debug_set_75d164ee_u_k1c8f8256", k_strata_kernel_debug_set_75d164ee_u_k1c8f8256__nm_init) }

fn k_strata_kernel_debug_set_75d164ee_u_k75708abf__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_set_75d164ee_u_k75708abf() -> Arc<String> { __nm_konst(3677836788834284399u64, "k_strata_kernel_debug_set_75d164ee_u_k75708abf", k_strata_kernel_debug_set_75d164ee_u_k75708abf__nm_init) }

fn k_strata_kernel_debug_set_75d164ee_u_k7c0828ea__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_set_75d164ee_u_k7c0828ea() -> Arc<String> { __nm_konst(13931642222146664378u64, "k_strata_kernel_debug_set_75d164ee_u_k7c0828ea", k_strata_kernel_debug_set_75d164ee_u_k7c0828ea__nm_init) }

fn k_strata_kernel_debug_set_75d164ee_u_kd0f1b131__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_set_75d164ee_u_kd0f1b131() -> Arc<String> { __nm_konst(10684720464975161915u64, "k_strata_kernel_debug_set_75d164ee_u_kd0f1b131", k_strata_kernel_debug_set_75d164ee_u_kd0f1b131__nm_init) }

pub fn k_strata_kernel_debug_set_787cea31_u(mut a0: Arc<dyn Fn(Tstrata_types_Action) -> Arc<String>>, mut a1: Tstd_Set_52c34521) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstrata_types_Action>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_0 = k_strata_kernel_debug_set_787cea31_u_k3dc941ff();
t_1 = k_std_set_elements_39aac489(a1);
t_2 = k_strata_kernel_debug_set_787cea31_u_kb3661333();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.set");
let mut t_4: Tstrata_types_Action;
let mut x_8: Arc<String>;
let mut r_13: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
x_8 = (&*(a0.clone()))(t_4);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_8)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
v_9 = __f0;
t_10 = k_strata_kernel_debug_set_787cea31_u_k38ee4cbc();
t_11 = __nm_cat(v_9, &*{t_10});
t_12 = __nm_cat(t_11, &*{x_8});
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_13;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_15 = k_strata_kernel_debug_set_787cea31_u_k4188ed1b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = v_14;
}
_ => {
__nm_trap();
}
}
}
t_16 = __nm_cat(t_0, &*{r_15});
t_17 = k_strata_kernel_debug_set_787cea31_u_kf97dbb59();
return __nm_cat(t_16, &*{t_17});
}

fn k_strata_kernel_debug_set_787cea31_u_k38ee4cbc__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_set_787cea31_u_k38ee4cbc() -> Arc<String> { __nm_konst(10037041270710542300u64, "k_strata_kernel_debug_set_787cea31_u_k38ee4cbc", k_strata_kernel_debug_set_787cea31_u_k38ee4cbc__nm_init) }

fn k_strata_kernel_debug_set_787cea31_u_k3dc941ff__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_set_787cea31_u_k3dc941ff() -> Arc<String> { __nm_konst(594767782672005134u64, "k_strata_kernel_debug_set_787cea31_u_k3dc941ff", k_strata_kernel_debug_set_787cea31_u_k3dc941ff__nm_init) }

fn k_strata_kernel_debug_set_787cea31_u_k4188ed1b__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_set_787cea31_u_k4188ed1b() -> Arc<String> { __nm_konst(10791362330635320930u64, "k_strata_kernel_debug_set_787cea31_u_k4188ed1b", k_strata_kernel_debug_set_787cea31_u_k4188ed1b__nm_init) }

fn k_strata_kernel_debug_set_787cea31_u_kf97dbb59__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_set_787cea31_u_kf97dbb59() -> Arc<String> { __nm_konst(987009005018652171u64, "k_strata_kernel_debug_set_787cea31_u_kf97dbb59", k_strata_kernel_debug_set_787cea31_u_kf97dbb59__nm_init) }

pub fn k_strata_kernel_debug_set_9a013951_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<String>>, mut a1: Tstd_Set_a4e5261e) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_0 = k_strata_kernel_debug_set_9a013951_u_ke70f8e30();
t_1 = k_std_set_elements_7ed4fff1(a1);
t_2 = k_strata_kernel_debug_set_9a013951_u_k38e4be37();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.set");
let mut t_4: Tstrata_types_RoleId;
let mut x_8: Arc<String>;
let mut r_13: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
x_8 = (&*(a0.clone()))(t_4);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_8)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
v_9 = __f0;
t_10 = k_strata_kernel_debug_set_9a013951_u_k5478aa1b();
t_11 = __nm_cat(v_9, &*{t_10});
t_12 = __nm_cat(t_11, &*{x_8});
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_13;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_15 = k_strata_kernel_debug_set_9a013951_u_k8c1d8e26();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_14: Arc<String>;
v_14 = __f0;
r_15 = v_14;
}
_ => {
__nm_trap();
}
}
}
t_16 = __nm_cat(t_0, &*{r_15});
t_17 = k_strata_kernel_debug_set_9a013951_u_k756e24d4();
return __nm_cat(t_16, &*{t_17});
}

fn k_strata_kernel_debug_set_9a013951_u_k5478aa1b__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_set_9a013951_u_k5478aa1b() -> Arc<String> { __nm_konst(10451271886624401414u64, "k_strata_kernel_debug_set_9a013951_u_k5478aa1b", k_strata_kernel_debug_set_9a013951_u_k5478aa1b__nm_init) }

fn k_strata_kernel_debug_set_9a013951_u_k756e24d4__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_set_9a013951_u_k756e24d4() -> Arc<String> { __nm_konst(16260420538164035023u64, "k_strata_kernel_debug_set_9a013951_u_k756e24d4", k_strata_kernel_debug_set_9a013951_u_k756e24d4__nm_init) }

fn k_strata_kernel_debug_set_9a013951_u_k8c1d8e26__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_set_9a013951_u_k8c1d8e26() -> Arc<String> { __nm_konst(9020127026409282821u64, "k_strata_kernel_debug_set_9a013951_u_k8c1d8e26", k_strata_kernel_debug_set_9a013951_u_k8c1d8e26__nm_init) }

fn k_strata_kernel_debug_set_9a013951_u_ke70f8e30__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_set_9a013951_u_ke70f8e30() -> Arc<String> { __nm_konst(3690652514099564530u64, "k_strata_kernel_debug_set_9a013951_u_ke70f8e30", k_strata_kernel_debug_set_9a013951_u_ke70f8e30__nm_init) }

pub fn k_strata_kernel_debug_str_366768f8(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<u32>>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_5: u64;
let mut t_6: u64;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8_kdaedec75();
t_1 = k_std_str_chars_34ebed42(a0);
t_2 = k_strata_kernel_debug_str_366768f8_k4539c4eb();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.str");
let mut t_4: u32;
let mut t_61: Arc<dyn Fn(Big) -> Arc<String>>;
let mut t_62: Big;
let mut t_63: Arc<String>;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_61 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_8(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_62 = k_std_char_code_b1b749bb(t_4);
t_63 = (&*(t_61))(t_62);
t_3 = __nm_cat(t_3, &*{t_63});
t_5 = (t_5).wrapping_add(1u64);
}
t_64 = __nm_cat(t_0, &*{t_3});
t_65 = k_strata_kernel_debug_str_366768f8_kdaedec75();
return __nm_cat(t_64, &*{t_65});
}

fn k_strata_kernel_debug_str_366768f8_k010f6794__nm_init() -> Arc<String> {
return Arc::new(String::from("\\u{"));
}

pub fn k_strata_kernel_debug_str_366768f8_k010f6794() -> Arc<String> { __nm_konst(9090564915303164300u64, "k_strata_kernel_debug_str_366768f8_k010f6794", k_strata_kernel_debug_str_366768f8_k010f6794__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k26562f61__nm_init() -> Arc<String> {
return Arc::new(String::from("\\0"));
}

pub fn k_strata_kernel_debug_str_366768f8_k26562f61() -> Arc<String> { __nm_konst(7116381297433149757u64, "k_strata_kernel_debug_str_366768f8_k26562f61", k_strata_kernel_debug_str_366768f8_k26562f61__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k27edc633__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_debug_str_366768f8_k27edc633() -> Arc<Vec<Big>> { __nm_konst(5760170673281861703u64, "k_strata_kernel_debug_str_366768f8_k27edc633", k_strata_kernel_debug_str_366768f8_k27edc633__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k31a86d42__nm_init() -> Arc<String> {
return Arc::new(String::from("\\\\"));
}

pub fn k_strata_kernel_debug_str_366768f8_k31a86d42() -> Arc<String> { __nm_konst(16516214244157213810u64, "k_strata_kernel_debug_str_366768f8_k31a86d42", k_strata_kernel_debug_str_366768f8_k31a86d42__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k3660e27d__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_str_366768f8_k3660e27d() -> Arc<String> { __nm_konst(17762290078274626216u64, "k_strata_kernel_debug_str_366768f8_k3660e27d", k_strata_kernel_debug_str_366768f8_k3660e27d__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k4539c4eb__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_str_366768f8_k4539c4eb() -> Arc<String> { __nm_konst(11842949967361669179u64, "k_strata_kernel_debug_str_366768f8_k4539c4eb", k_strata_kernel_debug_str_366768f8_k4539c4eb__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k4ea43665__nm_init() -> Arc<String> {
return Arc::new(String::from("\\r"));
}

pub fn k_strata_kernel_debug_str_366768f8_k4ea43665() -> Arc<String> { __nm_konst(10272679016827026291u64, "k_strata_kernel_debug_str_366768f8_k4ea43665", k_strata_kernel_debug_str_366768f8_k4ea43665__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k8066939b__nm_init() -> Arc<String> {
return Arc::new(String::from("\\n"));
}

pub fn k_strata_kernel_debug_str_366768f8_k8066939b() -> Arc<String> { __nm_konst(12982484661257779421u64, "k_strata_kernel_debug_str_366768f8_k8066939b", k_strata_kernel_debug_str_366768f8_k8066939b__nm_init) }

fn k_strata_kernel_debug_str_366768f8_k829b49b5__nm_init() -> Arc<String> {
return Arc::new(String::from("\\t"));
}

pub fn k_strata_kernel_debug_str_366768f8_k829b49b5() -> Arc<String> { __nm_konst(6923815088493784228u64, "k_strata_kernel_debug_str_366768f8_k829b49b5", k_strata_kernel_debug_str_366768f8_k829b49b5__nm_init) }

fn k_strata_kernel_debug_str_366768f8_kaddba49f__nm_init() -> Arc<String> {
return Arc::new(String::from("\\"));
}

pub fn k_strata_kernel_debug_str_366768f8_kaddba49f() -> Arc<String> { __nm_konst(13371362753086186248u64, "k_strata_kernel_debug_str_366768f8_kaddba49f", k_strata_kernel_debug_str_366768f8_kaddba49f__nm_init) }

fn k_strata_kernel_debug_str_366768f8_kdaedec75__nm_init() -> Arc<String> {
return Arc::new(String::from("\""));
}

pub fn k_strata_kernel_debug_str_366768f8_kdaedec75() -> Arc<String> { __nm_konst(12628867220970727842u64, "k_strata_kernel_debug_str_366768f8_kdaedec75", k_strata_kernel_debug_str_366768f8_kdaedec75__nm_init) }

pub fn k_strata_kernel_debug_str_366768f8_l_31(mut a0: Big) -> Arc<String> {
let mut t_32: Big;
let mut t_33: u8;
let mut r_47: Arc<String>;
let mut slf: Arc<dyn Fn(Big) -> Arc<String>>;
slf = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_31(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_32 = Big::S(16i64);
t_33 = __nm_blt(a0.clone(), t_32);
if (t_33) != 0 {
let mut t_34: Arc<Vec<Big>>;
let mut t_35: Big;
let mut t_36: u8;
let mut r_39: Big;
let mut t_40: Arc<Vec<Big>>;
t_34 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_35 = Big::S(10i64);
t_36 = __nm_blt(a0.clone(), t_35);
if (t_36) != 0 {
let mut t_37: Big;
t_37 = Big::S(48i64);
r_39 = __nm_badd(a0, t_37);
} else {
let mut t_38: Big;
t_38 = Big::S(87i64);
r_39 = __nm_badd(a0, t_38);
}
t_40 = { let mut __t = t_34; let __v = r_39; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
r_47 = k_std_unicode_encode_7dd1ca56(t_40);
} else {
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: Arc<String>;
let mut t_44: Big;
let mut t_45: Big;
let mut t_46: Arc<String>;
t_41 = Big::S(16i64);
if (__nm_beq(t_41.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.str", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_42 = __nm_bediv(a0.clone(), t_41);
t_43 = (&*(slf.clone()))(t_42);
t_44 = Big::S(16i64);
if (__nm_beq(t_44.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.str", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_45 = __nm_bemod(a0, t_44);
t_46 = (&*(slf))(t_45);
r_47 = __nm_cat(t_43, &*{t_46});
}
return r_47;
}

pub fn k_strata_kernel_debug_str_366768f8_l_8(mut a0: Big) -> Arc<String> {
let mut t_9: Big;
let mut t_10: u8;
let mut r_60: Arc<String>;
t_9 = Big::S(0i64);
t_10 = __nm_beq(a0.clone(), t_9);
if (t_10) != 0 {
r_60 = k_strata_kernel_debug_str_366768f8_k26562f61();
} else {
let mut t_11: Big;
let mut t_12: u8;
let mut r_59: Arc<String>;
t_11 = Big::S(9i64);
t_12 = __nm_beq(a0.clone(), t_11);
if (t_12) != 0 {
r_59 = k_strata_kernel_debug_str_366768f8_k829b49b5();
} else {
let mut t_13: Big;
let mut t_14: u8;
let mut r_58: Arc<String>;
t_13 = Big::S(10i64);
t_14 = __nm_beq(a0.clone(), t_13);
if (t_14) != 0 {
r_58 = k_strata_kernel_debug_str_366768f8_k8066939b();
} else {
let mut t_15: Big;
let mut t_16: u8;
let mut r_57: Arc<String>;
t_15 = Big::S(13i64);
t_16 = __nm_beq(a0.clone(), t_15);
if (t_16) != 0 {
r_57 = k_strata_kernel_debug_str_366768f8_k4ea43665();
} else {
let mut t_17: Big;
let mut t_18: u8;
let mut r_56: Arc<String>;
t_17 = Big::S(92i64);
t_18 = __nm_beq(a0.clone(), t_17);
if (t_18) != 0 {
r_56 = k_strata_kernel_debug_str_366768f8_k31a86d42();
} else {
let mut t_19: Big;
let mut t_20: u8;
let mut r_55: Arc<String>;
t_19 = Big::S(34i64);
t_20 = __nm_beq(a0.clone(), t_19);
if (t_20) != 0 {
let mut t_21: Arc<String>;
let mut t_22: Arc<Vec<Big>>;
let mut t_23: Arc<Vec<Big>>;
let mut t_24: Arc<String>;
t_21 = k_strata_kernel_debug_str_366768f8_kaddba49f();
t_22 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_23 = { let mut __t = t_22; let __v = a0; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
t_24 = k_std_unicode_encode_7dd1ca56(t_23);
r_55 = __nm_cat(t_21, &*{t_24});
} else {
let mut t_25: Big;
let mut t_26: u8;
let mut t_27: Big;
let mut t_28: u8;
let mut t_29: u8;
let mut r_54: Arc<String>;
t_25 = Big::S(32i64);
t_26 = __nm_blt(a0.clone(), t_25);
t_27 = Big::S(127i64);
t_28 = __nm_beq(a0.clone(), t_27);
t_29 = ((t_26) | (t_28));
if (t_29) != 0 {
let mut t_30: Arc<String>;
let mut t_48: Arc<dyn Fn(Big) -> Arc<String>>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
t_30 = k_strata_kernel_debug_str_366768f8_k010f6794();
t_48 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_31(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_49 = (&*(t_48))(a0);
t_50 = __nm_cat(t_30, &*{t_49});
t_51 = k_strata_kernel_debug_str_366768f8_k3660e27d();
r_54 = __nm_cat(t_50, &*{t_51});
} else {
let mut t_52: Arc<Vec<Big>>;
let mut t_53: Arc<Vec<Big>>;
t_52 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_53 = { let mut __t = t_52; let __v = a0; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
r_54 = k_std_unicode_encode_7dd1ca56(t_53);
}
r_55 = r_54;
}
r_56 = r_55;
}
r_57 = r_56;
}
r_58 = r_57;
}
r_59 = r_58;
}
r_60 = r_59;
}
return r_60;
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d(mut a0: Tstrata_types_Action) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Action::C0 => {
r_0 = k_strata_kernel_debug_types_Action_c1269c7d_k3a748403();
}
__nm_Tstrata_types_Action::C1 => {
r_0 = k_strata_kernel_debug_types_Action_c1269c7d_k25cd7541();
}
__nm_Tstrata_types_Action::C2 => {
r_0 = k_strata_kernel_debug_types_Action_c1269c7d_k0cd04288();
}
__nm_Tstrata_types_Action::C3 => {
r_0 = k_strata_kernel_debug_types_Action_c1269c7d_k8db666eb();
}
__nm_Tstrata_types_Action::C4 => {
r_0 = k_strata_kernel_debug_types_Action_c1269c7d_kcf0a421f();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_Action_c1269c7d_k0cd04288__nm_init() -> Arc<String> {
return Arc::new(String::from("Update"));
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d_k0cd04288() -> Arc<String> { __nm_konst(5030753986520071835u64, "k_strata_kernel_debug_types_Action_c1269c7d_k0cd04288", k_strata_kernel_debug_types_Action_c1269c7d_k0cd04288__nm_init) }

fn k_strata_kernel_debug_types_Action_c1269c7d_k25cd7541__nm_init() -> Arc<String> {
return Arc::new(String::from("Create"));
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d_k25cd7541() -> Arc<String> { __nm_konst(8525491114567663496u64, "k_strata_kernel_debug_types_Action_c1269c7d_k25cd7541", k_strata_kernel_debug_types_Action_c1269c7d_k25cd7541__nm_init) }

fn k_strata_kernel_debug_types_Action_c1269c7d_k3a748403__nm_init() -> Arc<String> {
return Arc::new(String::from("Read"));
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d_k3a748403() -> Arc<String> { __nm_konst(9501366380522524372u64, "k_strata_kernel_debug_types_Action_c1269c7d_k3a748403", k_strata_kernel_debug_types_Action_c1269c7d_k3a748403__nm_init) }

fn k_strata_kernel_debug_types_Action_c1269c7d_k8db666eb__nm_init() -> Arc<String> {
return Arc::new(String::from("Delete"));
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d_k8db666eb() -> Arc<String> { __nm_konst(6903982498643815049u64, "k_strata_kernel_debug_types_Action_c1269c7d_k8db666eb", k_strata_kernel_debug_types_Action_c1269c7d_k8db666eb__nm_init) }

fn k_strata_kernel_debug_types_Action_c1269c7d_kcf0a421f__nm_init() -> Arc<String> {
return Arc::new(String::from("Manage"));
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d_kcf0a421f() -> Arc<String> { __nm_konst(7140803306173711533u64, "k_strata_kernel_debug_types_Action_c1269c7d_kcf0a421f", k_strata_kernel_debug_types_Action_c1269c7d_kcf0a421f__nm_init) }

pub fn k_strata_kernel_debug_types_AgentPolicy_52f85771(mut a0: Tstrata_types_AgentPolicy) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AgentPolicy::C0 => {
r_0 = k_strata_kernel_debug_types_AgentPolicy_52f85771_k78e65c7b();
}
__nm_Tstrata_types_AgentPolicy::C1 => {
r_0 = k_strata_kernel_debug_types_AgentPolicy_52f85771_kea2e56b1();
}
__nm_Tstrata_types_AgentPolicy::C2 => {
r_0 = k_strata_kernel_debug_types_AgentPolicy_52f85771_kaf638ec7();
}
__nm_Tstrata_types_AgentPolicy::C3 => {
r_0 = k_strata_kernel_debug_types_AgentPolicy_52f85771_k4f3fa1de();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_AgentPolicy_52f85771_k4f3fa1de__nm_init() -> Arc<String> {
return Arc::new(String::from("Deny"));
}

pub fn k_strata_kernel_debug_types_AgentPolicy_52f85771_k4f3fa1de() -> Arc<String> { __nm_konst(2818482189166646057u64, "k_strata_kernel_debug_types_AgentPolicy_52f85771_k4f3fa1de", k_strata_kernel_debug_types_AgentPolicy_52f85771_k4f3fa1de__nm_init) }

fn k_strata_kernel_debug_types_AgentPolicy_52f85771_k78e65c7b__nm_init() -> Arc<String> {
return Arc::new(String::from("Direct"));
}

pub fn k_strata_kernel_debug_types_AgentPolicy_52f85771_k78e65c7b() -> Arc<String> { __nm_konst(7265691054535122536u64, "k_strata_kernel_debug_types_AgentPolicy_52f85771_k78e65c7b", k_strata_kernel_debug_types_AgentPolicy_52f85771_k78e65c7b__nm_init) }

fn k_strata_kernel_debug_types_AgentPolicy_52f85771_kaf638ec7__nm_init() -> Arc<String> {
return Arc::new(String::from("Approval"));
}

pub fn k_strata_kernel_debug_types_AgentPolicy_52f85771_kaf638ec7() -> Arc<String> { __nm_konst(9560343559916248848u64, "k_strata_kernel_debug_types_AgentPolicy_52f85771_kaf638ec7", k_strata_kernel_debug_types_AgentPolicy_52f85771_kaf638ec7__nm_init) }

fn k_strata_kernel_debug_types_AgentPolicy_52f85771_kea2e56b1__nm_init() -> Arc<String> {
return Arc::new(String::from("Preview"));
}

pub fn k_strata_kernel_debug_types_AgentPolicy_52f85771_kea2e56b1() -> Arc<String> { __nm_konst(9918573115843675880u64, "k_strata_kernel_debug_types_AgentPolicy_52f85771_kea2e56b1", k_strata_kernel_debug_types_AgentPolicy_52f85771_kea2e56b1__nm_init) }

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13(mut a0: Tstrata_types_AggregateDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<dyn Fn(u32) -> Arc<String>>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<String>>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<String>>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
t_0 = k_strata_kernel_debug_types_AggregateDef_353fba13_kc24618ce();
t_1 = k_strata_kernel_debug_types_AggregateId_6be6374b(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_AggregateDef_353fba13_k82c6096a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_AggregateKind_d120cc03(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_AggregateDef_353fba13_k369eb1b8();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_38f43224_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_AggregateDef_353fba13_k02c19e3f();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_15 = k_strata_kernel_debug_option_38f43224_u(t_14, a0.f_3);
t_16 = __nm_cat(t_13, &*{t_15});
t_17 = k_strata_kernel_debug_types_AggregateDef_353fba13_k91773025();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_20 = k_strata_kernel_debug_option_38f43224_u(t_19, a0.f_4);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_debug_types_AggregateDef_353fba13_k6d026dc4();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = { (Arc::new(move |_a0: u32| -> Arc<String> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<String>>) };
t_25 = k_strata_kernel_debug_option_20a64c27_u(t_24, a0.f_5);
t_26 = __nm_cat(t_23, &*{t_25});
t_27 = k_strata_kernel_debug_types_AggregateDef_353fba13_k221c8973();
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_debug_bool_a84b00b3(a0.f_6);
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = k_strata_kernel_debug_types_AggregateDef_353fba13_k0b95dd51();
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = k_strata_kernel_debug_u32_b59a57a5(a0.f_7);
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = k_strata_kernel_debug_types_AggregateDef_353fba13_kad5eb0b4();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = { (Arc::new(move |_a0: Tstrata_types_TimeBucket| -> Arc<String> { k_strata_kernel_debug_types_TimeBucket_51cc12f1(_a0) }) as Arc<dyn Fn(Tstrata_types_TimeBucket) -> Arc<String>>) };
t_38 = k_strata_kernel_debug_option_248b9a38_u(t_37, a0.f_8);
t_39 = __nm_cat(t_36, &*{t_38});
t_40 = k_strata_kernel_debug_types_AggregateDef_353fba13_k1462c369();
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = { (Arc::new(move |_a0: Tstrata_types_SummaryDecl| -> Arc<String> { k_strata_kernel_debug_types_SummaryDecl_c77b88c6(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<String>>) };
t_43 = k_strata_kernel_debug_option_948d7582_u(t_42, a0.f_9);
t_44 = __nm_cat(t_41, &*{t_43});
t_45 = k_strata_kernel_debug_types_AggregateDef_353fba13_kc695a7a4();
return __nm_cat(t_44, &*{t_45});
}

fn k_strata_kernel_debug_types_AggregateDef_353fba13_k02c19e3f__nm_init() -> Arc<String> {
return Arc::new(String::from(", group_by: "));
}

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13_k02c19e3f() -> Arc<String> { __nm_konst(2780713019719681038u64, "k_strata_kernel_debug_types_AggregateDef_353fba13_k02c19e3f", k_strata_kernel_debug_types_AggregateDef_353fba13_k02c19e3f__nm_init) }

fn k_strata_kernel_debug_types_AggregateDef_353fba13_k0b95dd51__nm_init() -> Arc<String> {
return Arc::new(String::from(", scan_bound: "));
}

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13_k0b95dd51() -> Arc<String> { __nm_konst(10880579504884812250u64, "k_strata_kernel_debug_types_AggregateDef_353fba13_k0b95dd51", k_strata_kernel_debug_types_AggregateDef_353fba13_k0b95dd51__nm_init) }

fn k_strata_kernel_debug_types_AggregateDef_353fba13_k1462c369__nm_init() -> Arc<String> {
return Arc::new(String::from(", maintained: "));
}

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13_k1462c369() -> Arc<String> { __nm_konst(14275082425201695763u64, "k_strata_kernel_debug_types_AggregateDef_353fba13_k1462c369", k_strata_kernel_debug_types_AggregateDef_353fba13_k1462c369__nm_init) }

fn k_strata_kernel_debug_types_AggregateDef_353fba13_k221c8973__nm_init() -> Arc<String> {
return Arc::new(String::from(", descending: "));
}

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13_k221c8973() -> Arc<String> { __nm_konst(10723088598760187452u64, "k_strata_kernel_debug_types_AggregateDef_353fba13_k221c8973", k_strata_kernel_debug_types_AggregateDef_353fba13_k221c8973__nm_init) }

fn k_strata_kernel_debug_types_AggregateDef_353fba13_k369eb1b8__nm_init() -> Arc<String> {
return Arc::new(String::from(", field: "));
}

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13_k369eb1b8() -> Arc<String> { __nm_konst(6527716156414190767u64, "k_strata_kernel_debug_types_AggregateDef_353fba13_k369eb1b8", k_strata_kernel_debug_types_AggregateDef_353fba13_k369eb1b8__nm_init) }

fn k_strata_kernel_debug_types_AggregateDef_353fba13_k6d026dc4__nm_init() -> Arc<String> {
return Arc::new(String::from(", n: "));
}

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13_k6d026dc4() -> Arc<String> { __nm_konst(2244010588344829501u64, "k_strata_kernel_debug_types_AggregateDef_353fba13_k6d026dc4", k_strata_kernel_debug_types_AggregateDef_353fba13_k6d026dc4__nm_init) }

fn k_strata_kernel_debug_types_AggregateDef_353fba13_k82c6096a__nm_init() -> Arc<String> {
return Arc::new(String::from(", kind: "));
}

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13_k82c6096a() -> Arc<String> { __nm_konst(8954942533018237276u64, "k_strata_kernel_debug_types_AggregateDef_353fba13_k82c6096a", k_strata_kernel_debug_types_AggregateDef_353fba13_k82c6096a__nm_init) }

fn k_strata_kernel_debug_types_AggregateDef_353fba13_k91773025__nm_init() -> Arc<String> {
return Arc::new(String::from(", group_by_second: "));
}

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13_k91773025() -> Arc<String> { __nm_konst(16242449513773294876u64, "k_strata_kernel_debug_types_AggregateDef_353fba13_k91773025", k_strata_kernel_debug_types_AggregateDef_353fba13_k91773025__nm_init) }

fn k_strata_kernel_debug_types_AggregateDef_353fba13_kad5eb0b4__nm_init() -> Arc<String> {
return Arc::new(String::from(", bucket: "));
}

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13_kad5eb0b4() -> Arc<String> { __nm_konst(2747763621168541623u64, "k_strata_kernel_debug_types_AggregateDef_353fba13_kad5eb0b4", k_strata_kernel_debug_types_AggregateDef_353fba13_kad5eb0b4__nm_init) }

fn k_strata_kernel_debug_types_AggregateDef_353fba13_kc24618ce__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("AggregateDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13_kc24618ce() -> Arc<String> { __nm_konst(12563085541057152550u64, "k_strata_kernel_debug_types_AggregateDef_353fba13_kc24618ce", k_strata_kernel_debug_types_AggregateDef_353fba13_kc24618ce__nm_init) }

fn k_strata_kernel_debug_types_AggregateDef_353fba13_kc695a7a4__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_AggregateDef_353fba13_kc695a7a4() -> Arc<String> { __nm_konst(10624618435895708303u64, "k_strata_kernel_debug_types_AggregateDef_353fba13_kc695a7a4", k_strata_kernel_debug_types_AggregateDef_353fba13_kc695a7a4__nm_init) }

pub fn k_strata_kernel_debug_types_AggregateId_6be6374b(mut a0: Tstrata_types_AggregateId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_AggregateId_6be6374b_k707dc805();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_AggregateId_6be6374b_k4b9f14a5();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_AggregateId_6be6374b_k4b9f14a5__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_AggregateId_6be6374b_k4b9f14a5() -> Arc<String> { __nm_konst(1725576650134273686u64, "k_strata_kernel_debug_types_AggregateId_6be6374b_k4b9f14a5", k_strata_kernel_debug_types_AggregateId_6be6374b_k4b9f14a5__nm_init) }

fn k_strata_kernel_debug_types_AggregateId_6be6374b_k707dc805__nm_init() -> Arc<String> {
return Arc::new(String::from("AggregateId("));
}

pub fn k_strata_kernel_debug_types_AggregateId_6be6374b_k707dc805() -> Arc<String> { __nm_konst(6518371200911932943u64, "k_strata_kernel_debug_types_AggregateId_6be6374b_k707dc805", k_strata_kernel_debug_types_AggregateId_6be6374b_k707dc805__nm_init) }

pub fn k_strata_kernel_debug_types_AggregateKind_d120cc03(mut a0: Tstrata_types_AggregateKind) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C0 => {
r_0 = k_strata_kernel_debug_types_AggregateKind_d120cc03_kd1727e48();
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_0 = k_strata_kernel_debug_types_AggregateKind_d120cc03_ka2f77578();
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_0 = k_strata_kernel_debug_types_AggregateKind_d120cc03_k0a9f7de2();
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_0 = k_strata_kernel_debug_types_AggregateKind_d120cc03_k46743097();
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_0 = k_strata_kernel_debug_types_AggregateKind_d120cc03_kdc06e06b();
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_0 = k_strata_kernel_debug_types_AggregateKind_d120cc03_k7f7a4059();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_AggregateKind_d120cc03_k0a9f7de2__nm_init() -> Arc<String> {
return Arc::new(String::from("Average"));
}

pub fn k_strata_kernel_debug_types_AggregateKind_d120cc03_k0a9f7de2() -> Arc<String> { __nm_konst(10883330994392543835u64, "k_strata_kernel_debug_types_AggregateKind_d120cc03_k0a9f7de2", k_strata_kernel_debug_types_AggregateKind_d120cc03_k0a9f7de2__nm_init) }

fn k_strata_kernel_debug_types_AggregateKind_d120cc03_k46743097__nm_init() -> Arc<String> {
return Arc::new(String::from("Minimum"));
}

pub fn k_strata_kernel_debug_types_AggregateKind_d120cc03_k46743097() -> Arc<String> { __nm_konst(9167829089546713141u64, "k_strata_kernel_debug_types_AggregateKind_d120cc03_k46743097", k_strata_kernel_debug_types_AggregateKind_d120cc03_k46743097__nm_init) }

fn k_strata_kernel_debug_types_AggregateKind_d120cc03_k7f7a4059__nm_init() -> Arc<String> {
return Arc::new(String::from("Top"));
}

pub fn k_strata_kernel_debug_types_AggregateKind_d120cc03_k7f7a4059() -> Arc<String> { __nm_konst(4933316521289662111u64, "k_strata_kernel_debug_types_AggregateKind_d120cc03_k7f7a4059", k_strata_kernel_debug_types_AggregateKind_d120cc03_k7f7a4059__nm_init) }

fn k_strata_kernel_debug_types_AggregateKind_d120cc03_ka2f77578__nm_init() -> Arc<String> {
return Arc::new(String::from("Sum"));
}

pub fn k_strata_kernel_debug_types_AggregateKind_d120cc03_ka2f77578() -> Arc<String> { __nm_konst(10204135218426255317u64, "k_strata_kernel_debug_types_AggregateKind_d120cc03_ka2f77578", k_strata_kernel_debug_types_AggregateKind_d120cc03_ka2f77578__nm_init) }

fn k_strata_kernel_debug_types_AggregateKind_d120cc03_kd1727e48__nm_init() -> Arc<String> {
return Arc::new(String::from("Count"));
}

pub fn k_strata_kernel_debug_types_AggregateKind_d120cc03_kd1727e48() -> Arc<String> { __nm_konst(7271225414069553824u64, "k_strata_kernel_debug_types_AggregateKind_d120cc03_kd1727e48", k_strata_kernel_debug_types_AggregateKind_d120cc03_kd1727e48__nm_init) }

fn k_strata_kernel_debug_types_AggregateKind_d120cc03_kdc06e06b__nm_init() -> Arc<String> {
return Arc::new(String::from("Maximum"));
}

pub fn k_strata_kernel_debug_types_AggregateKind_d120cc03_kdc06e06b() -> Arc<String> { __nm_konst(7379215849632001326u64, "k_strata_kernel_debug_types_AggregateKind_d120cc03_kdc06e06b", k_strata_kernel_debug_types_AggregateKind_d120cc03_kdc06e06b__nm_init) }

pub fn k_strata_kernel_debug_types_ArithOp_64a306ef(mut a0: Tstrata_types_ArithOp) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
r_0 = k_strata_kernel_debug_types_ArithOp_64a306ef_kf7528419();
}
__nm_Tstrata_types_ArithOp::C1 => {
r_0 = k_strata_kernel_debug_types_ArithOp_64a306ef_k6537bc1a();
}
__nm_Tstrata_types_ArithOp::C2 => {
r_0 = k_strata_kernel_debug_types_ArithOp_64a306ef_k28374b2f();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_ArithOp_64a306ef_k28374b2f__nm_init() -> Arc<String> {
return Arc::new(String::from("Mul"));
}

pub fn k_strata_kernel_debug_types_ArithOp_64a306ef_k28374b2f() -> Arc<String> { __nm_konst(2171098763893894520u64, "k_strata_kernel_debug_types_ArithOp_64a306ef_k28374b2f", k_strata_kernel_debug_types_ArithOp_64a306ef_k28374b2f__nm_init) }

fn k_strata_kernel_debug_types_ArithOp_64a306ef_k6537bc1a__nm_init() -> Arc<String> {
return Arc::new(String::from("Sub"));
}

pub fn k_strata_kernel_debug_types_ArithOp_64a306ef_k6537bc1a() -> Arc<String> { __nm_konst(17348343495072920368u64, "k_strata_kernel_debug_types_ArithOp_64a306ef_k6537bc1a", k_strata_kernel_debug_types_ArithOp_64a306ef_k6537bc1a__nm_init) }

fn k_strata_kernel_debug_types_ArithOp_64a306ef_kf7528419__nm_init() -> Arc<String> {
return Arc::new(String::from("Add"));
}

pub fn k_strata_kernel_debug_types_ArithOp_64a306ef_kf7528419() -> Arc<String> { __nm_konst(15943789663037057313u64, "k_strata_kernel_debug_types_ArithOp_64a306ef_kf7528419", k_strata_kernel_debug_types_ArithOp_64a306ef_kf7528419__nm_init) }

pub fn k_strata_kernel_debug_types_CmpOp_6ec3df7b(mut a0: Tstrata_types_CmpOp) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = k_strata_kernel_debug_types_CmpOp_6ec3df7b_ke6ad361a();
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = k_strata_kernel_debug_types_CmpOp_6ec3df7b_kc0d8cfe5();
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = k_strata_kernel_debug_types_CmpOp_6ec3df7b_kd5815535();
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = k_strata_kernel_debug_types_CmpOp_6ec3df7b_k2cf44b81();
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = k_strata_kernel_debug_types_CmpOp_6ec3df7b_k11dc9138();
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = k_strata_kernel_debug_types_CmpOp_6ec3df7b_k8151b451();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_CmpOp_6ec3df7b_k11dc9138__nm_init() -> Arc<String> {
return Arc::new(String::from("Gt"));
}

pub fn k_strata_kernel_debug_types_CmpOp_6ec3df7b_k11dc9138() -> Arc<String> { __nm_konst(7637815235920493739u64, "k_strata_kernel_debug_types_CmpOp_6ec3df7b_k11dc9138", k_strata_kernel_debug_types_CmpOp_6ec3df7b_k11dc9138__nm_init) }

fn k_strata_kernel_debug_types_CmpOp_6ec3df7b_k2cf44b81__nm_init() -> Arc<String> {
return Arc::new(String::from("Le"));
}

pub fn k_strata_kernel_debug_types_CmpOp_6ec3df7b_k2cf44b81() -> Arc<String> { __nm_konst(1420673672659862316u64, "k_strata_kernel_debug_types_CmpOp_6ec3df7b_k2cf44b81", k_strata_kernel_debug_types_CmpOp_6ec3df7b_k2cf44b81__nm_init) }

fn k_strata_kernel_debug_types_CmpOp_6ec3df7b_k8151b451__nm_init() -> Arc<String> {
return Arc::new(String::from("Ge"));
}

pub fn k_strata_kernel_debug_types_CmpOp_6ec3df7b_k8151b451() -> Arc<String> { __nm_konst(11893306545581004128u64, "k_strata_kernel_debug_types_CmpOp_6ec3df7b_k8151b451", k_strata_kernel_debug_types_CmpOp_6ec3df7b_k8151b451__nm_init) }

fn k_strata_kernel_debug_types_CmpOp_6ec3df7b_kc0d8cfe5__nm_init() -> Arc<String> {
return Arc::new(String::from("Ne"));
}

pub fn k_strata_kernel_debug_types_CmpOp_6ec3df7b_kc0d8cfe5() -> Arc<String> { __nm_konst(11046229528762053804u64, "k_strata_kernel_debug_types_CmpOp_6ec3df7b_kc0d8cfe5", k_strata_kernel_debug_types_CmpOp_6ec3df7b_kc0d8cfe5__nm_init) }

fn k_strata_kernel_debug_types_CmpOp_6ec3df7b_kd5815535__nm_init() -> Arc<String> {
return Arc::new(String::from("Lt"));
}

pub fn k_strata_kernel_debug_types_CmpOp_6ec3df7b_kd5815535() -> Arc<String> { __nm_konst(12216098472512032926u64, "k_strata_kernel_debug_types_CmpOp_6ec3df7b_kd5815535", k_strata_kernel_debug_types_CmpOp_6ec3df7b_kd5815535__nm_init) }

fn k_strata_kernel_debug_types_CmpOp_6ec3df7b_ke6ad361a__nm_init() -> Arc<String> {
return Arc::new(String::from("Eq"));
}

pub fn k_strata_kernel_debug_types_CmpOp_6ec3df7b_ke6ad361a() -> Arc<String> { __nm_konst(8736312915872648392u64, "k_strata_kernel_debug_types_CmpOp_6ec3df7b_ke6ad361a", k_strata_kernel_debug_types_CmpOp_6ec3df7b_ke6ad361a__nm_init) }

pub fn k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5(mut a0: Tstrata_types_ConstraintDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_0 = k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k8c392984();
t_1 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k1e7e86e3();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_Expr_8b7b0c49(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k4a1a0aa5();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_kab0233a6();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k1e7e86e3__nm_init() -> Arc<String> {
return Arc::new(String::from(", expr: "));
}

pub fn k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k1e7e86e3() -> Arc<String> { __nm_konst(14491741093288459454u64, "k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k1e7e86e3", k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k1e7e86e3__nm_init) }

fn k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k4a1a0aa5__nm_init() -> Arc<String> {
return Arc::new(String::from(", message: "));
}

pub fn k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k4a1a0aa5() -> Arc<String> { __nm_konst(5013339754952521835u64, "k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k4a1a0aa5", k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k4a1a0aa5__nm_init) }

fn k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k8c392984__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ConstraintDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k8c392984() -> Arc<String> { __nm_konst(1686296687520150746u64, "k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k8c392984", k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_k8c392984__nm_init) }

fn k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_kab0233a6__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_kab0233a6() -> Arc<String> { __nm_konst(13817064169370934378u64, "k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_kab0233a6", k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5_kab0233a6__nm_init) }

pub fn k_strata_kernel_debug_types_ConstraintId_c5fe2f13(mut a0: Tstrata_types_ConstraintId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13_k0c01e722();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13_k956ea865();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_ConstraintId_c5fe2f13_k0c01e722__nm_init() -> Arc<String> {
return Arc::new(String::from("ConstraintId("));
}

pub fn k_strata_kernel_debug_types_ConstraintId_c5fe2f13_k0c01e722() -> Arc<String> { __nm_konst(18196689753659140250u64, "k_strata_kernel_debug_types_ConstraintId_c5fe2f13_k0c01e722", k_strata_kernel_debug_types_ConstraintId_c5fe2f13_k0c01e722__nm_init) }

fn k_strata_kernel_debug_types_ConstraintId_c5fe2f13_k956ea865__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_ConstraintId_c5fe2f13_k956ea865() -> Arc<String> { __nm_konst(15313511489931839328u64, "k_strata_kernel_debug_types_ConstraintId_c5fe2f13_k956ea865", k_strata_kernel_debug_types_ConstraintId_c5fe2f13_k956ea865__nm_init) }

pub fn k_strata_kernel_debug_types_DataSubject_4d093631(mut a0: Tstrata_types_DataSubject) -> Arc<String> {
let mut r_5: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_5 = k_strata_kernel_debug_types_DataSubject_4d093631_k03d36eaa();
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
let mut v_0: Tstrata_types_FieldId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_DataSubject_4d093631_kdbc1438b();
t_2 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_DataSubject_4d093631_keb210060();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_types_DataSubject_4d093631_k03d36eaa__nm_init() -> Arc<String> {
return Arc::new(String::from("Creator"));
}

pub fn k_strata_kernel_debug_types_DataSubject_4d093631_k03d36eaa() -> Arc<String> { __nm_konst(3533644442692166642u64, "k_strata_kernel_debug_types_DataSubject_4d093631_k03d36eaa", k_strata_kernel_debug_types_DataSubject_4d093631_k03d36eaa__nm_init) }

fn k_strata_kernel_debug_types_DataSubject_4d093631_kdbc1438b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Field { ")), &*{Arc::new(String::from("field: "))});
}

pub fn k_strata_kernel_debug_types_DataSubject_4d093631_kdbc1438b() -> Arc<String> { __nm_konst(11036106275067925857u64, "k_strata_kernel_debug_types_DataSubject_4d093631_kdbc1438b", k_strata_kernel_debug_types_DataSubject_4d093631_kdbc1438b__nm_init) }

fn k_strata_kernel_debug_types_DataSubject_4d093631_keb210060__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_DataSubject_4d093631_keb210060() -> Arc<String> { __nm_konst(14790937727228780371u64, "k_strata_kernel_debug_types_DataSubject_4d093631_keb210060", k_strata_kernel_debug_types_DataSubject_4d093631_keb210060__nm_init) }

pub fn k_strata_kernel_debug_types_DurationUnit_5e5b9053(mut a0: Tstrata_types_DurationUnit) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
r_0 = k_strata_kernel_debug_types_DurationUnit_5e5b9053_kfb1bf258();
}
__nm_Tstrata_types_DurationUnit::C1 => {
r_0 = k_strata_kernel_debug_types_DurationUnit_5e5b9053_kafe36b96();
}
__nm_Tstrata_types_DurationUnit::C2 => {
r_0 = k_strata_kernel_debug_types_DurationUnit_5e5b9053_k04f0f7d3();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_DurationUnit_5e5b9053_k04f0f7d3__nm_init() -> Arc<String> {
return Arc::new(String::from("Minutes"));
}

pub fn k_strata_kernel_debug_types_DurationUnit_5e5b9053_k04f0f7d3() -> Arc<String> { __nm_konst(9055641170573444539u64, "k_strata_kernel_debug_types_DurationUnit_5e5b9053_k04f0f7d3", k_strata_kernel_debug_types_DurationUnit_5e5b9053_k04f0f7d3__nm_init) }

fn k_strata_kernel_debug_types_DurationUnit_5e5b9053_kafe36b96__nm_init() -> Arc<String> {
return Arc::new(String::from("Hours"));
}

pub fn k_strata_kernel_debug_types_DurationUnit_5e5b9053_kafe36b96() -> Arc<String> { __nm_konst(14264331236827220216u64, "k_strata_kernel_debug_types_DurationUnit_5e5b9053_kafe36b96", k_strata_kernel_debug_types_DurationUnit_5e5b9053_kafe36b96__nm_init) }

fn k_strata_kernel_debug_types_DurationUnit_5e5b9053_kfb1bf258__nm_init() -> Arc<String> {
return Arc::new(String::from("Days"));
}

pub fn k_strata_kernel_debug_types_DurationUnit_5e5b9053_kfb1bf258() -> Arc<String> { __nm_konst(18035277276253274229u64, "k_strata_kernel_debug_types_DurationUnit_5e5b9053_kfb1bf258", k_strata_kernel_debug_types_DurationUnit_5e5b9053_kfb1bf258__nm_init) }

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d(mut a0: Tstrata_types_EntityKind) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EntityKind::C0 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_kd4b3a40f();
}
__nm_Tstrata_types_EntityKind::C1 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_k988929ff();
}
__nm_Tstrata_types_EntityKind::C2 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_ka0623460();
}
__nm_Tstrata_types_EntityKind::C3 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_k735e993c();
}
__nm_Tstrata_types_EntityKind::C4 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_kb040b2f4();
}
__nm_Tstrata_types_EntityKind::C5 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_k1adaf41d();
}
__nm_Tstrata_types_EntityKind::C6 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_k1857e4bf();
}
__nm_Tstrata_types_EntityKind::C7 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_k7b2f1f07();
}
__nm_Tstrata_types_EntityKind::C8 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_k764e99e4();
}
__nm_Tstrata_types_EntityKind::C9 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_kdf7a8de7();
}
__nm_Tstrata_types_EntityKind::C10 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_kc091b3e3();
}
__nm_Tstrata_types_EntityKind::C11 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_k7b25b158();
}
__nm_Tstrata_types_EntityKind::C12 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_kad88275a();
}
__nm_Tstrata_types_EntityKind::C13 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_kb05397fe();
}
__nm_Tstrata_types_EntityKind::C14 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_k3ba451a7();
}
__nm_Tstrata_types_EntityKind::C15 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_kfbb30778();
}
__nm_Tstrata_types_EntityKind::C16 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_kee2f35dc();
}
__nm_Tstrata_types_EntityKind::C17 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_k32d2a3f3();
}
__nm_Tstrata_types_EntityKind::C18 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_kbc174605();
}
__nm_Tstrata_types_EntityKind::C19 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_k75fae6a2();
}
__nm_Tstrata_types_EntityKind::C20 => {
r_0 = k_strata_kernel_debug_types_EntityKind_f389e27d_k46942eb2();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_EntityKind_f389e27d_k1857e4bf__nm_init() -> Arc<String> {
return Arc::new(String::from("View"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_k1857e4bf() -> Arc<String> { __nm_konst(17191057439061494838u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_k1857e4bf", k_strata_kernel_debug_types_EntityKind_f389e27d_k1857e4bf__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_k1adaf41d__nm_init() -> Arc<String> {
return Arc::new(String::from("Query"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_k1adaf41d() -> Arc<String> { __nm_konst(2880180532160093297u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_k1adaf41d", k_strata_kernel_debug_types_EntityKind_f389e27d_k1adaf41d__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_k32d2a3f3__nm_init() -> Arc<String> {
return Arc::new(String::from("Operation"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_k32d2a3f3() -> Arc<String> { __nm_konst(17993780316287936476u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_k32d2a3f3", k_strata_kernel_debug_types_EntityKind_f389e27d_k32d2a3f3__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_k3ba451a7__nm_init() -> Arc<String> {
return Arc::new(String::from("Token"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_k3ba451a7() -> Arc<String> { __nm_konst(11106363592994902479u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_k3ba451a7", k_strata_kernel_debug_types_EntityKind_f389e27d_k3ba451a7__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_k46942eb2__nm_init() -> Arc<String> {
return Arc::new(String::from("Separation"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_k46942eb2() -> Arc<String> { __nm_konst(16087388113127820699u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_k46942eb2", k_strata_kernel_debug_types_EntityKind_f389e27d_k46942eb2__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_k735e993c__nm_init() -> Arc<String> {
return Arc::new(String::from("Policy"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_k735e993c() -> Arc<String> { __nm_konst(289219499312617510u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_k735e993c", k_strata_kernel_debug_types_EntityKind_f389e27d_k735e993c__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_k75fae6a2__nm_init() -> Arc<String> {
return Arc::new(String::from("HoldRule"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_k75fae6a2() -> Arc<String> { __nm_konst(611727388839163220u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_k75fae6a2", k_strata_kernel_debug_types_EntityKind_f389e27d_k75fae6a2__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_k764e99e4__nm_init() -> Arc<String> {
return Arc::new(String::from("Setting"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_k764e99e4() -> Arc<String> { __nm_konst(4852413339508774503u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_k764e99e4", k_strata_kernel_debug_types_EntityKind_f389e27d_k764e99e4__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_k7b25b158__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerLimit"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_k7b25b158() -> Arc<String> { __nm_konst(9548307133345726264u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_k7b25b158", k_strata_kernel_debug_types_EntityKind_f389e27d_k7b25b158__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_k7b2f1f07__nm_init() -> Arc<String> {
return Arc::new(String::from("Segment"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_k7b2f1f07() -> Arc<String> { __nm_konst(11506347102369293864u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_k7b2f1f07", k_strata_kernel_debug_types_EntityKind_f389e27d_k7b2f1f07__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_k988929ff__nm_init() -> Arc<String> {
return Arc::new(String::from("Role"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_k988929ff() -> Arc<String> { __nm_konst(18429712845157106376u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_k988929ff", k_strata_kernel_debug_types_EntityKind_f389e27d_k988929ff__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_ka0623460__nm_init() -> Arc<String> {
return Arc::new(String::from("Capability"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_ka0623460() -> Arc<String> { __nm_konst(8102864225871387674u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_ka0623460", k_strata_kernel_debug_types_EntityKind_f389e27d_ka0623460__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_kad88275a__nm_init() -> Arc<String> {
return Arc::new(String::from("MailTemplate"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_kad88275a() -> Arc<String> { __nm_konst(6629028774503634136u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_kad88275a", k_strata_kernel_debug_types_EntityKind_f389e27d_kad88275a__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_kb040b2f4__nm_init() -> Arc<String> {
return Arc::new(String::from("Workflow"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_kb040b2f4() -> Arc<String> { __nm_konst(5168351046071254939u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_kb040b2f4", k_strata_kernel_debug_types_EntityKind_f389e27d_kb040b2f4__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_kb05397fe__nm_init() -> Arc<String> {
return Arc::new(String::from("NoticeTemplate"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_kb05397fe() -> Arc<String> { __nm_konst(9776948714617102023u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_kb05397fe", k_strata_kernel_debug_types_EntityKind_f389e27d_kb05397fe__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_kbc174605__nm_init() -> Arc<String> {
return Arc::new(String::from("UiElement"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_kbc174605() -> Arc<String> { __nm_konst(2535910660652120338u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_kbc174605", k_strata_kernel_debug_types_EntityKind_f389e27d_kbc174605__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_kc091b3e3__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerPool"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_kc091b3e3() -> Arc<String> { __nm_konst(6194541034941898376u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_kc091b3e3", k_strata_kernel_debug_types_EntityKind_f389e27d_kc091b3e3__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_kd4b3a40f__nm_init() -> Arc<String> {
return Arc::new(String::from("Object"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_kd4b3a40f() -> Arc<String> { __nm_konst(7479114953638769992u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_kd4b3a40f", k_strata_kernel_debug_types_EntityKind_f389e27d_kd4b3a40f__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_kdf7a8de7__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerUnit"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_kdf7a8de7() -> Arc<String> { __nm_konst(5005633106029945104u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_kdf7a8de7", k_strata_kernel_debug_types_EntityKind_f389e27d_kdf7a8de7__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_kee2f35dc__nm_init() -> Arc<String> {
return Arc::new(String::from("Automation"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_kee2f35dc() -> Arc<String> { __nm_konst(17064969886478890471u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_kee2f35dc", k_strata_kernel_debug_types_EntityKind_f389e27d_kee2f35dc__nm_init) }

fn k_strata_kernel_debug_types_EntityKind_f389e27d_kfbb30778__nm_init() -> Arc<String> {
return Arc::new(String::from("Trigger"));
}

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d_kfbb30778() -> Arc<String> { __nm_konst(14996499953173568582u64, "k_strata_kernel_debug_types_EntityKind_f389e27d_kfbb30778", k_strata_kernel_debug_types_EntityKind_f389e27d_kfbb30778__nm_init) }

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8(mut a0: Tstrata_types_ErrorKind) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ErrorKind::C0 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k7d35e066();
}
__nm_Tstrata_types_ErrorKind::C1 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kb1893f40();
}
__nm_Tstrata_types_ErrorKind::C2 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kb0860b59();
}
__nm_Tstrata_types_ErrorKind::C3 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k3c49ed20();
}
__nm_Tstrata_types_ErrorKind::C4 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kb9e32425();
}
__nm_Tstrata_types_ErrorKind::C5 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k21c97dc7();
}
__nm_Tstrata_types_ErrorKind::C6 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kc7a7526b();
}
__nm_Tstrata_types_ErrorKind::C7 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kfb6c51fd();
}
__nm_Tstrata_types_ErrorKind::C8 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k71f8f9ed();
}
__nm_Tstrata_types_ErrorKind::C9 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k56cb7268();
}
__nm_Tstrata_types_ErrorKind::C10 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k082635a2();
}
__nm_Tstrata_types_ErrorKind::C11 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k2b0680d5();
}
__nm_Tstrata_types_ErrorKind::C12 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kcf2a2bce();
}
__nm_Tstrata_types_ErrorKind::C13 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k5661f85a();
}
__nm_Tstrata_types_ErrorKind::C14 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kf768b6c4();
}
__nm_Tstrata_types_ErrorKind::C15 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kd78451dd();
}
__nm_Tstrata_types_ErrorKind::C16 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_ka3b7e16f();
}
__nm_Tstrata_types_ErrorKind::C17 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k26c74f61();
}
__nm_Tstrata_types_ErrorKind::C18 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k7e88212a();
}
__nm_Tstrata_types_ErrorKind::C19 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kd189e4c7();
}
__nm_Tstrata_types_ErrorKind::C20 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k673519f4();
}
__nm_Tstrata_types_ErrorKind::C21 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k72b5697f();
}
__nm_Tstrata_types_ErrorKind::C22 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k8beecc56();
}
__nm_Tstrata_types_ErrorKind::C23 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_ke3245941();
}
__nm_Tstrata_types_ErrorKind::C24 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kb4331731();
}
__nm_Tstrata_types_ErrorKind::C25 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k288f8cde();
}
__nm_Tstrata_types_ErrorKind::C26 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k37417cf1();
}
__nm_Tstrata_types_ErrorKind::C27 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k38e1d2f4();
}
__nm_Tstrata_types_ErrorKind::C28 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_ke18ef72d();
}
__nm_Tstrata_types_ErrorKind::C29 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k990e74c0();
}
__nm_Tstrata_types_ErrorKind::C30 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kf90a6af8();
}
__nm_Tstrata_types_ErrorKind::C31 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k9c4e8cbe();
}
__nm_Tstrata_types_ErrorKind::C32 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k34024a02();
}
__nm_Tstrata_types_ErrorKind::C33 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k49ba310f();
}
__nm_Tstrata_types_ErrorKind::C34 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k78de4d68();
}
__nm_Tstrata_types_ErrorKind::C35 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_k21df2c23();
}
__nm_Tstrata_types_ErrorKind::C36 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kbb073b20();
}
__nm_Tstrata_types_ErrorKind::C37 => {
r_0 = k_strata_kernel_debug_types_ErrorKind_76831db8_kd7e4da37();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k082635a2__nm_init() -> Arc<String> {
return Arc::new(String::from("MissingRequired"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k082635a2() -> Arc<String> { __nm_konst(3111580534389160380u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k082635a2", k_strata_kernel_debug_types_ErrorKind_76831db8_k082635a2__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k21c97dc7__nm_init() -> Arc<String> {
return Arc::new(String::from("UnknownField"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k21c97dc7() -> Arc<String> { __nm_konst(956378831067249410u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k21c97dc7", k_strata_kernel_debug_types_ErrorKind_76831db8_k21c97dc7__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k21df2c23__nm_init() -> Arc<String> {
return Arc::new(String::from("AgentDenied"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k21df2c23() -> Arc<String> { __nm_konst(1451896125719209666u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k21df2c23", k_strata_kernel_debug_types_ErrorKind_76831db8_k21df2c23__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k26c74f61__nm_init() -> Arc<String> {
return Arc::new(String::from("SchemaConflict"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k26c74f61() -> Arc<String> { __nm_konst(18328288168061606179u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k26c74f61", k_strata_kernel_debug_types_ErrorKind_76831db8_k26c74f61__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k288f8cde__nm_init() -> Arc<String> {
return Arc::new(String::from("SelfAction"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k288f8cde() -> Arc<String> { __nm_konst(8576705365515052169u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k288f8cde", k_strata_kernel_debug_types_ErrorKind_76831db8_k288f8cde__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k2b0680d5__nm_init() -> Arc<String> {
return Arc::new(String::from("ConstraintViolated"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k2b0680d5() -> Arc<String> { __nm_konst(7793362650982014492u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k2b0680d5", k_strata_kernel_debug_types_ErrorKind_76831db8_k2b0680d5__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k34024a02__nm_init() -> Arc<String> {
return Arc::new(String::from("HoldExpired"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k34024a02() -> Arc<String> { __nm_konst(4002803692426425394u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k34024a02", k_strata_kernel_debug_types_ErrorKind_76831db8_k34024a02__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k37417cf1__nm_init() -> Arc<String> {
return Arc::new(String::from("LastOwner"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k37417cf1() -> Arc<String> { __nm_konst(5606541648291801374u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k37417cf1", k_strata_kernel_debug_types_ErrorKind_76831db8_k37417cf1__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k38e1d2f4__nm_init() -> Arc<String> {
return Arc::new(String::from("ConflictingRoles"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k38e1d2f4() -> Arc<String> { __nm_konst(9840600830003734672u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k38e1d2f4", k_strata_kernel_debug_types_ErrorKind_76831db8_k38e1d2f4__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k3c49ed20__nm_init() -> Arc<String> {
return Arc::new(String::from("Unauthorized"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k3c49ed20() -> Arc<String> { __nm_konst(3803629267466351749u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k3c49ed20", k_strata_kernel_debug_types_ErrorKind_76831db8_k3c49ed20__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k49ba310f__nm_init() -> Arc<String> {
return Arc::new(String::from("StaleHold"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k49ba310f() -> Arc<String> { __nm_konst(6084568454515710450u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k49ba310f", k_strata_kernel_debug_types_ErrorKind_76831db8_k49ba310f__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k5661f85a__nm_init() -> Arc<String> {
return Arc::new(String::from("DanglingReference"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k5661f85a() -> Arc<String> { __nm_konst(11175726505715161345u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k5661f85a", k_strata_kernel_debug_types_ErrorKind_76831db8_k5661f85a__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k56cb7268__nm_init() -> Arc<String> {
return Arc::new(String::from("TypeMismatch"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k56cb7268() -> Arc<String> { __nm_konst(17003799484286149243u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k56cb7268", k_strata_kernel_debug_types_ErrorKind_76831db8_k56cb7268__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k673519f4__nm_init() -> Arc<String> {
return Arc::new(String::from("InsufficientState"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k673519f4() -> Arc<String> { __nm_konst(2982018919393120247u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k673519f4", k_strata_kernel_debug_types_ErrorKind_76831db8_k673519f4__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k71f8f9ed__nm_init() -> Arc<String> {
return Arc::new(String::from("UnknownQuery"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k71f8f9ed() -> Arc<String> { __nm_konst(6240402277545214867u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k71f8f9ed", k_strata_kernel_debug_types_ErrorKind_76831db8_k71f8f9ed__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k72b5697f__nm_init() -> Arc<String> {
return Arc::new(String::from("Evaluation"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k72b5697f() -> Arc<String> { __nm_konst(14130464434350011161u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k72b5697f", k_strata_kernel_debug_types_ErrorKind_76831db8_k72b5697f__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k78de4d68__nm_init() -> Arc<String> {
return Arc::new(String::from("AgentCeilingDenies"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k78de4d68() -> Arc<String> { __nm_konst(15442175476308757092u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k78de4d68", k_strata_kernel_debug_types_ErrorKind_76831db8_k78de4d68__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k7d35e066__nm_init() -> Arc<String> {
return Arc::new(String::from("TenantMismatch"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k7d35e066() -> Arc<String> { __nm_konst(4868620022199821724u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k7d35e066", k_strata_kernel_debug_types_ErrorKind_76831db8_k7d35e066__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k7e88212a__nm_init() -> Arc<String> {
return Arc::new(String::from("InvalidSchema"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k7e88212a() -> Arc<String> { __nm_konst(10025006213248509016u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k7e88212a", k_strata_kernel_debug_types_ErrorKind_76831db8_k7e88212a__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k8beecc56__nm_init() -> Arc<String> {
return Arc::new(String::from("InvalidIntent"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k8beecc56() -> Arc<String> { __nm_konst(11259502189892521041u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k8beecc56", k_strata_kernel_debug_types_ErrorKind_76831db8_k8beecc56__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k990e74c0__nm_init() -> Arc<String> {
return Arc::new(String::from("ViewReadOnly"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k990e74c0() -> Arc<String> { __nm_konst(6175270811885110468u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k990e74c0", k_strata_kernel_debug_types_ErrorKind_76831db8_k990e74c0__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_k9c4e8cbe__nm_init() -> Arc<String> {
return Arc::new(String::from("ApproverPermission"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_k9c4e8cbe() -> Arc<String> { __nm_konst(9850731066585051447u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_k9c4e8cbe", k_strata_kernel_debug_types_ErrorKind_76831db8_k9c4e8cbe__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_ka3b7e16f__nm_init() -> Arc<String> {
return Arc::new(String::from("VersionConflict"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_ka3b7e16f() -> Arc<String> { __nm_konst(10532406720012548346u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_ka3b7e16f", k_strata_kernel_debug_types_ErrorKind_76831db8_ka3b7e16f__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kb0860b59__nm_init() -> Arc<String> {
return Arc::new(String::from("TenantNotFound"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kb0860b59() -> Arc<String> { __nm_konst(1664372292343365951u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kb0860b59", k_strata_kernel_debug_types_ErrorKind_76831db8_kb0860b59__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kb1893f40__nm_init() -> Arc<String> {
return Arc::new(String::from("TenantExists"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kb1893f40() -> Arc<String> { __nm_konst(10555137323190575581u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kb1893f40", k_strata_kernel_debug_types_ErrorKind_76831db8_kb1893f40__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kb4331731__nm_init() -> Arc<String> {
return Arc::new(String::from("IdempotencyMismatch"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kb4331731() -> Arc<String> { __nm_konst(13400257859365951826u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kb4331731", k_strata_kernel_debug_types_ErrorKind_76831db8_kb4331731__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kb9e32425__nm_init() -> Arc<String> {
return Arc::new(String::from("UnknownObject"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kb9e32425() -> Arc<String> { __nm_konst(6084484305102360143u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kb9e32425", k_strata_kernel_debug_types_ErrorKind_76831db8_kb9e32425__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kbb073b20__nm_init() -> Arc<String> {
return Arc::new(String::from("AgentAdminPower"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kbb073b20() -> Arc<String> { __nm_konst(2001162281962628207u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kbb073b20", k_strata_kernel_debug_types_ErrorKind_76831db8_kbb073b20__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kc7a7526b__nm_init() -> Arc<String> {
return Arc::new(String::from("UnknownRecord"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kc7a7526b() -> Arc<String> { __nm_konst(10291252159354076982u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kc7a7526b", k_strata_kernel_debug_types_ErrorKind_76831db8_kc7a7526b__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kcf2a2bce__nm_init() -> Arc<String> {
return Arc::new(String::from("UniqueViolated"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kcf2a2bce() -> Arc<String> { __nm_konst(1106602267264149338u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kcf2a2bce", k_strata_kernel_debug_types_ErrorKind_76831db8_kcf2a2bce__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kd189e4c7__nm_init() -> Arc<String> {
return Arc::new(String::from("MigrationRejected"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kd189e4c7() -> Arc<String> { __nm_konst(3833223595654097498u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kd189e4c7", k_strata_kernel_debug_types_ErrorKind_76831db8_kd189e4c7__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kd78451dd__nm_init() -> Arc<String> {
return Arc::new(String::from("WorkflowViolation"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kd78451dd() -> Arc<String> { __nm_konst(15118098937508173518u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kd78451dd", k_strata_kernel_debug_types_ErrorKind_76831db8_kd78451dd__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kd7e4da37__nm_init() -> Arc<String> {
return Arc::new(String::from("AppendOnly"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kd7e4da37() -> Arc<String> { __nm_konst(1154204542225812955u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kd7e4da37", k_strata_kernel_debug_types_ErrorKind_76831db8_kd7e4da37__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_ke18ef72d__nm_init() -> Arc<String> {
return Arc::new(String::from("ScopeUnknownField"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_ke18ef72d() -> Arc<String> { __nm_konst(12461109707505334502u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_ke18ef72d", k_strata_kernel_debug_types_ErrorKind_76831db8_ke18ef72d__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_ke3245941__nm_init() -> Arc<String> {
return Arc::new(String::from("LimitExceeded"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_ke3245941() -> Arc<String> { __nm_konst(1369817277360932121u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_ke3245941", k_strata_kernel_debug_types_ErrorKind_76831db8_ke3245941__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kf768b6c4__nm_init() -> Arc<String> {
return Arc::new(String::from("StillReferenced"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kf768b6c4() -> Arc<String> { __nm_konst(4997083584679888843u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kf768b6c4", k_strata_kernel_debug_types_ErrorKind_76831db8_kf768b6c4__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kf90a6af8__nm_init() -> Arc<String> {
return Arc::new(String::from("AudienceNotPermitted"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kf90a6af8() -> Arc<String> { __nm_konst(636043995880188310u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kf90a6af8", k_strata_kernel_debug_types_ErrorKind_76831db8_kf90a6af8__nm_init) }

fn k_strata_kernel_debug_types_ErrorKind_76831db8_kfb6c51fd__nm_init() -> Arc<String> {
return Arc::new(String::from("UnknownRole"));
}

pub fn k_strata_kernel_debug_types_ErrorKind_76831db8_kfb6c51fd() -> Arc<String> { __nm_konst(8697794834912254462u64, "k_strata_kernel_debug_types_ErrorKind_76831db8_kfb6c51fd", k_strata_kernel_debug_types_ErrorKind_76831db8_kfb6c51fd__nm_init) }

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49(mut a0: Tstrata_types_Expr) -> Arc<String> {
let mut r_217: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
v_0 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o5(v_0);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_5: Tstrata_types_Scope;
let mut v_6: Arc<String>;
v_5 = __f0;
v_6 = __f1;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o6(v_5, v_6);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_15: Tstrata_types_Scope;
let mut v_16: Arc<String>;
let mut v_17: Arc<String>;
v_15 = __f0;
v_16 = __f1;
v_17 = __f2;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o0(v_15, v_16, v_17);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_30: Arc<String>;
v_30 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o7(v_30);
}
__nm_Tstrata_types_Expr::C4 => {
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_k4cc4ed3c();
}
__nm_Tstrata_types_Expr::C5 => {
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_k60b46355();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_35: Tstrata_types_RoleId;
v_35 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o8(v_35);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_40: Tstrata_types_Expr;
v_40 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o9(v_40);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_45: Arc<Vec<Tstrata_types_Expr>>;
v_45 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o10(v_45);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_51: Arc<Vec<Tstrata_types_Expr>>;
v_51 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o11(v_51);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_57: Tstrata_types_CmpOp;
let mut v_58: Tstrata_types_Expr;
let mut v_59: Tstrata_types_Expr;
v_57 = __f0;
v_58 = __f1;
v_59 = __f2;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o1(v_57, v_58, v_59);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_72: Tstrata_types_Expr;
let mut v_73: Tstrata_types_Expr;
v_72 = __f0;
v_73 = __f1;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o12(v_72, v_73);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_82: Tstrata_types_Expr;
v_82 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o13(v_82);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_87: Tstrata_types_Expr;
v_87 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o14(v_87);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_92: Tstrata_types_Expr;
v_92 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o15(v_92);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_97: Tstrata_types_Expr;
let mut v_98: Tstrata_types_Expr;
v_97 = __f0;
v_98 = __f1;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o16(v_97, v_98);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_107: Tstrata_types_Expr;
let mut v_108: Tstrata_types_Expr;
v_107 = __f0;
v_108 = __f1;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o17(v_107, v_108);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_117: Tstrata_types_Expr;
v_117 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o18(v_117);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_122: Tstrata_types_Expr;
v_122 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o19(v_122);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_127: Tstrata_types_Expr;
v_127 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o20(v_127);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_132: Tstrata_types_Expr;
let mut v_133: Tstrata_types_Expr;
let mut v_134: Tstrata_types_Expr;
let mut v_135: Tstrata_types_Expr;
v_132 = __f0;
v_133 = __f1;
v_134 = __f2;
v_135 = __f3;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o2(v_132, v_133, v_134, v_135);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_152: Tstrata_types_Expr;
let mut v_153: Tstrata_types_Expr;
let mut v_154: Tstrata_types_Expr;
v_152 = __f0;
v_153 = __f1;
v_154 = __f2;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o3(v_152, v_153, v_154);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_167: Tstrata_types_ArithOp;
let mut v_168: Tstrata_types_Expr;
let mut v_169: Tstrata_types_Expr;
v_167 = __f0;
v_168 = __f1;
v_169 = __f2;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o4(v_167, v_168, v_169);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_182: Tstrata_types_Expr;
let mut v_183: Tstrata_types_Expr;
v_182 = __f0;
v_183 = __f1;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o21(v_182, v_183);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_192: Tstrata_types_DurationUnit;
let mut v_193: Tstrata_types_Expr;
v_192 = __f0;
v_193 = __f1;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o22(v_192, v_193);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_202: Tstrata_types_Expr;
let mut v_203: Tstrata_types_Expr;
v_202 = __f0;
v_203 = __f1;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o23(v_202, v_203);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_212: Tstrata_types_Expr;
v_212 = __f0;
r_217 = k_strata_kernel_debug_types_Expr_8b7b0c49_o24(v_212);
}
_ => {
__nm_trap();
}
}
}
return r_217;
}

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k0bcc0058__nm_init() -> Arc<String> {
return Arc::new(String::from("Concat("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k0bcc0058() -> Arc<String> { __nm_konst(11246732224448507199u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k0bcc0058", k_strata_kernel_debug_types_Expr_8b7b0c49_k0bcc0058__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181() -> Arc<String> { __nm_konst(13053741671929991390u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181", k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k2a4a8c18__nm_init() -> Arc<String> {
return Arc::new(String::from("Not("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k2a4a8c18() -> Arc<String> { __nm_konst(14208102839922678891u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k2a4a8c18", k_strata_kernel_debug_types_Expr_8b7b0c49_k2a4a8c18__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k36f1eea9__nm_init() -> Arc<String> {
return Arc::new(String::from("In("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k36f1eea9() -> Arc<String> { __nm_konst(16365495128699605631u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k36f1eea9", k_strata_kernel_debug_types_Expr_8b7b0c49_k36f1eea9__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k3d222b1b__nm_init() -> Arc<String> {
return Arc::new(String::from("StartsWith("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k3d222b1b() -> Arc<String> { __nm_konst(17607338762118088069u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k3d222b1b", k_strata_kernel_debug_types_Expr_8b7b0c49_k3d222b1b__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k4cc4ed3c__nm_init() -> Arc<String> {
return Arc::new(String::from("Now"));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k4cc4ed3c() -> Arc<String> { __nm_konst(16498399567174787061u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k4cc4ed3c", k_strata_kernel_debug_types_Expr_8b7b0c49_k4cc4ed3c__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k4fc46a75__nm_init() -> Arc<String> {
return Arc::new(String::from("Or("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k4fc46a75() -> Arc<String> { __nm_konst(3556218202003681732u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k4fc46a75", k_strata_kernel_debug_types_Expr_8b7b0c49_k4fc46a75__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k520e3408__nm_init() -> Arc<String> {
return Arc::new(String::from("IsNull("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k520e3408() -> Arc<String> { __nm_konst(5975982660025892494u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k520e3408", k_strata_kernel_debug_types_Expr_8b7b0c49_k520e3408__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k58e31c70__nm_init() -> Arc<String> {
return Arc::new(String::from("IsEmoji("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k58e31c70() -> Arc<String> { __nm_konst(14114775823186185524u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k58e31c70", k_strata_kernel_debug_types_Expr_8b7b0c49_k58e31c70__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k60b46355__nm_init() -> Arc<String> {
return Arc::new(String::from("Principal"));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k60b46355() -> Arc<String> { __nm_konst(7222569412791200201u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k60b46355", k_strata_kernel_debug_types_Expr_8b7b0c49_k60b46355__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k6d8f66bb__nm_init() -> Arc<String> {
return Arc::new(String::from("Duration("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k6d8f66bb() -> Arc<String> { __nm_konst(6465324303833620059u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k6d8f66bb", k_strata_kernel_debug_types_Expr_8b7b0c49_k6d8f66bb__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k6fda189f__nm_init() -> Arc<String> {
return Arc::new(String::from("Len("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k6fda189f() -> Arc<String> { __nm_konst(14764164557813854619u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k6fda189f", k_strata_kernel_debug_types_Expr_8b7b0c49_k6fda189f__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k78208ae7__nm_init() -> Arc<String> {
return Arc::new(String::from("Lit("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k78208ae7() -> Arc<String> { __nm_konst(17198761826254834620u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k78208ae7", k_strata_kernel_debug_types_Expr_8b7b0c49_k78208ae7__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k7c66e0b2__nm_init() -> Arc<String> {
return Arc::new(String::from("If("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k7c66e0b2() -> Arc<String> { __nm_konst(2844174794760976968u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k7c66e0b2", k_strata_kernel_debug_types_Expr_8b7b0c49_k7c66e0b2__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k8a30f04b__nm_init() -> Arc<String> {
return Arc::new(String::from("HasRole("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k8a30f04b() -> Arc<String> { __nm_konst(7079690574221714931u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k8a30f04b", k_strata_kernel_debug_types_Expr_8b7b0c49_k8a30f04b__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_k8c837300__nm_init() -> Arc<String> {
return Arc::new(String::from("Arith("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_k8c837300() -> Arc<String> { __nm_konst(7240491384051812915u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_k8c837300", k_strata_kernel_debug_types_Expr_8b7b0c49_k8c837300__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_ka3115764__nm_init() -> Arc<String> {
return Arc::new(String::from("Through("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_ka3115764() -> Arc<String> { __nm_konst(4975479401758959694u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_ka3115764", k_strata_kernel_debug_types_Expr_8b7b0c49_ka3115764__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b() -> Arc<String> { __nm_konst(1853756655530269488u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b", k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_ka6500907__nm_init() -> Arc<String> {
return Arc::new(String::from("IsSlug("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_ka6500907() -> Arc<String> { __nm_konst(12073012519539621866u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_ka6500907", k_strata_kernel_debug_types_Expr_8b7b0c49_ka6500907__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_kb1a48a9a__nm_init() -> Arc<String> {
return Arc::new(String::from("AncestorOf("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_kb1a48a9a() -> Arc<String> { __nm_konst(2353843808483382499u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_kb1a48a9a", k_strata_kernel_debug_types_Expr_8b7b0c49_kb1a48a9a__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_kb73861bf__nm_init() -> Arc<String> {
return Arc::new(String::from("And("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_kb73861bf() -> Arc<String> { __nm_konst(5382519427980513235u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_kb73861bf", k_strata_kernel_debug_types_Expr_8b7b0c49_kb73861bf__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_kca824e70__nm_init() -> Arc<String> {
return Arc::new(String::from("Graphemes("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_kca824e70() -> Arc<String> { __nm_konst(3065883256118321960u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_kca824e70", k_strata_kernel_debug_types_Expr_8b7b0c49_kca824e70__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_kcc77a0c2__nm_init() -> Arc<String> {
return Arc::new(String::from("Param("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_kcc77a0c2() -> Arc<String> { __nm_konst(7653015309895274395u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_kcc77a0c2", k_strata_kernel_debug_types_Expr_8b7b0c49_kcc77a0c2__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_kd218f538__nm_init() -> Arc<String> {
return Arc::new(String::from("Var("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_kd218f538() -> Arc<String> { __nm_konst(13922281359863956927u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_kd218f538", k_strata_kernel_debug_types_Expr_8b7b0c49_kd218f538__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_kde135bfb__nm_init() -> Arc<String> {
return Arc::new(String::from("Cmp("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_kde135bfb() -> Arc<String> { __nm_konst(7906249098214032452u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_kde135bfb", k_strata_kernel_debug_types_Expr_8b7b0c49_kde135bfb__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_ke16d7a3c__nm_init() -> Arc<String> {
return Arc::new(String::from("MsBetween("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_ke16d7a3c() -> Arc<String> { __nm_konst(10987203752322170015u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_ke16d7a3c", k_strata_kernel_debug_types_Expr_8b7b0c49_ke16d7a3c__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_keda0115b__nm_init() -> Arc<String> {
return Arc::new(String::from("Contains("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_keda0115b() -> Arc<String> { __nm_konst(14885222849493381817u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_keda0115b", k_strata_kernel_debug_types_Expr_8b7b0c49_keda0115b__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_kee5de44f__nm_init() -> Arc<String> {
return Arc::new(String::from("Text("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_kee5de44f() -> Arc<String> { __nm_konst(6112605696924198802u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_kee5de44f", k_strata_kernel_debug_types_Expr_8b7b0c49_kee5de44f__nm_init) }

fn k_strata_kernel_debug_types_Expr_8b7b0c49_kfb2c8293__nm_init() -> Arc<String> {
return Arc::new(String::from("Lower("));
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_kfb2c8293() -> Arc<String> { __nm_konst(9834644741619873347u64, "k_strata_kernel_debug_types_Expr_8b7b0c49_kfb2c8293", k_strata_kernel_debug_types_Expr_8b7b0c49_kfb2c8293__nm_init) }

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o0(mut v_15: Tstrata_types_Scope, mut v_16: Arc<String>, mut v_17: Arc<String>) -> Arc<String> {
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut r_217: Arc<String>;
t_18 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka3115764();
t_19 = k_strata_kernel_debug_types_Scope_973fbf08(v_15);
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = k_strata_kernel_debug_str_366768f8(v_16);
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = k_strata_kernel_debug_str_366768f8(v_17);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_28, &*{t_29});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o1(mut v_57: Tstrata_types_CmpOp, mut v_58: Tstrata_types_Expr, mut v_59: Tstrata_types_Expr) -> Arc<String> {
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
let mut r_217: Arc<String>;
t_60 = k_strata_kernel_debug_types_Expr_8b7b0c49_kde135bfb();
t_61 = k_strata_kernel_debug_types_CmpOp_6ec3df7b(v_57);
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_58);
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_59);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_70, &*{t_71});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o10(mut v_45: Arc<Vec<Tstrata_types_Expr>>) -> Arc<String> {
let mut t_46: Arc<String>;
let mut t_47: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut r_217: Arc<String>;
t_46 = k_strata_kernel_debug_types_Expr_8b7b0c49_kb73861bf();
t_47 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_48 = k_strata_kernel_debug_array_4d3acff7_u(t_47, v_45);
t_49 = __nm_cat(t_46, &*{t_48});
t_50 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_49, &*{t_50});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o11(mut v_51: Arc<Vec<Tstrata_types_Expr>>) -> Arc<String> {
let mut t_52: Arc<String>;
let mut t_53: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut r_217: Arc<String>;
t_52 = k_strata_kernel_debug_types_Expr_8b7b0c49_k4fc46a75();
t_53 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_54 = k_strata_kernel_debug_array_4d3acff7_u(t_53, v_51);
t_55 = __nm_cat(t_52, &*{t_54});
t_56 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_55, &*{t_56});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o12(mut v_72: Tstrata_types_Expr, mut v_73: Tstrata_types_Expr) -> Arc<String> {
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut r_217: Arc<String>;
t_74 = k_strata_kernel_debug_types_Expr_8b7b0c49_k36f1eea9();
t_75 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_72);
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_73);
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_80, &*{t_81});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o13(mut v_82: Tstrata_types_Expr) -> Arc<String> {
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut r_217: Arc<String>;
t_83 = k_strata_kernel_debug_types_Expr_8b7b0c49_k520e3408();
t_84 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_82);
t_85 = __nm_cat(t_83, &*{t_84});
t_86 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_85, &*{t_86});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o14(mut v_87: Tstrata_types_Expr) -> Arc<String> {
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut r_217: Arc<String>;
t_88 = k_strata_kernel_debug_types_Expr_8b7b0c49_k6fda189f();
t_89 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_87);
t_90 = __nm_cat(t_88, &*{t_89});
t_91 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_90, &*{t_91});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o15(mut v_92: Tstrata_types_Expr) -> Arc<String> {
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut r_217: Arc<String>;
t_93 = k_strata_kernel_debug_types_Expr_8b7b0c49_kfb2c8293();
t_94 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_92);
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_95, &*{t_96});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o16(mut v_97: Tstrata_types_Expr, mut v_98: Tstrata_types_Expr) -> Arc<String> {
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut r_217: Arc<String>;
t_99 = k_strata_kernel_debug_types_Expr_8b7b0c49_keda0115b();
t_100 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_97);
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_103 = __nm_cat(t_101, &*{t_102});
t_104 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_98);
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_105, &*{t_106});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o17(mut v_107: Tstrata_types_Expr, mut v_108: Tstrata_types_Expr) -> Arc<String> {
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut r_217: Arc<String>;
t_109 = k_strata_kernel_debug_types_Expr_8b7b0c49_k3d222b1b();
t_110 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_107);
t_111 = __nm_cat(t_109, &*{t_110});
t_112 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_113 = __nm_cat(t_111, &*{t_112});
t_114 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_108);
t_115 = __nm_cat(t_113, &*{t_114});
t_116 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_115, &*{t_116});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o18(mut v_117: Tstrata_types_Expr) -> Arc<String> {
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut r_217: Arc<String>;
t_118 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka6500907();
t_119 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_117);
t_120 = __nm_cat(t_118, &*{t_119});
t_121 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_120, &*{t_121});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o19(mut v_122: Tstrata_types_Expr) -> Arc<String> {
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut r_217: Arc<String>;
t_123 = k_strata_kernel_debug_types_Expr_8b7b0c49_kca824e70();
t_124 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_122);
t_125 = __nm_cat(t_123, &*{t_124});
t_126 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_125, &*{t_126});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o2(mut v_132: Tstrata_types_Expr, mut v_133: Tstrata_types_Expr, mut v_134: Tstrata_types_Expr, mut v_135: Tstrata_types_Expr) -> Arc<String> {
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut r_217: Arc<String>;
t_136 = k_strata_kernel_debug_types_Expr_8b7b0c49_kb1a48a9a();
t_137 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_132);
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_140 = __nm_cat(t_138, &*{t_139});
t_141 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_133);
t_142 = __nm_cat(t_140, &*{t_141});
t_143 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_134);
t_146 = __nm_cat(t_144, &*{t_145});
t_147 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_148 = __nm_cat(t_146, &*{t_147});
t_149 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_135);
t_150 = __nm_cat(t_148, &*{t_149});
t_151 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_150, &*{t_151});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o20(mut v_127: Tstrata_types_Expr) -> Arc<String> {
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut r_217: Arc<String>;
t_128 = k_strata_kernel_debug_types_Expr_8b7b0c49_k58e31c70();
t_129 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_127);
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_130, &*{t_131});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o21(mut v_182: Tstrata_types_Expr, mut v_183: Tstrata_types_Expr) -> Arc<String> {
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Arc<String>;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Arc<String>;
let mut t_190: Arc<String>;
let mut t_191: Arc<String>;
let mut r_217: Arc<String>;
t_184 = k_strata_kernel_debug_types_Expr_8b7b0c49_ke16d7a3c();
t_185 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_182);
t_186 = __nm_cat(t_184, &*{t_185});
t_187 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_188 = __nm_cat(t_186, &*{t_187});
t_189 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_183);
t_190 = __nm_cat(t_188, &*{t_189});
t_191 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_190, &*{t_191});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o22(mut v_192: Tstrata_types_DurationUnit, mut v_193: Tstrata_types_Expr) -> Arc<String> {
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
let mut t_196: Arc<String>;
let mut t_197: Arc<String>;
let mut t_198: Arc<String>;
let mut t_199: Arc<String>;
let mut t_200: Arc<String>;
let mut t_201: Arc<String>;
let mut r_217: Arc<String>;
t_194 = k_strata_kernel_debug_types_Expr_8b7b0c49_k6d8f66bb();
t_195 = k_strata_kernel_debug_types_DurationUnit_5e5b9053(v_192);
t_196 = __nm_cat(t_194, &*{t_195});
t_197 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_198 = __nm_cat(t_196, &*{t_197});
t_199 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_193);
t_200 = __nm_cat(t_198, &*{t_199});
t_201 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_200, &*{t_201});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o23(mut v_202: Tstrata_types_Expr, mut v_203: Tstrata_types_Expr) -> Arc<String> {
let mut t_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Arc<String>;
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut r_217: Arc<String>;
t_204 = k_strata_kernel_debug_types_Expr_8b7b0c49_k0bcc0058();
t_205 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_202);
t_206 = __nm_cat(t_204, &*{t_205});
t_207 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_208 = __nm_cat(t_206, &*{t_207});
t_209 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_203);
t_210 = __nm_cat(t_208, &*{t_209});
t_211 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_210, &*{t_211});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o24(mut v_212: Tstrata_types_Expr) -> Arc<String> {
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
let mut t_215: Arc<String>;
let mut t_216: Arc<String>;
let mut r_217: Arc<String>;
t_213 = k_strata_kernel_debug_types_Expr_8b7b0c49_kee5de44f();
t_214 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_212);
t_215 = __nm_cat(t_213, &*{t_214});
t_216 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_215, &*{t_216});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o3(mut v_152: Tstrata_types_Expr, mut v_153: Tstrata_types_Expr, mut v_154: Tstrata_types_Expr) -> Arc<String> {
let mut t_155: Arc<String>;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut r_217: Arc<String>;
t_155 = k_strata_kernel_debug_types_Expr_8b7b0c49_k7c66e0b2();
t_156 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_152);
t_157 = __nm_cat(t_155, &*{t_156});
t_158 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_159 = __nm_cat(t_157, &*{t_158});
t_160 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_153);
t_161 = __nm_cat(t_159, &*{t_160});
t_162 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_163 = __nm_cat(t_161, &*{t_162});
t_164 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_154);
t_165 = __nm_cat(t_163, &*{t_164});
t_166 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_165, &*{t_166});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o4(mut v_167: Tstrata_types_ArithOp, mut v_168: Tstrata_types_Expr, mut v_169: Tstrata_types_Expr) -> Arc<String> {
let mut t_170: Arc<String>;
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Arc<String>;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Arc<String>;
let mut r_217: Arc<String>;
t_170 = k_strata_kernel_debug_types_Expr_8b7b0c49_k8c837300();
t_171 = k_strata_kernel_debug_types_ArithOp_64a306ef(v_167);
t_172 = __nm_cat(t_170, &*{t_171});
t_173 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_174 = __nm_cat(t_172, &*{t_173});
t_175 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_168);
t_176 = __nm_cat(t_174, &*{t_175});
t_177 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_178 = __nm_cat(t_176, &*{t_177});
t_179 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_169);
t_180 = __nm_cat(t_178, &*{t_179});
t_181 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_180, &*{t_181});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o5(mut v_0: Tstrata_types_Value) -> Arc<String> {
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut r_217: Arc<String>;
t_1 = k_strata_kernel_debug_types_Expr_8b7b0c49_k78208ae7();
t_2 = k_strata_kernel_debug_types_Value_e585e563(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_3, &*{t_4});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o6(mut v_5: Tstrata_types_Scope, mut v_6: Arc<String>) -> Arc<String> {
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut r_217: Arc<String>;
t_7 = k_strata_kernel_debug_types_Expr_8b7b0c49_kd218f538();
t_8 = k_strata_kernel_debug_types_Scope_973fbf08(v_5);
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_debug_types_Expr_8b7b0c49_ka5090c4b();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_debug_str_366768f8(v_6);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_13, &*{t_14});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o7(mut v_30: Arc<String>) -> Arc<String> {
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut r_217: Arc<String>;
t_31 = k_strata_kernel_debug_types_Expr_8b7b0c49_kcc77a0c2();
t_32 = k_strata_kernel_debug_str_366768f8(v_30);
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_33, &*{t_34});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o8(mut v_35: Tstrata_types_RoleId) -> Arc<String> {
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut r_217: Arc<String>;
t_36 = k_strata_kernel_debug_types_Expr_8b7b0c49_k8a30f04b();
t_37 = k_strata_kernel_debug_types_RoleId_b47b78db(v_35);
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_38, &*{t_39});
return r_217;
}

pub fn k_strata_kernel_debug_types_Expr_8b7b0c49_o9(mut v_40: Tstrata_types_Expr) -> Arc<String> {
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut r_217: Arc<String>;
t_41 = k_strata_kernel_debug_types_Expr_8b7b0c49_k2a4a8c18();
t_42 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_40);
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_kernel_debug_types_Expr_8b7b0c49_k1c882181();
r_217 = __nm_cat(t_43, &*{t_44});
return r_217;
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6(mut a0: Tstrata_types_FieldDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<String>>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<String>>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
t_0 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k7958bf3e();
t_1 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k99033cfc();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k4f4b9cd9();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_FieldType_1c54dfc2(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k21916203();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_bool_a84b00b3(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k8b1dee3f();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_debug_bool_a84b00b3(a0.f_4);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6_ke303bd06();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_22 = k_strata_kernel_debug_option_1f5f57a2_u(t_21, a0.f_5);
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kc4d4a95b();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_27 = k_strata_kernel_debug_option_1f5f57a2_u(t_26, a0.f_6);
t_28 = __nm_cat(t_25, &*{t_27});
t_29 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k9b5ef17f();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = { (Arc::new(move |_a0: Tstrata_types_PersonalDeclaration| -> Arc<String> { k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53(_a0) }) as Arc<dyn Fn(Tstrata_types_PersonalDeclaration) -> Arc<String>>) };
t_32 = k_strata_kernel_debug_option_4e17a5b7_u(t_31, a0.f_7);
t_33 = __nm_cat(t_30, &*{t_32});
t_34 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kdf6f1e91();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = { (Arc::new(move |_a0: Tstrata_types_Normalisation| -> Arc<String> { k_strata_kernel_debug_types_Normalisation_8c57acdc(_a0) }) as Arc<dyn Fn(Tstrata_types_Normalisation) -> Arc<String>>) };
t_37 = k_strata_kernel_debug_option_ef8088c7_u(t_36, a0.f_8);
t_38 = __nm_cat(t_35, &*{t_37});
t_39 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k76471591();
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_42 = k_strata_kernel_debug_option_1f5f57a2_u(t_41, a0.f_9);
t_43 = __nm_cat(t_40, &*{t_42});
t_44 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kbfd28943();
return __nm_cat(t_43, &*{t_44});
}

fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k21916203__nm_init() -> Arc<String> {
return Arc::new(String::from(", required: "));
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k21916203() -> Arc<String> { __nm_konst(17776171898599210552u64, "k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k21916203", k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k21916203__nm_init) }

fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k4f4b9cd9__nm_init() -> Arc<String> {
return Arc::new(String::from(", ty: "));
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k4f4b9cd9() -> Arc<String> { __nm_konst(4978156778866671544u64, "k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k4f4b9cd9", k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k4f4b9cd9__nm_init) }

fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k76471591__nm_init() -> Arc<String> {
return Arc::new(String::from(", computed: "));
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k76471591() -> Arc<String> { __nm_konst(13791244828285807123u64, "k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k76471591", k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k76471591__nm_init) }

fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k7958bf3e__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("FieldDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k7958bf3e() -> Arc<String> { __nm_konst(13652470169391351403u64, "k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k7958bf3e", k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k7958bf3e__nm_init) }

fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k8b1dee3f__nm_init() -> Arc<String> {
return Arc::new(String::from(", unique: "));
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k8b1dee3f() -> Arc<String> { __nm_konst(8619083135950299040u64, "k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k8b1dee3f", k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k8b1dee3f__nm_init) }

fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k99033cfc__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k99033cfc() -> Arc<String> { __nm_konst(4148221392467010453u64, "k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k99033cfc", k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k99033cfc__nm_init) }

fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k9b5ef17f__nm_init() -> Arc<String> {
return Arc::new(String::from(", personal: "));
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k9b5ef17f() -> Arc<String> { __nm_konst(16819559862875003595u64, "k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k9b5ef17f", k_strata_kernel_debug_types_FieldDef_b8f6a9b6_k9b5ef17f__nm_init) }

fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kbfd28943__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kbfd28943() -> Arc<String> { __nm_konst(5827634793429420411u64, "k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kbfd28943", k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kbfd28943__nm_init) }

fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kc4d4a95b__nm_init() -> Arc<String> {
return Arc::new(String::from(", read: "));
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kc4d4a95b() -> Arc<String> { __nm_konst(17224426493576415236u64, "k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kc4d4a95b", k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kc4d4a95b__nm_init) }

fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kdf6f1e91__nm_init() -> Arc<String> {
return Arc::new(String::from(", normalise: "));
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kdf6f1e91() -> Arc<String> { __nm_konst(7721610260307947060u64, "k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kdf6f1e91", k_strata_kernel_debug_types_FieldDef_b8f6a9b6_kdf6f1e91__nm_init) }

fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_ke303bd06__nm_init() -> Arc<String> {
return Arc::new(String::from(", default: "));
}

pub fn k_strata_kernel_debug_types_FieldDef_b8f6a9b6_ke303bd06() -> Arc<String> { __nm_konst(12477379826961908460u64, "k_strata_kernel_debug_types_FieldDef_b8f6a9b6_ke303bd06", k_strata_kernel_debug_types_FieldDef_b8f6a9b6_ke303bd06__nm_init) }

pub fn k_strata_kernel_debug_types_FieldId_bc8f5ef1(mut a0: Tstrata_types_FieldId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_FieldId_bc8f5ef1_k087c8964();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_FieldId_bc8f5ef1_kd8d01f30();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_FieldId_bc8f5ef1_k087c8964__nm_init() -> Arc<String> {
return Arc::new(String::from("FieldId("));
}

pub fn k_strata_kernel_debug_types_FieldId_bc8f5ef1_k087c8964() -> Arc<String> { __nm_konst(3205268325403101216u64, "k_strata_kernel_debug_types_FieldId_bc8f5ef1_k087c8964", k_strata_kernel_debug_types_FieldId_bc8f5ef1_k087c8964__nm_init) }

fn k_strata_kernel_debug_types_FieldId_bc8f5ef1_kd8d01f30__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_FieldId_bc8f5ef1_kd8d01f30() -> Arc<String> { __nm_konst(11359558609866557295u64, "k_strata_kernel_debug_types_FieldId_bc8f5ef1_kd8d01f30", k_strata_kernel_debug_types_FieldId_bc8f5ef1_kd8d01f30__nm_init) }

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2(mut a0: Tstrata_types_FieldType) -> Arc<String> {
let mut r_32: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_32 = k_strata_kernel_debug_types_FieldType_1c54dfc2_k1409b1a4();
}
__nm_Tstrata_types_FieldType::C1 => {
r_32 = k_strata_kernel_debug_types_FieldType_1c54dfc2_kd97e5175();
}
__nm_Tstrata_types_FieldType::C2 => {
r_32 = k_strata_kernel_debug_types_FieldType_1c54dfc2_kb959558e();
}
__nm_Tstrata_types_FieldType::C3 => {
r_32 = k_strata_kernel_debug_types_FieldType_1c54dfc2_k70a2c221();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut v_1: Tstrata_types_OnDelete;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_kernel_debug_types_FieldType_1c54dfc2_k7d3459d6();
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_FieldType_1c54dfc2_kcd4f9e14();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_OnDelete_9ab17591(v_1);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_FieldType_1c54dfc2_k6517512f();
r_32 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_10: Tstrata_types_FieldType;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_debug_types_FieldType_1c54dfc2_k48112b35();
t_12 = k_strata_kernel_debug_types_FieldType_1c54dfc2(v_10);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_FieldType_1c54dfc2_kf07160d4();
r_32 = __nm_cat(t_13, &*{t_14});
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
let mut v_15: Arc<Vec<Arc<String>>>;
let mut v_16: u64;
let mut v_17: Arc<Vec<Tstrata_types_RenditionDef>>;
let mut t_18: Arc<String>;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<String>>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
v_15 = __f0;
v_16 = __f1;
v_17 = __f2;
t_18 = k_strata_kernel_debug_types_FieldType_1c54dfc2_k308b8d0c();
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_20 = k_strata_kernel_debug_array_daa2c553_u(t_19, v_15);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_debug_types_FieldType_1c54dfc2_k08f2c0cc();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_u64_e56c4624(v_16);
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = k_strata_kernel_debug_types_FieldType_1c54dfc2_k64dbe7b4();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = { (Arc::new(move |_a0: Tstrata_types_RenditionDef| -> Arc<String> { k_strata_kernel_debug_types_RenditionDef_53f83bde(_a0) }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<String>>) };
t_29 = k_strata_kernel_debug_array_ce32e12b_u(t_28, v_17);
t_30 = __nm_cat(t_27, &*{t_29});
t_31 = k_strata_kernel_debug_types_FieldType_1c54dfc2_k6517512f();
r_32 = __nm_cat(t_30, &*{t_31});
}
__nm_Tstrata_types_FieldType::C7 => {
r_32 = k_strata_kernel_debug_types_FieldType_1c54dfc2_k38cde1b9();
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k08f2c0cc__nm_init() -> Arc<String> {
return Arc::new(String::from(", max_bytes: "));
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k08f2c0cc() -> Arc<String> { __nm_konst(11869713314951441453u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_k08f2c0cc", k_strata_kernel_debug_types_FieldType_1c54dfc2_k08f2c0cc__nm_init) }

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k1409b1a4__nm_init() -> Arc<String> {
return Arc::new(String::from("Str"));
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k1409b1a4() -> Arc<String> { __nm_konst(5383628683601062019u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_k1409b1a4", k_strata_kernel_debug_types_FieldType_1c54dfc2_k1409b1a4__nm_init) }

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k308b8d0c__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("File { ")), &*{Arc::new(String::from("media_types: "))});
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k308b8d0c() -> Arc<String> { __nm_konst(6368323528375648404u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_k308b8d0c", k_strata_kernel_debug_types_FieldType_1c54dfc2_k308b8d0c__nm_init) }

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k38cde1b9__nm_init() -> Arc<String> {
return Arc::new(String::from("Language"));
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k38cde1b9() -> Arc<String> { __nm_konst(2575914259033574136u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_k38cde1b9", k_strata_kernel_debug_types_FieldType_1c54dfc2_k38cde1b9__nm_init) }

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k48112b35__nm_init() -> Arc<String> {
return Arc::new(String::from("List("));
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k48112b35() -> Arc<String> { __nm_konst(5275534405910850510u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_k48112b35", k_strata_kernel_debug_types_FieldType_1c54dfc2_k48112b35__nm_init) }

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k64dbe7b4__nm_init() -> Arc<String> {
return Arc::new(String::from(", renditions: "));
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k64dbe7b4() -> Arc<String> { __nm_konst(351157535908083250u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_k64dbe7b4", k_strata_kernel_debug_types_FieldType_1c54dfc2_k64dbe7b4__nm_init) }

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k6517512f__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k6517512f() -> Arc<String> { __nm_konst(17675622478187578709u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_k6517512f", k_strata_kernel_debug_types_FieldType_1c54dfc2_k6517512f__nm_init) }

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k70a2c221__nm_init() -> Arc<String> {
return Arc::new(String::from("Time"));
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k70a2c221() -> Arc<String> { __nm_konst(8331595454520589976u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_k70a2c221", k_strata_kernel_debug_types_FieldType_1c54dfc2_k70a2c221__nm_init) }

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k7d3459d6__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Ref { ")), &*{Arc::new(String::from("target: "))});
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_k7d3459d6() -> Arc<String> { __nm_konst(5356354950910077478u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_k7d3459d6", k_strata_kernel_debug_types_FieldType_1c54dfc2_k7d3459d6__nm_init) }

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_kb959558e__nm_init() -> Arc<String> {
return Arc::new(String::from("Bool"));
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_kb959558e() -> Arc<String> { __nm_konst(5890740073235024889u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_kb959558e", k_strata_kernel_debug_types_FieldType_1c54dfc2_kb959558e__nm_init) }

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_kcd4f9e14__nm_init() -> Arc<String> {
return Arc::new(String::from(", on_delete: "));
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_kcd4f9e14() -> Arc<String> { __nm_konst(16259222816766011546u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_kcd4f9e14", k_strata_kernel_debug_types_FieldType_1c54dfc2_kcd4f9e14__nm_init) }

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_kd97e5175__nm_init() -> Arc<String> {
return Arc::new(String::from("Int"));
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_kd97e5175() -> Arc<String> { __nm_konst(15457850458243746311u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_kd97e5175", k_strata_kernel_debug_types_FieldType_1c54dfc2_kd97e5175__nm_init) }

fn k_strata_kernel_debug_types_FieldType_1c54dfc2_kf07160d4__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_FieldType_1c54dfc2_kf07160d4() -> Arc<String> { __nm_konst(5754532849571997480u64, "k_strata_kernel_debug_types_FieldType_1c54dfc2_kf07160d4", k_strata_kernel_debug_types_FieldType_1c54dfc2_kf07160d4__nm_init) }

pub fn k_strata_kernel_debug_types_HoldTarget_02a345d1(mut a0: Tstrata_types_HoldTarget) -> Arc<String> {
let mut r_15: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
let mut v_0: Tstrata_types_TenantOperationId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_HoldTarget_02a345d1_kcb91a61f();
t_2 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_HoldTarget_02a345d1_k4904679c();
r_15 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
let mut v_5: Tstrata_types_RoleId;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_HoldTarget_02a345d1_kc787eaf5();
t_7 = k_strata_kernel_debug_types_RoleId_b47b78db(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_HoldTarget_02a345d1_k4904679c();
r_15 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
let mut v_10: Tstrata_types_SettingId;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_debug_types_HoldTarget_02a345d1_kfb72ab9c();
t_12 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_10);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_HoldTarget_02a345d1_k4904679c();
r_15 = __nm_cat(t_13, &*{t_14});
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

fn k_strata_kernel_debug_types_HoldTarget_02a345d1_k4904679c__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_HoldTarget_02a345d1_k4904679c() -> Arc<String> { __nm_konst(16652027551655361774u64, "k_strata_kernel_debug_types_HoldTarget_02a345d1_k4904679c", k_strata_kernel_debug_types_HoldTarget_02a345d1_k4904679c__nm_init) }

fn k_strata_kernel_debug_types_HoldTarget_02a345d1_kc787eaf5__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Role { ")), &*{Arc::new(String::from("role: "))});
}

pub fn k_strata_kernel_debug_types_HoldTarget_02a345d1_kc787eaf5() -> Arc<String> { __nm_konst(18054866448427338025u64, "k_strata_kernel_debug_types_HoldTarget_02a345d1_kc787eaf5", k_strata_kernel_debug_types_HoldTarget_02a345d1_kc787eaf5__nm_init) }

fn k_strata_kernel_debug_types_HoldTarget_02a345d1_kcb91a61f__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Operation { ")), &*{Arc::new(String::from("operation: "))});
}

pub fn k_strata_kernel_debug_types_HoldTarget_02a345d1_kcb91a61f() -> Arc<String> { __nm_konst(18119400490971424013u64, "k_strata_kernel_debug_types_HoldTarget_02a345d1_kcb91a61f", k_strata_kernel_debug_types_HoldTarget_02a345d1_kcb91a61f__nm_init) }

fn k_strata_kernel_debug_types_HoldTarget_02a345d1_kfb72ab9c__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Setting { ")), &*{Arc::new(String::from("setting: "))});
}

pub fn k_strata_kernel_debug_types_HoldTarget_02a345d1_kfb72ab9c() -> Arc<String> { __nm_konst(15044438927943418388u64, "k_strata_kernel_debug_types_HoldTarget_02a345d1_kfb72ab9c", k_strata_kernel_debug_types_HoldTarget_02a345d1_kfb72ab9c__nm_init) }

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95(mut a0: Tstrata_types_IndexBound) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_0 = k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a();
t_1 = k_strata_kernel_debug_types_Value_e585e563(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_IndexBound_fec7ed95_k51aabcdb();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_bool_a84b00b3(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_IndexBound_fec7ed95_kce5a5c33();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("IndexBound { ")), &*{Arc::new(String::from("value: "))});
}

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a() -> Arc<String> { __nm_konst(3781780377596735280u64, "k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a", k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a__nm_init) }

fn k_strata_kernel_debug_types_IndexBound_fec7ed95_k51aabcdb__nm_init() -> Arc<String> {
return Arc::new(String::from(", inclusive: "));
}

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95_k51aabcdb() -> Arc<String> { __nm_konst(12841384880269400002u64, "k_strata_kernel_debug_types_IndexBound_fec7ed95_k51aabcdb", k_strata_kernel_debug_types_IndexBound_fec7ed95_k51aabcdb__nm_init) }

fn k_strata_kernel_debug_types_IndexBound_fec7ed95_kce5a5c33__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95_kce5a5c33() -> Arc<String> { __nm_konst(8649229363636157016u64, "k_strata_kernel_debug_types_IndexBound_fec7ed95_kce5a5c33", k_strata_kernel_debug_types_IndexBound_fec7ed95_kce5a5c33__nm_init) }

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c(mut a0: Tstrata_types_IndexPosition) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_0 = k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d();
t_1 = k_strata_kernel_debug_types_Value_e585e563(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kfe7ead36();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_RecordId_9f6053d9(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kd80e7b5b();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("IndexPosition { ")), &*{Arc::new(String::from("value: "))});
}

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d() -> Arc<String> { __nm_konst(745281528761133983u64, "k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d", k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d__nm_init) }

fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kd80e7b5b__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kd80e7b5b() -> Arc<String> { __nm_konst(8951869632163904700u64, "k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kd80e7b5b", k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kd80e7b5b__nm_init) }

fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kfe7ead36__nm_init() -> Arc<String> {
return Arc::new(String::from(", id: "));
}

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kfe7ead36() -> Arc<String> { __nm_konst(1839505960014402864u64, "k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kfe7ead36", k_strata_kernel_debug_types_IndexPosition_a0d3e96c_kfe7ead36__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(mut a0: Tstrata_types_LedgerAccountId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_k1ae2074b();
t_1 = k_strata_kernel_debug_types_Uuid_92683a93(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_kc51e3e09();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_k1ae2074b__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerAccountId("));
}

pub fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_k1ae2074b() -> Arc<String> { __nm_konst(881117078680873411u64, "k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_k1ae2074b", k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_k1ae2074b__nm_init) }

fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_kc51e3e09__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_kc51e3e09() -> Arc<String> { __nm_konst(10272484092796611813u64, "k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_kc51e3e09", k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f_kc51e3e09__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449(mut a0: Tstrata_types_LedgerNeed) -> Arc<String> {
let mut r_96: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
let mut v_0: Tstrata_types_LedgerAccountId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e();
t_2 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
let mut v_5: Tstrata_types_LedgerAccountId;
let mut v_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_5 = __f0;
v_6 = __f1;
t_7 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef();
t_8 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_5);
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k6947feee();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_debug_str_366768f8(v_6);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_13, &*{t_14});
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
let mut v_15: Tstrata_types_LedgerAccountId;
let mut v_16: Tstd_Option_dc91a3d8;
let mut v_17: u32;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<dyn Fn(u64) -> Arc<String>>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
v_15 = __f0;
v_16 = __f1;
v_17 = __f2;
t_18 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a();
t_19 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_15);
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kd25fd526();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = { (Arc::new(move |_a0: u64| -> Arc<String> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<String>>) };
t_24 = k_strata_kernel_debug_option_c8c442a3_u(t_23, v_16);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_debug_u32_b59a57a5(v_17);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_29, &*{t_30});
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
let mut v_31: Tstrata_types_LedgerUnit;
let mut v_32: Tstrata_types_LedgerScope;
let mut v_33: Tstrata_types_LedgerOrder;
let mut v_34: u32;
let mut v_35: u32;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
v_35 = __f4;
t_36 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea();
t_37 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_31);
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kb3021e20();
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = k_strata_kernel_debug_types_LedgerScope_6878dbfc(v_32);
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k97ab2af8();
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_debug_types_LedgerOrder_9d3f7233(v_33);
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kc13ab28f();
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_debug_u32_b59a57a5(v_34);
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120();
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = k_strata_kernel_debug_u32_b59a57a5(v_35);
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_54, &*{t_55});
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
let mut v_56: Tstrata_types_LedgerUnit;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
v_56 = __f0;
t_57 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4();
t_58 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_56);
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_59, &*{t_60});
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
let mut v_61: Tstrata_types_LedgerPoolName;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
v_61 = __f0;
t_62 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d();
t_63 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_61);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_64, &*{t_65});
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
let mut v_66: Tstrata_types_LedgerOwner;
let mut v_67: Tstrata_types_LedgerUnit;
let mut v_68: Tstrata_types_LedgerScope;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
v_66 = __f0;
v_67 = __f1;
v_68 = __f2;
t_69 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b();
t_70 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5(v_66);
t_71 = __nm_cat(t_69, &*{t_70});
t_72 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kf4ba3245();
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_67);
t_75 = __nm_cat(t_73, &*{t_74});
t_76 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kb3021e20();
t_77 = __nm_cat(t_75, &*{t_76});
t_78 = k_strata_kernel_debug_types_LedgerScope_6878dbfc(v_68);
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_79, &*{t_80});
}
__nm_Tstrata_types_LedgerNeed::C7 => {
r_96 = k_strata_kernel_debug_types_LedgerNeed_f4404449_ka191a56f();
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
let mut v_81: Tstrata_types_LedgerUnit;
let mut v_82: i64;
let mut v_83: u32;
let mut t_84: Arc<String>;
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
v_81 = __f0;
v_82 = __f1;
v_83 = __f2;
t_84 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d();
t_85 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_81);
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k6bcaa308();
t_88 = __nm_cat(t_86, &*{t_87});
t_89 = k_strata_kernel_debug_i64_83d260ae(v_82);
t_90 = __nm_cat(t_88, &*{t_89});
t_91 = k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120();
t_92 = __nm_cat(t_90, &*{t_91});
t_93 = k_strata_kernel_debug_u32_b59a57a5(v_83);
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_94, &*{t_95});
}
_ => {
__nm_trap();
}
}
}
return r_96;
}

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("EntryByKey { ")), &*{Arc::new(String::from("account: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef() -> Arc<String> { __nm_konst(1959866212867849717u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef", k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PoolUsed { ")), &*{Arc::new(String::from("pool: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d() -> Arc<String> { __nm_konst(10665452235755199194u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d", k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UnitUsed { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4() -> Arc<String> { __nm_konst(6064105619042775862u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4", k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395() -> Arc<String> { __nm_konst(14917598955202368105u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395", k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Entries { ")), &*{Arc::new(String::from("account: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a() -> Arc<String> { __nm_konst(2833437123903638997u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a", k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k6947feee__nm_init() -> Arc<String> {
return Arc::new(String::from(", key: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k6947feee() -> Arc<String> { __nm_konst(11457533567821617234u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k6947feee", k_strata_kernel_debug_types_LedgerNeed_f4404449_k6947feee__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k6bcaa308__nm_init() -> Arc<String> {
return Arc::new(String::from(", cutoff: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k6bcaa308() -> Arc<String> { __nm_konst(16222639188822802885u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k6bcaa308", k_strata_kernel_debug_types_LedgerNeed_f4404449_k6bcaa308__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Limit { ")), &*{Arc::new(String::from("owner: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b() -> Arc<String> { __nm_konst(17226364549866452694u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b", k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k97ab2af8__nm_init() -> Arc<String> {
return Arc::new(String::from(", order: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k97ab2af8() -> Arc<String> { __nm_konst(13171792824550675987u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k97ab2af8", k_strata_kernel_debug_types_LedgerNeed_f4404449_k97ab2af8__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Expiring { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d() -> Arc<String> { __nm_konst(14153094134004181376u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d", k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_ka191a56f__nm_init() -> Arc<String> {
return Arc::new(String::from("Limits"));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_ka191a56f() -> Arc<String> { __nm_konst(1963492639068228262u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_ka191a56f", k_strata_kernel_debug_types_LedgerNeed_f4404449_ka191a56f__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kb3021e20__nm_init() -> Arc<String> {
return Arc::new(String::from(", scope: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kb3021e20() -> Arc<String> { __nm_konst(15461144198073893548u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_kb3021e20", k_strata_kernel_debug_types_LedgerNeed_f4404449_kb3021e20__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Account { ")), &*{Arc::new(String::from("account: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e() -> Arc<String> { __nm_konst(9953226326386441543u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e", k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc13ab28f__nm_init() -> Arc<String> {
return Arc::new(String::from(", offset: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc13ab28f() -> Arc<String> { __nm_konst(4644868476761728177u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_kc13ab28f", k_strata_kernel_debug_types_LedgerNeed_f4404449_kc13ab28f__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Ranked { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea() -> Arc<String> { __nm_konst(9467456800195925540u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea", k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kd25fd526__nm_init() -> Arc<String> {
return Arc::new(String::from(", after: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kd25fd526() -> Arc<String> { __nm_konst(15477313277663491513u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_kd25fd526", k_strata_kernel_debug_types_LedgerNeed_f4404449_kd25fd526__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120__nm_init() -> Arc<String> {
return Arc::new(String::from(", limit: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120() -> Arc<String> { __nm_konst(13966094505932317672u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120", k_strata_kernel_debug_types_LedgerNeed_f4404449_ke2762120__nm_init) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kf4ba3245__nm_init() -> Arc<String> {
return Arc::new(String::from(", unit: "));
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kf4ba3245() -> Arc<String> { __nm_konst(1208607740571096501u64, "k_strata_kernel_debug_types_LedgerNeed_f4404449_kf4ba3245", k_strata_kernel_debug_types_LedgerNeed_f4404449_kf4ba3245__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233(mut a0: Tstrata_types_LedgerOrder) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOrder::C0 => {
r_0 = k_strata_kernel_debug_types_LedgerOrder_9d3f7233_k0f874bed();
}
__nm_Tstrata_types_LedgerOrder::C1 => {
r_0 = k_strata_kernel_debug_types_LedgerOrder_9d3f7233_kf49fbaea();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233_k0f874bed__nm_init() -> Arc<String> {
return Arc::new(String::from("GreatestFirst"));
}

pub fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233_k0f874bed() -> Arc<String> { __nm_konst(14304511549092449631u64, "k_strata_kernel_debug_types_LedgerOrder_9d3f7233_k0f874bed", k_strata_kernel_debug_types_LedgerOrder_9d3f7233_k0f874bed__nm_init) }

fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233_kf49fbaea__nm_init() -> Arc<String> {
return Arc::new(String::from("LeastFirst"));
}

pub fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233_kf49fbaea() -> Arc<String> { __nm_konst(10978740515863600204u64, "k_strata_kernel_debug_types_LedgerOrder_9d3f7233_kf49fbaea", k_strata_kernel_debug_types_LedgerOrder_9d3f7233_kf49fbaea__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5(mut a0: Tstrata_types_LedgerOwner) -> Arc<String> {
let mut r_10: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6();
t_2 = k_strata_kernel_debug_types_PrincipalId_14653677(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4();
r_10 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
let mut v_5: Tstrata_types_LedgerPoolName;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c();
t_7 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4();
r_10 = __nm_cat(t_8, &*{t_9});
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Principal { ")), &*{Arc::new(String::from("principal: "))});
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6() -> Arc<String> { __nm_konst(10790977341012618849u64, "k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6", k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6__nm_init) }

fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4() -> Arc<String> { __nm_konst(3613346986187424925u64, "k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4", k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4__nm_init) }

fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Pool { ")), &*{Arc::new(String::from("pool: "))});
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c() -> Arc<String> { __nm_konst(4291755850913845707u64, "k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c", k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerPoolName_ec402583(mut a0: Tstrata_types_LedgerPoolName) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_LedgerPoolName_ec402583_kc265137b();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerPoolName_ec402583_k5a86a17b();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_LedgerPoolName_ec402583_k5a86a17b__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_LedgerPoolName_ec402583_k5a86a17b() -> Arc<String> { __nm_konst(9839610843218173195u64, "k_strata_kernel_debug_types_LedgerPoolName_ec402583_k5a86a17b", k_strata_kernel_debug_types_LedgerPoolName_ec402583_k5a86a17b__nm_init) }

fn k_strata_kernel_debug_types_LedgerPoolName_ec402583_kc265137b__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerPoolName("));
}

pub fn k_strata_kernel_debug_types_LedgerPoolName_ec402583_kc265137b() -> Arc<String> { __nm_konst(12294387277314981262u64, "k_strata_kernel_debug_types_LedgerPoolName_ec402583_kc265137b", k_strata_kernel_debug_types_LedgerPoolName_ec402583_kc265137b__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerScope_6878dbfc(mut a0: Tstrata_types_LedgerScope) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_LedgerScope_6878dbfc_ke6daf26e();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerScope_6878dbfc_kf0447d61();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_LedgerScope_6878dbfc_ke6daf26e__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerScope("));
}

pub fn k_strata_kernel_debug_types_LedgerScope_6878dbfc_ke6daf26e() -> Arc<String> { __nm_konst(7413587533967851988u64, "k_strata_kernel_debug_types_LedgerScope_6878dbfc_ke6daf26e", k_strata_kernel_debug_types_LedgerScope_6878dbfc_ke6daf26e__nm_init) }

fn k_strata_kernel_debug_types_LedgerScope_6878dbfc_kf0447d61__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_LedgerScope_6878dbfc_kf0447d61() -> Arc<String> { __nm_konst(861507722565339585u64, "k_strata_kernel_debug_types_LedgerScope_6878dbfc_kf0447d61", k_strata_kernel_debug_types_LedgerScope_6878dbfc_kf0447d61__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerUnit_b74d946b(mut a0: Tstrata_types_LedgerUnit) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_LedgerUnit_b74d946b_kc3c5b5f0();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerUnit_b74d946b_ka7212c21();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_LedgerUnit_b74d946b_ka7212c21__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_LedgerUnit_b74d946b_ka7212c21() -> Arc<String> { __nm_konst(8797193126707577108u64, "k_strata_kernel_debug_types_LedgerUnit_b74d946b_ka7212c21", k_strata_kernel_debug_types_LedgerUnit_b74d946b_ka7212c21__nm_init) }

fn k_strata_kernel_debug_types_LedgerUnit_b74d946b_kc3c5b5f0__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerUnit("));
}

pub fn k_strata_kernel_debug_types_LedgerUnit_b74d946b_kc3c5b5f0() -> Arc<String> { __nm_konst(5452664822641384971u64, "k_strata_kernel_debug_types_LedgerUnit_b74d946b_kc3c5b5f0", k_strata_kernel_debug_types_LedgerUnit_b74d946b_kc3c5b5f0__nm_init) }

pub fn k_strata_kernel_debug_types_Normalisation_8c57acdc(mut a0: Tstrata_types_Normalisation) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Normalisation::C0 => {
r_0 = k_strata_kernel_debug_types_Normalisation_8c57acdc_k471b080f();
}
__nm_Tstrata_types_Normalisation::C1 => {
r_0 = k_strata_kernel_debug_types_Normalisation_8c57acdc_k2671a0f4();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_Normalisation_8c57acdc_k2671a0f4__nm_init() -> Arc<String> {
return Arc::new(String::from("Emoji"));
}

pub fn k_strata_kernel_debug_types_Normalisation_8c57acdc_k2671a0f4() -> Arc<String> { __nm_konst(11768772898177649257u64, "k_strata_kernel_debug_types_Normalisation_8c57acdc_k2671a0f4", k_strata_kernel_debug_types_Normalisation_8c57acdc_k2671a0f4__nm_init) }

fn k_strata_kernel_debug_types_Normalisation_8c57acdc_k471b080f__nm_init() -> Arc<String> {
return Arc::new(String::from("Nfc"));
}

pub fn k_strata_kernel_debug_types_Normalisation_8c57acdc_k471b080f() -> Arc<String> { __nm_konst(3725791802367607876u64, "k_strata_kernel_debug_types_Normalisation_8c57acdc_k471b080f", k_strata_kernel_debug_types_Normalisation_8c57acdc_k471b080f__nm_init) }

pub fn k_strata_kernel_debug_types_ObjectAction_3356fb4e(mut a0: Tstrata_types_ObjectAction) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ObjectAction::C0 => {
r_0 = k_strata_kernel_debug_types_ObjectAction_3356fb4e_ka92efdd7();
}
__nm_Tstrata_types_ObjectAction::C1 => {
r_0 = k_strata_kernel_debug_types_ObjectAction_3356fb4e_k87b897ae();
}
__nm_Tstrata_types_ObjectAction::C2 => {
r_0 = k_strata_kernel_debug_types_ObjectAction_3356fb4e_k9a61189b();
}
__nm_Tstrata_types_ObjectAction::C3 => {
r_0 = k_strata_kernel_debug_types_ObjectAction_3356fb4e_k957412e8();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_ObjectAction_3356fb4e_k87b897ae__nm_init() -> Arc<String> {
return Arc::new(String::from("Create"));
}

pub fn k_strata_kernel_debug_types_ObjectAction_3356fb4e_k87b897ae() -> Arc<String> { __nm_konst(16710108807414170441u64, "k_strata_kernel_debug_types_ObjectAction_3356fb4e_k87b897ae", k_strata_kernel_debug_types_ObjectAction_3356fb4e_k87b897ae__nm_init) }

fn k_strata_kernel_debug_types_ObjectAction_3356fb4e_k957412e8__nm_init() -> Arc<String> {
return Arc::new(String::from("Delete"));
}

pub fn k_strata_kernel_debug_types_ObjectAction_3356fb4e_k957412e8() -> Arc<String> { __nm_konst(15166748720876957578u64, "k_strata_kernel_debug_types_ObjectAction_3356fb4e_k957412e8", k_strata_kernel_debug_types_ObjectAction_3356fb4e_k957412e8__nm_init) }

fn k_strata_kernel_debug_types_ObjectAction_3356fb4e_k9a61189b__nm_init() -> Arc<String> {
return Arc::new(String::from("Update"));
}

pub fn k_strata_kernel_debug_types_ObjectAction_3356fb4e_k9a61189b() -> Arc<String> { __nm_konst(8254157451219364598u64, "k_strata_kernel_debug_types_ObjectAction_3356fb4e_k9a61189b", k_strata_kernel_debug_types_ObjectAction_3356fb4e_k9a61189b__nm_init) }

fn k_strata_kernel_debug_types_ObjectAction_3356fb4e_ka92efdd7__nm_init() -> Arc<String> {
return Arc::new(String::from("Read"));
}

pub fn k_strata_kernel_debug_types_ObjectAction_3356fb4e_ka92efdd7() -> Arc<String> { __nm_konst(5564220189661839740u64, "k_strata_kernel_debug_types_ObjectAction_3356fb4e_ka92efdd7", k_strata_kernel_debug_types_ObjectAction_3356fb4e_ka92efdd7__nm_init) }

pub fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(mut a0: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kb3e7efdd();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kfc18c708();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kb3e7efdd__nm_init() -> Arc<String> {
return Arc::new(String::from("ObjectTypeId("));
}

pub fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kb3e7efdd() -> Arc<String> { __nm_konst(3846715904335615739u64, "k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kb3e7efdd", k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kb3e7efdd__nm_init) }

fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kfc18c708__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kfc18c708() -> Arc<String> { __nm_konst(4850101406687757155u64, "k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kfc18c708", k_strata_kernel_debug_types_ObjectTypeId_28bc51cc_kfc18c708__nm_init) }

pub fn k_strata_kernel_debug_types_OnDelete_9ab17591(mut a0: Tstrata_types_OnDelete) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_OnDelete::C0 => {
r_0 = k_strata_kernel_debug_types_OnDelete_9ab17591_k320cbac8();
}
__nm_Tstrata_types_OnDelete::C1 => {
r_0 = k_strata_kernel_debug_types_OnDelete_9ab17591_k35fb1802();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_OnDelete_9ab17591_k320cbac8__nm_init() -> Arc<String> {
return Arc::new(String::from("Restrict"));
}

pub fn k_strata_kernel_debug_types_OnDelete_9ab17591_k320cbac8() -> Arc<String> { __nm_konst(1126367353031158038u64, "k_strata_kernel_debug_types_OnDelete_9ab17591_k320cbac8", k_strata_kernel_debug_types_OnDelete_9ab17591_k320cbac8__nm_init) }

fn k_strata_kernel_debug_types_OnDelete_9ab17591_k35fb1802__nm_init() -> Arc<String> {
return Arc::new(String::from("SetNull"));
}

pub fn k_strata_kernel_debug_types_OnDelete_9ab17591_k35fb1802() -> Arc<String> { __nm_konst(7672469848467530839u64, "k_strata_kernel_debug_types_OnDelete_9ab17591_k35fb1802", k_strata_kernel_debug_types_OnDelete_9ab17591_k35fb1802__nm_init) }

pub fn k_strata_kernel_debug_types_OrderKey_76686142(mut a0: Tstrata_types_OrderKey) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_0 = k_strata_kernel_debug_types_OrderKey_76686142_k31168ef9();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_OrderKey_76686142_k79c6411a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_bool_a84b00b3(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_OrderKey_76686142_k4eb98263();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_OrderKey_76686142_k31168ef9__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("OrderKey { ")), &*{Arc::new(String::from("field: "))});
}

pub fn k_strata_kernel_debug_types_OrderKey_76686142_k31168ef9() -> Arc<String> { __nm_konst(10591114882883850314u64, "k_strata_kernel_debug_types_OrderKey_76686142_k31168ef9", k_strata_kernel_debug_types_OrderKey_76686142_k31168ef9__nm_init) }

fn k_strata_kernel_debug_types_OrderKey_76686142_k4eb98263__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_OrderKey_76686142_k4eb98263() -> Arc<String> { __nm_konst(16154834284147066153u64, "k_strata_kernel_debug_types_OrderKey_76686142_k4eb98263", k_strata_kernel_debug_types_OrderKey_76686142_k4eb98263__nm_init) }

fn k_strata_kernel_debug_types_OrderKey_76686142_k79c6411a__nm_init() -> Arc<String> {
return Arc::new(String::from(", descending: "));
}

pub fn k_strata_kernel_debug_types_OrderKey_76686142_k79c6411a() -> Arc<String> { __nm_konst(7792715634199301725u64, "k_strata_kernel_debug_types_OrderKey_76686142_k79c6411a", k_strata_kernel_debug_types_OrderKey_76686142_k79c6411a__nm_init) }

pub fn k_strata_kernel_debug_types_Permission_7aeed0f0(mut a0: Tstrata_types_Permission) -> Arc<String> {
let mut r_16: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Permission::C0(__f0) => {
let mut v_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_Permission_7aeed0f0_k5386d6d9();
t_2 = k_strata_kernel_debug_str_366768f8(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_Permission_7aeed0f0_k8c443d13();
r_16 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_Permission::C1(__f0, __f1) => {
let mut v_5: Tstrata_types_ObjectTypeId;
let mut v_6: Tstd_Set_ce3f58bf;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<String>>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
v_5 = __f0;
v_6 = __f1;
t_7 = k_strata_kernel_debug_types_Permission_7aeed0f0_k9101cb8e();
t_8 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_5);
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_debug_types_Permission_7aeed0f0_k153fa312();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = { (Arc::new(move |_a0: Tstrata_types_ObjectAction| -> Arc<String> { k_strata_kernel_debug_types_ObjectAction_3356fb4e(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<String>>) };
t_13 = k_strata_kernel_debug_set_75d164ee_u(t_12, v_6);
t_14 = __nm_cat(t_11, &*{t_13});
t_15 = k_strata_kernel_debug_types_Permission_7aeed0f0_ka132afb4();
r_16 = __nm_cat(t_14, &*{t_15});
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

fn k_strata_kernel_debug_types_Permission_7aeed0f0_k153fa312__nm_init() -> Arc<String> {
return Arc::new(String::from(", actions: "));
}

pub fn k_strata_kernel_debug_types_Permission_7aeed0f0_k153fa312() -> Arc<String> { __nm_konst(195686323856842822u64, "k_strata_kernel_debug_types_Permission_7aeed0f0_k153fa312", k_strata_kernel_debug_types_Permission_7aeed0f0_k153fa312__nm_init) }

fn k_strata_kernel_debug_types_Permission_7aeed0f0_k5386d6d9__nm_init() -> Arc<String> {
return Arc::new(String::from("Capability("));
}

pub fn k_strata_kernel_debug_types_Permission_7aeed0f0_k5386d6d9() -> Arc<String> { __nm_konst(13096371870069057514u64, "k_strata_kernel_debug_types_Permission_7aeed0f0_k5386d6d9", k_strata_kernel_debug_types_Permission_7aeed0f0_k5386d6d9__nm_init) }

fn k_strata_kernel_debug_types_Permission_7aeed0f0_k8c443d13__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_Permission_7aeed0f0_k8c443d13() -> Arc<String> { __nm_konst(8276159160906715392u64, "k_strata_kernel_debug_types_Permission_7aeed0f0_k8c443d13", k_strata_kernel_debug_types_Permission_7aeed0f0_k8c443d13__nm_init) }

fn k_strata_kernel_debug_types_Permission_7aeed0f0_k9101cb8e__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Object { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_Permission_7aeed0f0_k9101cb8e() -> Arc<String> { __nm_konst(11149048801987211926u64, "k_strata_kernel_debug_types_Permission_7aeed0f0_k9101cb8e", k_strata_kernel_debug_types_Permission_7aeed0f0_k9101cb8e__nm_init) }

fn k_strata_kernel_debug_types_Permission_7aeed0f0_ka132afb4__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_Permission_7aeed0f0_ka132afb4() -> Arc<String> { __nm_konst(7343265317707153080u64, "k_strata_kernel_debug_types_Permission_7aeed0f0_ka132afb4", k_strata_kernel_debug_types_Permission_7aeed0f0_ka132afb4__nm_init) }

pub fn k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53(mut a0: Tstrata_types_PersonalDeclaration) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_0 = k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_ke39b22fb();
t_1 = k_strata_kernel_debug_types_PersonalKind_82553ce9(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_kb9a2a1b6();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_DataSubject_4d093631(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_kaed68779();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_bool_a84b00b3(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_k702317a4();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_k702317a4__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_k702317a4() -> Arc<String> { __nm_konst(6418833281070494735u64, "k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_k702317a4", k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_k702317a4__nm_init) }

fn k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_kaed68779__nm_init() -> Arc<String> {
return Arc::new(String::from(", searchable: "));
}

pub fn k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_kaed68779() -> Arc<String> { __nm_konst(3882578209183147375u64, "k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_kaed68779", k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_kaed68779__nm_init) }

fn k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_kb9a2a1b6__nm_init() -> Arc<String> {
return Arc::new(String::from(", subject: "));
}

pub fn k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_kb9a2a1b6() -> Arc<String> { __nm_konst(2769263563565403379u64, "k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_kb9a2a1b6", k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_kb9a2a1b6__nm_init) }

fn k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_ke39b22fb__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PersonalDeclaration { ")), &*{Arc::new(String::from("kind: "))});
}

pub fn k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_ke39b22fb() -> Arc<String> { __nm_konst(10698240456274451815u64, "k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_ke39b22fb", k_strata_kernel_debug_types_PersonalDeclar_1e4b4f53_ke39b22fb__nm_init) }

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9(mut a0: Tstrata_types_PersonalKind) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PersonalKind::C0 => {
r_0 = k_strata_kernel_debug_types_PersonalKind_82553ce9_k7e6ecea8();
}
__nm_Tstrata_types_PersonalKind::C1 => {
r_0 = k_strata_kernel_debug_types_PersonalKind_82553ce9_kd3dfc15a();
}
__nm_Tstrata_types_PersonalKind::C2 => {
r_0 = k_strata_kernel_debug_types_PersonalKind_82553ce9_ke155a2f1();
}
__nm_Tstrata_types_PersonalKind::C3 => {
r_0 = k_strata_kernel_debug_types_PersonalKind_82553ce9_k6948051f();
}
__nm_Tstrata_types_PersonalKind::C4 => {
r_0 = k_strata_kernel_debug_types_PersonalKind_82553ce9_kbe36eda5();
}
__nm_Tstrata_types_PersonalKind::C5 => {
r_0 = k_strata_kernel_debug_types_PersonalKind_82553ce9_k8b85cf20();
}
__nm_Tstrata_types_PersonalKind::C6 => {
r_0 = k_strata_kernel_debug_types_PersonalKind_82553ce9_k9a0fad00();
}
__nm_Tstrata_types_PersonalKind::C7 => {
r_0 = k_strata_kernel_debug_types_PersonalKind_82553ce9_kea0e951d();
}
__nm_Tstrata_types_PersonalKind::C8 => {
r_0 = k_strata_kernel_debug_types_PersonalKind_82553ce9_kd07929a6();
}
__nm_Tstrata_types_PersonalKind::C9 => {
r_0 = k_strata_kernel_debug_types_PersonalKind_82553ce9_ke593269b();
}
__nm_Tstrata_types_PersonalKind::C10 => {
r_0 = k_strata_kernel_debug_types_PersonalKind_82553ce9_k48fb8ab3();
}
__nm_Tstrata_types_PersonalKind::C11 => {
r_0 = k_strata_kernel_debug_types_PersonalKind_82553ce9_k5769a403();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_PersonalKind_82553ce9_k48fb8ab3__nm_init() -> Arc<String> {
return Arc::new(String::from("File"));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9_k48fb8ab3() -> Arc<String> { __nm_konst(2180690308732330991u64, "k_strata_kernel_debug_types_PersonalKind_82553ce9_k48fb8ab3", k_strata_kernel_debug_types_PersonalKind_82553ce9_k48fb8ab3__nm_init) }

fn k_strata_kernel_debug_types_PersonalKind_82553ce9_k5769a403__nm_init() -> Arc<String> {
return Arc::new(String::from("Other"));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9_k5769a403() -> Arc<String> { __nm_konst(9388375670953122656u64, "k_strata_kernel_debug_types_PersonalKind_82553ce9_k5769a403", k_strata_kernel_debug_types_PersonalKind_82553ce9_k5769a403__nm_init) }

fn k_strata_kernel_debug_types_PersonalKind_82553ce9_k6948051f__nm_init() -> Arc<String> {
return Arc::new(String::from("PostalAddress"));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9_k6948051f() -> Arc<String> { __nm_konst(6035404214030535800u64, "k_strata_kernel_debug_types_PersonalKind_82553ce9_k6948051f", k_strata_kernel_debug_types_PersonalKind_82553ce9_k6948051f__nm_init) }

fn k_strata_kernel_debug_types_PersonalKind_82553ce9_k7e6ecea8__nm_init() -> Arc<String> {
return Arc::new(String::from("Name"));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9_k7e6ecea8() -> Arc<String> { __nm_konst(5110332579972531074u64, "k_strata_kernel_debug_types_PersonalKind_82553ce9_k7e6ecea8", k_strata_kernel_debug_types_PersonalKind_82553ce9_k7e6ecea8__nm_init) }

fn k_strata_kernel_debug_types_PersonalKind_82553ce9_k8b85cf20__nm_init() -> Arc<String> {
return Arc::new(String::from("DateOfBirth"));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9_k8b85cf20() -> Arc<String> { __nm_konst(16327568422051486650u64, "k_strata_kernel_debug_types_PersonalKind_82553ce9_k8b85cf20", k_strata_kernel_debug_types_PersonalKind_82553ce9_k8b85cf20__nm_init) }

fn k_strata_kernel_debug_types_PersonalKind_82553ce9_k9a0fad00__nm_init() -> Arc<String> {
return Arc::new(String::from("Location"));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9_k9a0fad00() -> Arc<String> { __nm_konst(4095158629843581196u64, "k_strata_kernel_debug_types_PersonalKind_82553ce9_k9a0fad00", k_strata_kernel_debug_types_PersonalKind_82553ce9_k9a0fad00__nm_init) }

fn k_strata_kernel_debug_types_PersonalKind_82553ce9_kbe36eda5__nm_init() -> Arc<String> {
return Arc::new(String::from("Identifier"));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9_kbe36eda5() -> Arc<String> { __nm_konst(14889366745333530109u64, "k_strata_kernel_debug_types_PersonalKind_82553ce9_kbe36eda5", k_strata_kernel_debug_types_PersonalKind_82553ce9_kbe36eda5__nm_init) }

fn k_strata_kernel_debug_types_PersonalKind_82553ce9_kd07929a6__nm_init() -> Arc<String> {
return Arc::new(String::from("SpecialCategory"));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9_kd07929a6() -> Arc<String> { __nm_konst(6093108690787172574u64, "k_strata_kernel_debug_types_PersonalKind_82553ce9_kd07929a6", k_strata_kernel_debug_types_PersonalKind_82553ce9_kd07929a6__nm_init) }

fn k_strata_kernel_debug_types_PersonalKind_82553ce9_kd3dfc15a__nm_init() -> Arc<String> {
return Arc::new(String::from("EmailAddress"));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9_kd3dfc15a() -> Arc<String> { __nm_konst(9529539655947381573u64, "k_strata_kernel_debug_types_PersonalKind_82553ce9_kd3dfc15a", k_strata_kernel_debug_types_PersonalKind_82553ce9_kd3dfc15a__nm_init) }

fn k_strata_kernel_debug_types_PersonalKind_82553ce9_ke155a2f1__nm_init() -> Arc<String> {
return Arc::new(String::from("PhoneNumber"));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9_ke155a2f1() -> Arc<String> { __nm_konst(9489480413220544307u64, "k_strata_kernel_debug_types_PersonalKind_82553ce9_ke155a2f1", k_strata_kernel_debug_types_PersonalKind_82553ce9_ke155a2f1__nm_init) }

fn k_strata_kernel_debug_types_PersonalKind_82553ce9_ke593269b__nm_init() -> Arc<String> {
return Arc::new(String::from("FreeText"));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9_ke593269b() -> Arc<String> { __nm_konst(11893096633800881798u64, "k_strata_kernel_debug_types_PersonalKind_82553ce9_ke593269b", k_strata_kernel_debug_types_PersonalKind_82553ce9_ke593269b__nm_init) }

fn k_strata_kernel_debug_types_PersonalKind_82553ce9_kea0e951d__nm_init() -> Arc<String> {
return Arc::new(String::from("Financial"));
}

pub fn k_strata_kernel_debug_types_PersonalKind_82553ce9_kea0e951d() -> Arc<String> { __nm_konst(2780538499453210523u64, "k_strata_kernel_debug_types_PersonalKind_82553ce9_kea0e951d", k_strata_kernel_debug_types_PersonalKind_82553ce9_kea0e951d__nm_init) }

pub fn k_strata_kernel_debug_types_PolicyDef_910aead9(mut a0: Tstrata_types_PolicyDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<dyn Fn(Tstrata_types_Action) -> Arc<String>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_0 = k_strata_kernel_debug_types_PolicyDef_910aead9_k948b4287();
t_1 = k_strata_kernel_debug_types_PolicyId_e7b0ab9a(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_PolicyDef_910aead9_k31f28271();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_RoleId_b47b78db(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_PolicyDef_910aead9_kd86c95eb();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_PolicyDef_910aead9_k12914b68();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<String> { k_strata_kernel_debug_types_Action_c1269c7d(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_set_787cea31_u(t_13, a0.f_3);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_kernel_debug_types_PolicyDef_910aead9_k10d95890();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_19 = k_strata_kernel_debug_option_1f5f57a2_u(t_18, a0.f_4);
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = k_strata_kernel_debug_types_PolicyDef_910aead9_k7897fb6b();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_types_PolicyDef_910aead9_k10d95890__nm_init() -> Arc<String> {
return Arc::new(String::from(", condition: "));
}

pub fn k_strata_kernel_debug_types_PolicyDef_910aead9_k10d95890() -> Arc<String> { __nm_konst(9379238690215300272u64, "k_strata_kernel_debug_types_PolicyDef_910aead9_k10d95890", k_strata_kernel_debug_types_PolicyDef_910aead9_k10d95890__nm_init) }

fn k_strata_kernel_debug_types_PolicyDef_910aead9_k12914b68__nm_init() -> Arc<String> {
return Arc::new(String::from(", actions: "));
}

pub fn k_strata_kernel_debug_types_PolicyDef_910aead9_k12914b68() -> Arc<String> { __nm_konst(16257513637761938249u64, "k_strata_kernel_debug_types_PolicyDef_910aead9_k12914b68", k_strata_kernel_debug_types_PolicyDef_910aead9_k12914b68__nm_init) }

fn k_strata_kernel_debug_types_PolicyDef_910aead9_k31f28271__nm_init() -> Arc<String> {
return Arc::new(String::from(", role: "));
}

pub fn k_strata_kernel_debug_types_PolicyDef_910aead9_k31f28271() -> Arc<String> { __nm_konst(11441042234258634227u64, "k_strata_kernel_debug_types_PolicyDef_910aead9_k31f28271", k_strata_kernel_debug_types_PolicyDef_910aead9_k31f28271__nm_init) }

fn k_strata_kernel_debug_types_PolicyDef_910aead9_k7897fb6b__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_PolicyDef_910aead9_k7897fb6b() -> Arc<String> { __nm_konst(6299325835105430723u64, "k_strata_kernel_debug_types_PolicyDef_910aead9_k7897fb6b", k_strata_kernel_debug_types_PolicyDef_910aead9_k7897fb6b__nm_init) }

fn k_strata_kernel_debug_types_PolicyDef_910aead9_k948b4287__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PolicyDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_PolicyDef_910aead9_k948b4287() -> Arc<String> { __nm_konst(3515498836964080605u64, "k_strata_kernel_debug_types_PolicyDef_910aead9_k948b4287", k_strata_kernel_debug_types_PolicyDef_910aead9_k948b4287__nm_init) }

fn k_strata_kernel_debug_types_PolicyDef_910aead9_kd86c95eb__nm_init() -> Arc<String> {
return Arc::new(String::from(", resource: "));
}

pub fn k_strata_kernel_debug_types_PolicyDef_910aead9_kd86c95eb() -> Arc<String> { __nm_konst(206739248669950393u64, "k_strata_kernel_debug_types_PolicyDef_910aead9_kd86c95eb", k_strata_kernel_debug_types_PolicyDef_910aead9_kd86c95eb__nm_init) }

pub fn k_strata_kernel_debug_types_PolicyId_e7b0ab9a(mut a0: Tstrata_types_PolicyId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_PolicyId_e7b0ab9a_kfc2488d3();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_PolicyId_e7b0ab9a_k2a0cb6d7();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_PolicyId_e7b0ab9a_k2a0cb6d7__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_PolicyId_e7b0ab9a_k2a0cb6d7() -> Arc<String> { __nm_konst(10903269305933581009u64, "k_strata_kernel_debug_types_PolicyId_e7b0ab9a_k2a0cb6d7", k_strata_kernel_debug_types_PolicyId_e7b0ab9a_k2a0cb6d7__nm_init) }

fn k_strata_kernel_debug_types_PolicyId_e7b0ab9a_kfc2488d3__nm_init() -> Arc<String> {
return Arc::new(String::from("PolicyId("));
}

pub fn k_strata_kernel_debug_types_PolicyId_e7b0ab9a_kfc2488d3() -> Arc<String> { __nm_konst(12884800645582546681u64, "k_strata_kernel_debug_types_PolicyId_e7b0ab9a_kfc2488d3", k_strata_kernel_debug_types_PolicyId_e7b0ab9a_kfc2488d3__nm_init) }

pub fn k_strata_kernel_debug_types_PrincipalId_14653677(mut a0: Tstrata_types_PrincipalId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_PrincipalId_14653677_kf86bbcb0();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_PrincipalId_14653677_k42a9f09d();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_PrincipalId_14653677_k42a9f09d__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_PrincipalId_14653677_k42a9f09d() -> Arc<String> { __nm_konst(5842090585232233871u64, "k_strata_kernel_debug_types_PrincipalId_14653677_k42a9f09d", k_strata_kernel_debug_types_PrincipalId_14653677_k42a9f09d__nm_init) }

fn k_strata_kernel_debug_types_PrincipalId_14653677_kf86bbcb0__nm_init() -> Arc<String> {
return Arc::new(String::from("PrincipalId("));
}

pub fn k_strata_kernel_debug_types_PrincipalId_14653677_kf86bbcb0() -> Arc<String> { __nm_konst(11940098706340964202u64, "k_strata_kernel_debug_types_PrincipalId_14653677_kf86bbcb0", k_strata_kernel_debug_types_PrincipalId_14653677_kf86bbcb0__nm_init) }

fn k_strata_kernel_debug_types_QueryDef_1658bd8f_k2956e613__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("QueryDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_QueryDef_1658bd8f_k2956e613() -> Arc<String> { __nm_konst(1073191072388995944u64, "k_strata_kernel_debug_types_QueryDef_1658bd8f_k2956e613", k_strata_kernel_debug_types_QueryDef_1658bd8f_k2956e613__nm_init) }

fn k_strata_kernel_debug_types_QueryDef_1658bd8f_k671a850d__nm_init() -> Arc<String> {
return Arc::new(String::from(", limit: "));
}

pub fn k_strata_kernel_debug_types_QueryDef_1658bd8f_k671a850d() -> Arc<String> { __nm_konst(7504211727399078793u64, "k_strata_kernel_debug_types_QueryDef_1658bd8f_k671a850d", k_strata_kernel_debug_types_QueryDef_1658bd8f_k671a850d__nm_init) }

fn k_strata_kernel_debug_types_QueryDef_1658bd8f_k68497480__nm_init() -> Arc<String> {
return Arc::new(String::from(", aggregates: "));
}

pub fn k_strata_kernel_debug_types_QueryDef_1658bd8f_k68497480() -> Arc<String> { __nm_konst(8058537369829228366u64, "k_strata_kernel_debug_types_QueryDef_1658bd8f_k68497480", k_strata_kernel_debug_types_QueryDef_1658bd8f_k68497480__nm_init) }

fn k_strata_kernel_debug_types_QueryDef_1658bd8f_k8159138c__nm_init() -> Arc<String> {
return Arc::new(String::from(", filter: "));
}

pub fn k_strata_kernel_debug_types_QueryDef_1658bd8f_k8159138c() -> Arc<String> { __nm_konst(4013821432624198517u64, "k_strata_kernel_debug_types_QueryDef_1658bd8f_k8159138c", k_strata_kernel_debug_types_QueryDef_1658bd8f_k8159138c__nm_init) }

fn k_strata_kernel_debug_types_QueryDef_1658bd8f_k9a71324f__nm_init() -> Arc<String> {
return Arc::new(String::from(", params: "));
}

pub fn k_strata_kernel_debug_types_QueryDef_1658bd8f_k9a71324f() -> Arc<String> { __nm_konst(10500016377059415220u64, "k_strata_kernel_debug_types_QueryDef_1658bd8f_k9a71324f", k_strata_kernel_debug_types_QueryDef_1658bd8f_k9a71324f__nm_init) }

fn k_strata_kernel_debug_types_QueryDef_1658bd8f_kd1a95a0f__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_QueryDef_1658bd8f_kd1a95a0f() -> Arc<String> { __nm_konst(11923322392918569581u64, "k_strata_kernel_debug_types_QueryDef_1658bd8f_kd1a95a0f", k_strata_kernel_debug_types_QueryDef_1658bd8f_kd1a95a0f__nm_init) }

fn k_strata_kernel_debug_types_QueryDef_1658bd8f_kd74c78c8__nm_init() -> Arc<String> {
return Arc::new(String::from(", tree: "));
}

pub fn k_strata_kernel_debug_types_QueryDef_1658bd8f_kd74c78c8() -> Arc<String> { __nm_konst(8286197315100628355u64, "k_strata_kernel_debug_types_QueryDef_1658bd8f_kd74c78c8", k_strata_kernel_debug_types_QueryDef_1658bd8f_kd74c78c8__nm_init) }

fn k_strata_kernel_debug_types_QueryDef_1658bd8f_ke0c7e280__nm_init() -> Arc<String> {
return Arc::new(String::from(", object: "));
}

pub fn k_strata_kernel_debug_types_QueryDef_1658bd8f_ke0c7e280() -> Arc<String> { __nm_konst(13332782404296099322u64, "k_strata_kernel_debug_types_QueryDef_1658bd8f_ke0c7e280", k_strata_kernel_debug_types_QueryDef_1658bd8f_ke0c7e280__nm_init) }

fn k_strata_kernel_debug_types_QueryDef_1658bd8f_ke84452d7__nm_init() -> Arc<String> {
return Arc::new(String::from(", declared_fields: "));
}

pub fn k_strata_kernel_debug_types_QueryDef_1658bd8f_ke84452d7() -> Arc<String> { __nm_konst(12179980369110021004u64, "k_strata_kernel_debug_types_QueryDef_1658bd8f_ke84452d7", k_strata_kernel_debug_types_QueryDef_1658bd8f_ke84452d7__nm_init) }

fn k_strata_kernel_debug_types_QueryDef_1658bd8f_kf6d930ea__nm_init() -> Arc<String> {
return Arc::new(String::from(", order: "));
}

pub fn k_strata_kernel_debug_types_QueryDef_1658bd8f_kf6d930ea() -> Arc<String> { __nm_konst(14792942336243549255u64, "k_strata_kernel_debug_types_QueryDef_1658bd8f_kf6d930ea", k_strata_kernel_debug_types_QueryDef_1658bd8f_kf6d930ea__nm_init) }

pub fn k_strata_kernel_debug_types_QueryId_67d9cf75(mut a0: Tstrata_types_QueryId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_QueryId_67d9cf75_kecbe869c();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_QueryId_67d9cf75_k3baaf962();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_QueryId_67d9cf75_k3baaf962__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_QueryId_67d9cf75_k3baaf962() -> Arc<String> { __nm_konst(2961206688015678226u64, "k_strata_kernel_debug_types_QueryId_67d9cf75_k3baaf962", k_strata_kernel_debug_types_QueryId_67d9cf75_k3baaf962__nm_init) }

fn k_strata_kernel_debug_types_QueryId_67d9cf75_kecbe869c__nm_init() -> Arc<String> {
return Arc::new(String::from("QueryId("));
}

pub fn k_strata_kernel_debug_types_QueryId_67d9cf75_kecbe869c() -> Arc<String> { __nm_konst(11650139813342968216u64, "k_strata_kernel_debug_types_QueryId_67d9cf75_kecbe869c", k_strata_kernel_debug_types_QueryId_67d9cf75_kecbe869c__nm_init) }

pub fn k_strata_kernel_debug_types_RecordId_9f6053d9(mut a0: Tstrata_types_RecordId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_RecordId_9f6053d9_k8432bbd7();
t_1 = k_strata_kernel_debug_u64_e56c4624(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_RecordId_9f6053d9_k65b194de();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_RecordId_9f6053d9_k65b194de__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_RecordId_9f6053d9_k65b194de() -> Arc<String> { __nm_konst(11057746996189123694u64, "k_strata_kernel_debug_types_RecordId_9f6053d9_k65b194de", k_strata_kernel_debug_types_RecordId_9f6053d9_k65b194de__nm_init) }

fn k_strata_kernel_debug_types_RecordId_9f6053d9_k8432bbd7__nm_init() -> Arc<String> {
return Arc::new(String::from("RecordId("));
}

pub fn k_strata_kernel_debug_types_RecordId_9f6053d9_k8432bbd7() -> Arc<String> { __nm_konst(421960500650746651u64, "k_strata_kernel_debug_types_RecordId_9f6053d9_k8432bbd7", k_strata_kernel_debug_types_RecordId_9f6053d9_k8432bbd7__nm_init) }

pub fn k_strata_kernel_debug_types_RenditionDef_53f83bde(mut a0: Tstrata_types_RenditionDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
t_0 = k_strata_kernel_debug_types_RenditionDef_53f83bde_ke6835aa3();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_RenditionDef_53f83bde_k8a72b760();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_u32_b59a57a5(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_RenditionDef_53f83bde_k70e9da02();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_u32_b59a57a5(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_RenditionDef_53f83bde_ke93888c9();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_str_366768f8(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_RenditionDef_53f83bde_k9d9da805();
return __nm_cat(t_14, &*{t_15});
}

fn k_strata_kernel_debug_types_RenditionDef_53f83bde_k70e9da02__nm_init() -> Arc<String> {
return Arc::new(String::from(", height: "));
}

pub fn k_strata_kernel_debug_types_RenditionDef_53f83bde_k70e9da02() -> Arc<String> { __nm_konst(2232865822767002631u64, "k_strata_kernel_debug_types_RenditionDef_53f83bde_k70e9da02", k_strata_kernel_debug_types_RenditionDef_53f83bde_k70e9da02__nm_init) }

fn k_strata_kernel_debug_types_RenditionDef_53f83bde_k8a72b760__nm_init() -> Arc<String> {
return Arc::new(String::from(", width: "));
}

pub fn k_strata_kernel_debug_types_RenditionDef_53f83bde_k8a72b760() -> Arc<String> { __nm_konst(8642750180562627478u64, "k_strata_kernel_debug_types_RenditionDef_53f83bde_k8a72b760", k_strata_kernel_debug_types_RenditionDef_53f83bde_k8a72b760__nm_init) }

fn k_strata_kernel_debug_types_RenditionDef_53f83bde_k9d9da805__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_RenditionDef_53f83bde_k9d9da805() -> Arc<String> { __nm_konst(5593930929337310821u64, "k_strata_kernel_debug_types_RenditionDef_53f83bde_k9d9da805", k_strata_kernel_debug_types_RenditionDef_53f83bde_k9d9da805__nm_init) }

fn k_strata_kernel_debug_types_RenditionDef_53f83bde_ke6835aa3__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RenditionDef { ")), &*{Arc::new(String::from("name: "))});
}

pub fn k_strata_kernel_debug_types_RenditionDef_53f83bde_ke6835aa3() -> Arc<String> { __nm_konst(2171186417590192414u64, "k_strata_kernel_debug_types_RenditionDef_53f83bde_ke6835aa3", k_strata_kernel_debug_types_RenditionDef_53f83bde_ke6835aa3__nm_init) }

fn k_strata_kernel_debug_types_RenditionDef_53f83bde_ke93888c9__nm_init() -> Arc<String> {
return Arc::new(String::from(", format: "));
}

pub fn k_strata_kernel_debug_types_RenditionDef_53f83bde_ke93888c9() -> Arc<String> { __nm_konst(14580760251482335384u64, "k_strata_kernel_debug_types_RenditionDef_53f83bde_ke93888c9", k_strata_kernel_debug_types_RenditionDef_53f83bde_ke93888c9__nm_init) }

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e(mut a0: Tstrata_types_Resource) -> Arc<String> {
let mut r_11: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k2cee373b();
t_2 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k32639322();
r_11 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_Resource::C1 => {
r_11 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k8f5cacdd();
}
__nm_Tstrata_types_Resource::C2 => {
r_11 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k5b82161a();
}
__nm_Tstrata_types_Resource::C3 => {
r_11 = k_strata_kernel_debug_types_Resource_2b5dfc2e_kd5fd6cc3();
}
__nm_Tstrata_types_Resource::C4(__f0) => {
let mut v_5: Tstd_Option_1e37c2cf;
let mut t_6: Arc<String>;
let mut t_7: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc();
t_7 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<String> { k_strata_kernel_debug_types_LedgerUnit_b74d946b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>) };
t_8 = k_strata_kernel_debug_option_1500d187_u(t_7, v_5);
t_9 = __nm_cat(t_6, &*{t_8});
t_10 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k8272043c();
r_11 = __nm_cat(t_9, &*{t_10});
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k2cee373b__nm_init() -> Arc<String> {
return Arc::new(String::from("Object("));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k2cee373b() -> Arc<String> { __nm_konst(3822303689182007355u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_k2cee373b", k_strata_kernel_debug_types_Resource_2b5dfc2e_k2cee373b__nm_init) }

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k32639322__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k32639322() -> Arc<String> { __nm_konst(2317748769894627031u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_k32639322", k_strata_kernel_debug_types_Resource_2b5dfc2e_k32639322__nm_init) }

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Ledger { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc() -> Arc<String> { __nm_konst(14833766960414044202u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc", k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc__nm_init) }

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k5b82161a__nm_init() -> Arc<String> {
return Arc::new(String::from("Schema"));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k5b82161a() -> Arc<String> { __nm_konst(7641875557184494038u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_k5b82161a", k_strata_kernel_debug_types_Resource_2b5dfc2e_k5b82161a__nm_init) }

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k8272043c__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k8272043c() -> Arc<String> { __nm_konst(16898550115493780942u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_k8272043c", k_strata_kernel_debug_types_Resource_2b5dfc2e_k8272043c__nm_init) }

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k8f5cacdd__nm_init() -> Arc<String> {
return Arc::new(String::from("AnyObject"));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k8f5cacdd() -> Arc<String> { __nm_konst(2845220606004065659u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_k8f5cacdd", k_strata_kernel_debug_types_Resource_2b5dfc2e_k8f5cacdd__nm_init) }

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_kd5fd6cc3__nm_init() -> Arc<String> {
return Arc::new(String::from("Members"));
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_kd5fd6cc3() -> Arc<String> { __nm_konst(11407450461183167479u64, "k_strata_kernel_debug_types_Resource_2b5dfc2e_kd5fd6cc3", k_strata_kernel_debug_types_Resource_2b5dfc2e_kd5fd6cc3__nm_init) }

pub fn k_strata_kernel_debug_types_RoleDef_dfcb8a77(mut a0: Tstrata_types_RoleDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_0 = k_strata_kernel_debug_types_RoleDef_dfcb8a77_kc5ea80a1();
t_1 = k_strata_kernel_debug_types_RoleId_b47b78db(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_RoleDef_dfcb8a77_k51aa8143();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_RoleDef_dfcb8a77_k64675e63();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_RoleDef_dfcb8a77_k51aa8143__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_RoleDef_dfcb8a77_k51aa8143() -> Arc<String> { __nm_konst(13027626419305098615u64, "k_strata_kernel_debug_types_RoleDef_dfcb8a77_k51aa8143", k_strata_kernel_debug_types_RoleDef_dfcb8a77_k51aa8143__nm_init) }

fn k_strata_kernel_debug_types_RoleDef_dfcb8a77_k64675e63__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_RoleDef_dfcb8a77_k64675e63() -> Arc<String> { __nm_konst(2326598371949196300u64, "k_strata_kernel_debug_types_RoleDef_dfcb8a77_k64675e63", k_strata_kernel_debug_types_RoleDef_dfcb8a77_k64675e63__nm_init) }

fn k_strata_kernel_debug_types_RoleDef_dfcb8a77_kc5ea80a1__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RoleDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_RoleDef_dfcb8a77_kc5ea80a1() -> Arc<String> { __nm_konst(8128516204193449534u64, "k_strata_kernel_debug_types_RoleDef_dfcb8a77_kc5ea80a1", k_strata_kernel_debug_types_RoleDef_dfcb8a77_kc5ea80a1__nm_init) }

pub fn k_strata_kernel_debug_types_RoleId_b47b78db(mut a0: Tstrata_types_RoleId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_RoleId_b47b78db_k9dd671da();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_RoleId_b47b78db_kf59ea63c();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_RoleId_b47b78db_k9dd671da__nm_init() -> Arc<String> {
return Arc::new(String::from("RoleId("));
}

pub fn k_strata_kernel_debug_types_RoleId_b47b78db_k9dd671da() -> Arc<String> { __nm_konst(17085260736729559214u64, "k_strata_kernel_debug_types_RoleId_b47b78db_k9dd671da", k_strata_kernel_debug_types_RoleId_b47b78db_k9dd671da__nm_init) }

fn k_strata_kernel_debug_types_RoleId_b47b78db_kf59ea63c__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_RoleId_b47b78db_kf59ea63c() -> Arc<String> { __nm_konst(18305098121753900478u64, "k_strata_kernel_debug_types_RoleId_b47b78db_kf59ea63c", k_strata_kernel_debug_types_RoleId_b47b78db_kf59ea63c__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k085b68da__nm_init() -> Arc<String> {
return Arc::new(String::from(", ty: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k085b68da() -> Arc<String> { __nm_konst(12840491001326785288u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k085b68da", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k085b68da__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7() -> Arc<String> { __nm_konst(14157245077578236716u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b69481b__nm_init() -> Arc<String> {
return Arc::new(String::from(", from: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b69481b() -> Arc<String> { __nm_konst(17181793165674806887u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b69481b", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b69481b__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k218f2f37__nm_init() -> Arc<String> {
return Arc::new(String::from(", constraint: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k218f2f37() -> Arc<String> { __nm_konst(14413754165630773837u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k218f2f37", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k218f2f37__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k22c6dcd2__nm_init() -> Arc<String> {
return Arc::new(String::from(", via: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k22c6dcd2() -> Arc<String> { __nm_konst(347085884370486667u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k22c6dcd2", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k22c6dcd2__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2577f465__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RenameField { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2577f465() -> Arc<String> { __nm_konst(15914494591947569005u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2577f465", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2577f465__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d33809f__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("DefineRolePermissions { ")), &*{Arc::new(String::from("role: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d33809f() -> Arc<String> { __nm_konst(13548470632495446932u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d33809f", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d33809f__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k479da1c3__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineWorkflow("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k479da1c3() -> Arc<String> { __nm_konst(10843764347980938782u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k479da1c3", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k479da1c3__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5c1d01e2__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RetypeField { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5c1d01e2() -> Arc<String> { __nm_konst(17607311261517793405u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5c1d01e2", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5c1d01e2__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5e6a35e5__nm_init() -> Arc<String> {
return Arc::new(String::from(", decode: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5e6a35e5() -> Arc<String> { __nm_konst(16514052274856910114u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5e6a35e5", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5e6a35e5__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5ee5dc16__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5ee5dc16() -> Arc<String> { __nm_konst(18346947157306883694u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5ee5dc16", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5ee5dc16__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k60daa36f__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("DefineField { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k60daa36f() -> Arc<String> { __nm_konst(7908389217850068186u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k60daa36f", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k60daa36f__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k629935a1__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("DefineRelationship { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k629935a1() -> Arc<String> { __nm_konst(805846346570835841u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k629935a1", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k629935a1__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63e144a7__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RemoveField { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63e144a7() -> Arc<String> { __nm_konst(17990594940158215283u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63e144a7", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63e144a7__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02__nm_init() -> Arc<String> {
return Arc::new(String::from(", field: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02() -> Arc<String> { __nm_konst(3750047166713701078u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k707ecd3e__nm_init() -> Arc<String> {
return Arc::new(String::from(", target: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k707ecd3e() -> Arc<String> { __nm_konst(17803222264611882704u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k707ecd3e", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k707ecd3e__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k72456250__nm_init() -> Arc<String> {
return Arc::new(String::from(", deprecation_ends: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k72456250() -> Arc<String> { __nm_konst(6017152808422333921u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k72456250", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k72456250__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k750a1781__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("MoveField { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k750a1781() -> Arc<String> { __nm_konst(13699477783465683003u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k750a1781", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k750a1781__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k95225316__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RemoveConstraint { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k95225316() -> Arc<String> { __nm_konst(14623413527016542464u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k95225316", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k95225316__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka6a899b8__nm_init() -> Arc<String> {
return Arc::new(String::from(", to_field: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka6a899b8() -> Arc<String> { __nm_konst(12695723782947060068u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka6a899b8", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka6a899b8__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb8453401__nm_init() -> Arc<String> {
return Arc::new(String::from("DefinePolicy("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb8453401() -> Arc<String> { __nm_konst(14774498707431760089u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb8453401", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb8453401__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbbccbca0__nm_init() -> Arc<String> {
return Arc::new(String::from(", required: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbbccbca0() -> Arc<String> { __nm_konst(12911350435657405462u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbbccbca0", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbbccbca0__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbf3f7e40__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineRole("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbf3f7e40() -> Arc<String> { __nm_konst(5523275646632449844u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbf3f7e40", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbf3f7e40__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137() -> Arc<String> { __nm_konst(15176637373203399944u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcbb5e835__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("DefineObject { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcbb5e835() -> Arc<String> { __nm_konst(5073451603443440487u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcbb5e835", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcbb5e835__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd2e41088__nm_init() -> Arc<String> {
return Arc::new(String::from("RemovePolicy("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd2e41088() -> Arc<String> { __nm_konst(15308504517375365557u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd2e41088", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd2e41088__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddee5cb3__nm_init() -> Arc<String> {
return Arc::new(String::from("DefineQuery("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddee5cb3() -> Arc<String> { __nm_konst(4639236967404571248u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddee5cb3", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddee5cb3__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdec99876__nm_init() -> Arc<String> {
return Arc::new(String::from(", to: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdec99876() -> Arc<String> { __nm_konst(1122297772308747919u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdec99876", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdec99876__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke07fddf8__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveWorkflow("));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke07fddf8() -> Arc<String> { __nm_konst(11450584424520714840u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke07fddf8", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke07fddf8__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke71f673b__nm_init() -> Arc<String> {
return Arc::new(String::from(", on_delete: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke71f673b() -> Arc<String> { __nm_konst(18370664322632284425u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke71f673b", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke71f673b__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf462cd94__nm_init() -> Arc<String> {
return Arc::new(String::from(", permissions: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf462cd94() -> Arc<String> { __nm_konst(11237857543534666431u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf462cd94", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf462cd94__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfbfaa5cb__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("DefineConstraint { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfbfaa5cb() -> Arc<String> { __nm_konst(14214433928324876215u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfbfaa5cb", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfbfaa5cb__nm_init) }

fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe04148e__nm_init() -> Arc<String> {
return Arc::new(String::from(", encode: "));
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe04148e() -> Arc<String> { __nm_konst(2310160225949681457u64, "k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe04148e", k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe04148e__nm_init) }

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o0(mut v_20: Tstrata_types_ObjectTypeId, mut v_21: Tstrata_types_FieldId, mut v_22: Arc<String>, mut v_23: Tstrata_types_ObjectTypeId, mut v_24: Tstrata_types_OnDelete, mut v_25: u8) -> Arc<String> {
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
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
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut r_463: Arc<String>;
t_26 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k629935a1();
t_27 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_20);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_21);
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5ee5dc16();
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = k_strata_kernel_debug_str_366768f8(v_22);
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k707ecd3e();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_23);
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke71f673b();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_debug_types_OnDelete_9ab17591(v_24);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbbccbca0();
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_debug_bool_a84b00b3(v_25);
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_48, &*{t_49});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o1(mut v_362: Tstrata_types_ObjectTypeId, mut v_363: Tstrata_types_FieldId, mut v_364: Tstrata_types_FieldId) -> Arc<String> {
let mut t_365: Arc<String>;
let mut t_366: Arc<String>;
let mut t_367: Arc<String>;
let mut t_368: Arc<String>;
let mut t_369: Arc<String>;
let mut t_370: Arc<String>;
let mut t_371: Arc<String>;
let mut t_372: Arc<String>;
let mut t_373: Arc<String>;
let mut t_374: Arc<String>;
let mut t_375: Arc<String>;
let mut t_376: Arc<String>;
let mut r_463: Arc<String>;
t_365 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2577f465();
t_366 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_362);
t_367 = __nm_cat(t_365, &*{t_366});
t_368 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b69481b();
t_369 = __nm_cat(t_367, &*{t_368});
t_370 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_363);
t_371 = __nm_cat(t_369, &*{t_370});
t_372 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdec99876();
t_373 = __nm_cat(t_371, &*{t_372});
t_374 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_364);
t_375 = __nm_cat(t_373, &*{t_374});
t_376 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_375, &*{t_376});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o10(mut v_85: Tstrata_types_RoleId, mut v_86: Arc<Vec<Tstrata_types_Permission>>) -> Arc<String> {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<dyn Fn(Tstrata_types_Permission) -> Arc<String>>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut r_463: Arc<String>;
t_87 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d33809f();
t_88 = k_strata_kernel_debug_types_RoleId_b47b78db(v_85);
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf462cd94();
t_91 = __nm_cat(t_89, &*{t_90});
t_92 = { (Arc::new(move |_a0: Tstrata_types_Permission| -> Arc<String> { k_strata_kernel_debug_types_Permission_7aeed0f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Permission) -> Arc<String>>) };
t_93 = k_strata_kernel_debug_array_c5ae3805_u(t_92, v_86);
t_94 = __nm_cat(t_91, &*{t_93});
t_95 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_94, &*{t_95});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o11(mut v_96: Tstrata_types_PolicyDef) -> Arc<String> {
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut r_463: Arc<String>;
t_97 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb8453401();
t_98 = k_strata_kernel_debug_types_PolicyDef_910aead9(v_96);
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_99, &*{t_100});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o12(mut v_101: Tstrata_types_PolicyId) -> Arc<String> {
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut r_463: Arc<String>;
t_102 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd2e41088();
t_103 = k_strata_kernel_debug_types_PolicyId_e7b0ab9a(v_101);
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_104, &*{t_105});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o13(mut v_106: Tstrata_types_WorkflowDef) -> Arc<String> {
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut r_463: Arc<String>;
t_107 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k479da1c3();
t_108 = k_strata_kernel_debug_types_WorkflowDef_b4075c49(v_106);
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_109, &*{t_110});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o14(mut v_111: Tstrata_types_WorkflowId) -> Arc<String> {
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut r_463: Arc<String>;
t_112 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke07fddf8();
t_113 = k_strata_kernel_debug_types_WorkflowId_c309540a(v_111);
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_114, &*{t_115});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o2(mut v_377: Tstrata_types_ObjectTypeId, mut v_378: Tstrata_types_FieldId, mut v_379: Tstrata_types_FieldId, mut v_380: Tstrata_types_FieldId) -> Arc<String> {
let mut t_381: Arc<String>;
let mut t_382: Arc<String>;
let mut t_383: Arc<String>;
let mut t_384: Arc<String>;
let mut t_385: Arc<String>;
let mut t_386: Arc<String>;
let mut t_387: Arc<String>;
let mut t_388: Arc<String>;
let mut t_389: Arc<String>;
let mut t_390: Arc<String>;
let mut t_391: Arc<String>;
let mut t_392: Arc<String>;
let mut t_393: Arc<String>;
let mut t_394: Arc<String>;
let mut t_395: Arc<String>;
let mut t_396: Arc<String>;
let mut r_463: Arc<String>;
t_381 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k750a1781();
t_382 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_377);
t_383 = __nm_cat(t_381, &*{t_382});
t_384 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_385 = __nm_cat(t_383, &*{t_384});
t_386 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_378);
t_387 = __nm_cat(t_385, &*{t_386});
t_388 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k22c6dcd2();
t_389 = __nm_cat(t_387, &*{t_388});
t_390 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_379);
t_391 = __nm_cat(t_389, &*{t_390});
t_392 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka6a899b8();
t_393 = __nm_cat(t_391, &*{t_392});
t_394 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_380);
t_395 = __nm_cat(t_393, &*{t_394});
t_396 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_395, &*{t_396});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o3(mut v_397: Tstrata_types_ObjectTypeId, mut v_398: Tstrata_types_FieldId, mut v_399: Tstrata_types_FieldType, mut v_400: Tstrata_types_Expr, mut v_401: Tstrata_types_Expr, mut v_402: Tstd_Option_b2614e51) -> Arc<String> {
let mut t_403: Arc<String>;
let mut t_404: Arc<String>;
let mut t_405: Arc<String>;
let mut t_406: Arc<String>;
let mut t_407: Arc<String>;
let mut t_408: Arc<String>;
let mut t_409: Arc<String>;
let mut t_410: Arc<String>;
let mut t_411: Arc<String>;
let mut t_412: Arc<String>;
let mut t_413: Arc<String>;
let mut t_414: Arc<String>;
let mut t_415: Arc<String>;
let mut t_416: Arc<String>;
let mut t_417: Arc<String>;
let mut t_418: Arc<String>;
let mut t_419: Arc<String>;
let mut t_420: Arc<String>;
let mut t_421: Arc<String>;
let mut t_422: Arc<String>;
let mut t_423: Arc<String>;
let mut t_424: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<String>>;
let mut t_425: Arc<String>;
let mut t_426: Arc<String>;
let mut t_427: Arc<String>;
let mut r_463: Arc<String>;
t_403 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5c1d01e2();
t_404 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_397);
t_405 = __nm_cat(t_403, &*{t_404});
t_406 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_407 = __nm_cat(t_405, &*{t_406});
t_408 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_398);
t_409 = __nm_cat(t_407, &*{t_408});
t_410 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k085b68da();
t_411 = __nm_cat(t_409, &*{t_410});
t_412 = k_strata_kernel_debug_types_FieldType_1c54dfc2(v_399);
t_413 = __nm_cat(t_411, &*{t_412});
t_414 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe04148e();
t_415 = __nm_cat(t_413, &*{t_414});
t_416 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_400);
t_417 = __nm_cat(t_415, &*{t_416});
t_418 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5e6a35e5();
t_419 = __nm_cat(t_417, &*{t_418});
t_420 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_401);
t_421 = __nm_cat(t_419, &*{t_420});
t_422 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k72456250();
t_423 = __nm_cat(t_421, &*{t_422});
t_424 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<String> { k_strata_kernel_debug_types_Timestamp_b0cd8496(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<String>>) };
t_425 = k_strata_kernel_debug_option_44252ed0_u(t_424, v_402);
t_426 = __nm_cat(t_423, &*{t_425});
t_427 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_426, &*{t_427});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o4(mut v_0: Tstrata_types_ObjectTypeId, mut v_1: Arc<String>) -> Arc<String> {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut r_463: Arc<String>;
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcbb5e835();
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5ee5dc16();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_str_366768f8(v_1);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_8, &*{t_9});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o5(mut v_10: Tstrata_types_ObjectTypeId, mut v_11: Tstrata_types_FieldDef) -> Arc<String> {
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut r_463: Arc<String>;
t_12 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k60daa36f();
t_13 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_10);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6(v_11);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_18, &*{t_19});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o6(mut v_50: Tstrata_types_ObjectTypeId, mut v_51: Tstrata_types_FieldId) -> Arc<String> {
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut r_463: Arc<String>;
t_52 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63e144a7();
t_53 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_50);
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_51);
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_58, &*{t_59});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o7(mut v_60: Tstrata_types_ObjectTypeId, mut v_61: Tstrata_types_ConstraintDef) -> Arc<String> {
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut r_463: Arc<String>;
t_62 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfbfaa5cb();
t_63 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_60);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k218f2f37();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5(v_61);
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_68, &*{t_69});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o8(mut v_70: Tstrata_types_ObjectTypeId, mut v_71: Tstrata_types_ConstraintId) -> Arc<String> {
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut r_463: Arc<String>;
t_72 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k95225316();
t_73 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_70);
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k218f2f37();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(v_71);
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_78, &*{t_79});
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e_o9(mut v_80: Tstrata_types_RoleDef) -> Arc<String> {
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut r_463: Arc<String>;
t_81 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbf3f7e40();
t_82 = k_strata_kernel_debug_types_RoleDef_dfcb8a77(v_80);
t_83 = __nm_cat(t_81, &*{t_82});
t_84 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_83, &*{t_84});
return r_463;
}

pub fn k_strata_kernel_debug_types_Scope_973fbf08(mut a0: Tstrata_types_Scope) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = k_strata_kernel_debug_types_Scope_973fbf08_ke3d3f0da();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = k_strata_kernel_debug_types_Scope_973fbf08_kd3a9a359();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = k_strata_kernel_debug_types_Scope_973fbf08_k3c2f228a();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_Scope_973fbf08_k3c2f228a__nm_init() -> Arc<String> {
return Arc::new(String::from("New"));
}

pub fn k_strata_kernel_debug_types_Scope_973fbf08_k3c2f228a() -> Arc<String> { __nm_konst(18003380112489422705u64, "k_strata_kernel_debug_types_Scope_973fbf08_k3c2f228a", k_strata_kernel_debug_types_Scope_973fbf08_k3c2f228a__nm_init) }

fn k_strata_kernel_debug_types_Scope_973fbf08_kd3a9a359__nm_init() -> Arc<String> {
return Arc::new(String::from("Old"));
}

pub fn k_strata_kernel_debug_types_Scope_973fbf08_kd3a9a359() -> Arc<String> { __nm_konst(8689708335728813228u64, "k_strata_kernel_debug_types_Scope_973fbf08_kd3a9a359", k_strata_kernel_debug_types_Scope_973fbf08_kd3a9a359__nm_init) }

fn k_strata_kernel_debug_types_Scope_973fbf08_ke3d3f0da__nm_init() -> Arc<String> {
return Arc::new(String::from("Record"));
}

pub fn k_strata_kernel_debug_types_Scope_973fbf08_ke3d3f0da() -> Arc<String> { __nm_konst(14861499498917179218u64, "k_strata_kernel_debug_types_Scope_973fbf08_ke3d3f0da", k_strata_kernel_debug_types_Scope_973fbf08_ke3d3f0da__nm_init) }

pub fn k_strata_kernel_debug_types_SettingId_649eb2b6(mut a0: Tstrata_types_SettingId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_SettingId_649eb2b6_k2f3d3e75();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SettingId_649eb2b6_ka373393a();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_SettingId_649eb2b6_k2f3d3e75__nm_init() -> Arc<String> {
return Arc::new(String::from("SettingId("));
}

pub fn k_strata_kernel_debug_types_SettingId_649eb2b6_k2f3d3e75() -> Arc<String> { __nm_konst(8178766824783788013u64, "k_strata_kernel_debug_types_SettingId_649eb2b6_k2f3d3e75", k_strata_kernel_debug_types_SettingId_649eb2b6_k2f3d3e75__nm_init) }

fn k_strata_kernel_debug_types_SettingId_649eb2b6_ka373393a__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_SettingId_649eb2b6_ka373393a() -> Arc<String> { __nm_konst(12463029221374396512u64, "k_strata_kernel_debug_types_SettingId_649eb2b6_ka373393a", k_strata_kernel_debug_types_SettingId_649eb2b6_ka373393a__nm_init) }

pub fn k_strata_kernel_debug_types_Shape_d236c0b5(mut a0: Tstrata_types_Shape) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Shape::C0 => {
r_0 = k_strata_kernel_debug_types_Shape_d236c0b5_kddb2c738();
}
__nm_Tstrata_types_Shape::C1 => {
r_0 = k_strata_kernel_debug_types_Shape_d236c0b5_ka7e71d68();
}
__nm_Tstrata_types_Shape::C2 => {
r_0 = k_strata_kernel_debug_types_Shape_d236c0b5_k9e6ac448();
}
__nm_Tstrata_types_Shape::C3 => {
r_0 = k_strata_kernel_debug_types_Shape_d236c0b5_k543046b6();
}
__nm_Tstrata_types_Shape::C4 => {
r_0 = k_strata_kernel_debug_types_Shape_d236c0b5_k527e497c();
}
__nm_Tstrata_types_Shape::C5 => {
r_0 = k_strata_kernel_debug_types_Shape_d236c0b5_k62526eab();
}
__nm_Tstrata_types_Shape::C6 => {
r_0 = k_strata_kernel_debug_types_Shape_d236c0b5_kee89bcb5();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_Shape_d236c0b5_k527e497c__nm_init() -> Arc<String> {
return Arc::new(String::from("Ref"));
}

pub fn k_strata_kernel_debug_types_Shape_d236c0b5_k527e497c() -> Arc<String> { __nm_konst(13432390895991988479u64, "k_strata_kernel_debug_types_Shape_d236c0b5_k527e497c", k_strata_kernel_debug_types_Shape_d236c0b5_k527e497c__nm_init) }

fn k_strata_kernel_debug_types_Shape_d236c0b5_k543046b6__nm_init() -> Arc<String> {
return Arc::new(String::from("Time"));
}

pub fn k_strata_kernel_debug_types_Shape_d236c0b5_k543046b6() -> Arc<String> { __nm_konst(7162204726248320518u64, "k_strata_kernel_debug_types_Shape_d236c0b5_k543046b6", k_strata_kernel_debug_types_Shape_d236c0b5_k543046b6__nm_init) }

fn k_strata_kernel_debug_types_Shape_d236c0b5_k62526eab__nm_init() -> Arc<String> {
return Arc::new(String::from("List"));
}

pub fn k_strata_kernel_debug_types_Shape_d236c0b5_k62526eab() -> Arc<String> { __nm_konst(18093606126574042964u64, "k_strata_kernel_debug_types_Shape_d236c0b5_k62526eab", k_strata_kernel_debug_types_Shape_d236c0b5_k62526eab__nm_init) }

fn k_strata_kernel_debug_types_Shape_d236c0b5_k9e6ac448__nm_init() -> Arc<String> {
return Arc::new(String::from("Str"));
}

pub fn k_strata_kernel_debug_types_Shape_d236c0b5_k9e6ac448() -> Arc<String> { __nm_konst(15478647482725341781u64, "k_strata_kernel_debug_types_Shape_d236c0b5_k9e6ac448", k_strata_kernel_debug_types_Shape_d236c0b5_k9e6ac448__nm_init) }

fn k_strata_kernel_debug_types_Shape_d236c0b5_ka7e71d68__nm_init() -> Arc<String> {
return Arc::new(String::from("Int"));
}

pub fn k_strata_kernel_debug_types_Shape_d236c0b5_ka7e71d68() -> Arc<String> { __nm_konst(6341313867753010699u64, "k_strata_kernel_debug_types_Shape_d236c0b5_ka7e71d68", k_strata_kernel_debug_types_Shape_d236c0b5_ka7e71d68__nm_init) }

fn k_strata_kernel_debug_types_Shape_d236c0b5_kddb2c738__nm_init() -> Arc<String> {
return Arc::new(String::from("Bool"));
}

pub fn k_strata_kernel_debug_types_Shape_d236c0b5_kddb2c738() -> Arc<String> { __nm_konst(4425465567229224202u64, "k_strata_kernel_debug_types_Shape_d236c0b5_kddb2c738", k_strata_kernel_debug_types_Shape_d236c0b5_kddb2c738__nm_init) }

fn k_strata_kernel_debug_types_Shape_d236c0b5_kee89bcb5__nm_init() -> Arc<String> {
return Arc::new(String::from("Any"));
}

pub fn k_strata_kernel_debug_types_Shape_d236c0b5_kee89bcb5() -> Arc<String> { __nm_konst(13506225059495181975u64, "k_strata_kernel_debug_types_Shape_d236c0b5_kee89bcb5", k_strata_kernel_debug_types_Shape_d236c0b5_kee89bcb5__nm_init) }

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04(mut a0: Tstrata_types_StateNeed) -> Arc<String> {
let mut r_140: Arc<String>;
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
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b();
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_StateNeed_daab0f04_kb7045581();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_1);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8();
r_140 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
let mut v_10: Tstrata_types_ObjectTypeId;
let mut v_11: Tstrata_types_FieldId;
let mut v_12: Tstrata_types_Value;
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
r_140 = k_strata_kernel_debug_types_StateNeed_daab0f04_o0(v_10, v_11, v_12);
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
let mut v_25: Tstrata_types_ObjectTypeId;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
v_25 = __f0;
t_26 = k_strata_kernel_debug_types_StateNeed_daab0f04_k1c63d79d();
t_27 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_25);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a();
r_140 = __nm_cat(t_28, &*{t_29});
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
let mut v_30: Tstrata_types_ObjectTypeId;
let mut v_31: Tstd_Option_9c2dd50d;
let mut v_32: u32;
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
r_140 = k_strata_kernel_debug_types_StateNeed_daab0f04_o1(v_30, v_31, v_32);
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
let mut v_46: Tstrata_types_ObjectTypeId;
let mut v_47: Tstd_Map_53439446;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_54: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
v_46 = __f0;
v_47 = __f1;
t_48 = k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039();
t_49 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_46);
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = k_strata_kernel_debug_types_StateNeed_daab0f04_k7e562683();
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_54 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_55 = k_strata_kernel_debug_map_44232892_u(t_53, t_54, v_47);
t_56 = __nm_cat(t_52, &*{t_55});
t_57 = k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8();
r_140 = __nm_cat(t_56, &*{t_57});
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
let mut v_58: Tstrata_types_LedgerNeed;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
v_58 = __f0;
t_59 = k_strata_kernel_debug_types_StateNeed_daab0f04_k34be87c2();
t_60 = k_strata_kernel_debug_types_LedgerNeed_f4404449(v_58);
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a();
r_140 = __nm_cat(t_61, &*{t_62});
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_63: Tstrata_types_ObjectTypeId;
let mut v_64: Tstrata_types_FieldId;
let mut v_65: Tstrata_types_IndexBound;
let mut v_66: Tstrata_types_IndexBound;
let mut v_67: u8;
let mut v_68: Tstd_Option_7793767e;
let mut v_69: u32;
v_63 = __f0;
v_64 = __f1;
v_65 = __f2;
v_66 = __f3;
v_67 = __f4;
v_68 = __f5;
v_69 = __f6;
r_140 = k_strata_kernel_debug_types_StateNeed_daab0f04_o2(v_63, v_64, v_65, v_66, v_67, v_68, v_69);
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_99: Tstrata_types_ObjectTypeId;
let mut v_100: Tstrata_types_FieldId;
let mut v_101: Tstrata_types_Value;
let mut v_102: Arc<String>;
let mut v_103: u8;
let mut v_104: Tstd_Option_7793767e;
let mut v_105: u32;
v_99 = __f0;
v_100 = __f1;
v_101 = __f2;
v_102 = __f3;
v_103 = __f4;
v_104 = __f5;
v_105 = __f6;
r_140 = k_strata_kernel_debug_types_StateNeed_daab0f04_o3(v_99, v_100, v_101, v_102, v_103, v_104, v_105);
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
let mut v_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
v_135 = __f0;
t_136 = k_strata_kernel_debug_types_StateNeed_daab0f04_k1b5f691d();
t_137 = k_strata_kernel_debug_str_366768f8(v_135);
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a();
r_140 = __nm_cat(t_138, &*{t_139});
}
_ => {
__nm_trap();
}
}
}
return r_140;
}

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ByField { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b() -> Arc<String> { __nm_konst(417058906986286097u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b", k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k1b5f691d__nm_init() -> Arc<String> {
return Arc::new(String::from("Summary("));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k1b5f691d() -> Arc<String> { __nm_konst(17421674864972624123u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k1b5f691d", k_strata_kernel_debug_types_StateNeed_daab0f04_k1b5f691d__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k1bf5e8a7__nm_init() -> Arc<String> {
return Arc::new(String::from(", lower: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k1bf5e8a7() -> Arc<String> { __nm_konst(5111091502137549604u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k1bf5e8a7", k_strata_kernel_debug_types_StateNeed_daab0f04_k1bf5e8a7__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k1c63d79d__nm_init() -> Arc<String> {
return Arc::new(String::from("AllOf("));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k1c63d79d() -> Arc<String> { __nm_konst(6429018370036417601u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k1c63d79d", k_strata_kernel_debug_types_StateNeed_daab0f04_k1c63d79d__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Record { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b() -> Arc<String> { __nm_konst(10854678509907277177u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b", k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k2cf73fa7__nm_init() -> Arc<String> {
return Arc::new(String::from(", value: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k2cf73fa7() -> Arc<String> { __nm_konst(13975249898704092549u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k2cf73fa7", k_strata_kernel_debug_types_StateNeed_daab0f04_k2cf73fa7__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("ByFields { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039() -> Arc<String> { __nm_konst(3802811524516062030u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039", k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k34be87c2__nm_init() -> Arc<String> {
return Arc::new(String::from("Ledger("));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k34be87c2() -> Arc<String> { __nm_konst(12326587067007667750u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k34be87c2", k_strata_kernel_debug_types_StateNeed_daab0f04_k34be87c2__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0__nm_init() -> Arc<String> {
return Arc::new(String::from(", limit: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0() -> Arc<String> { __nm_konst(8899439961255388601u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0", k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8__nm_init() -> Arc<String> {
return Arc::new(String::from(", field: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8() -> Arc<String> { __nm_konst(16529053613051068705u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8", k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a() -> Arc<String> { __nm_konst(17945887448600757181u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a", k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k6e490395__nm_init() -> Arc<String> {
return Arc::new(String::from(", upper: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k6e490395() -> Arc<String> { __nm_konst(12068317581678961082u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k6e490395", k_strata_kernel_debug_types_StateNeed_daab0f04_k6e490395__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PairPage { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef() -> Arc<String> { __nm_konst(10910783236681201858u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef", k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k7e562683__nm_init() -> Arc<String> {
return Arc::new(String::from(", fields: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k7e562683() -> Arc<String> { __nm_konst(9386539567977858109u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k7e562683", k_strata_kernel_debug_types_StateNeed_daab0f04_k7e562683__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8() -> Arc<String> { __nm_konst(6449157145933845118u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8", k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("IndexPage { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb() -> Arc<String> { __nm_konst(2075461701886739925u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb", k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k9b11ce8a__nm_init() -> Arc<String> {
return Arc::new(String::from(", descending: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k9b11ce8a() -> Arc<String> { __nm_konst(15432107317972106390u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_k9b11ce8a", k_strata_kernel_debug_types_StateNeed_daab0f04_k9b11ce8a__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_ka8e8420b__nm_init() -> Arc<String> {
return Arc::new(String::from(", order: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_ka8e8420b() -> Arc<String> { __nm_konst(7099819446070362315u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_ka8e8420b", k_strata_kernel_debug_types_StateNeed_daab0f04_ka8e8420b__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PageOf { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7() -> Arc<String> { __nm_konst(15462360591092439301u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7", k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e__nm_init() -> Arc<String> {
return Arc::new(String::from(", after: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e() -> Arc<String> { __nm_konst(13258038156121736359u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e", k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e__nm_init) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_kb7045581__nm_init() -> Arc<String> {
return Arc::new(String::from(", id: "));
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_kb7045581() -> Arc<String> { __nm_konst(6446999667126092432u64, "k_strata_kernel_debug_types_StateNeed_daab0f04_kb7045581", k_strata_kernel_debug_types_StateNeed_daab0f04_kb7045581__nm_init) }

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_o0(mut v_10: Tstrata_types_ObjectTypeId, mut v_11: Tstrata_types_FieldId, mut v_12: Tstrata_types_Value) -> Arc<String> {
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut r_140: Arc<String>;
t_13 = k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b();
t_14 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_10);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_11);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_debug_types_StateNeed_daab0f04_k2cf73fa7();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_debug_types_Value_e585e563(v_12);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8();
r_140 = __nm_cat(t_23, &*{t_24});
return r_140;
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_o1(mut v_30: Tstrata_types_ObjectTypeId, mut v_31: Tstd_Option_9c2dd50d, mut v_32: u32) -> Arc<String> {
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut r_140: Arc<String>;
t_33 = k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7();
t_34 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_30);
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<String> { k_strata_kernel_debug_types_RecordId_9f6053d9(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>>) };
t_39 = k_strata_kernel_debug_option_0099c69c_u(t_38, v_31);
t_40 = __nm_cat(t_37, &*{t_39});
t_41 = k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_debug_u32_b59a57a5(v_32);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8();
r_140 = __nm_cat(t_44, &*{t_45});
return r_140;
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_o2(mut v_63: Tstrata_types_ObjectTypeId, mut v_64: Tstrata_types_FieldId, mut v_65: Tstrata_types_IndexBound, mut v_66: Tstrata_types_IndexBound, mut v_67: u8, mut v_68: Tstd_Option_7793767e, mut v_69: u32) -> Arc<String> {
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut r_140: Arc<String>;
t_70 = k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb();
t_71 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_63);
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_64);
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = k_strata_kernel_debug_types_StateNeed_daab0f04_k1bf5e8a7();
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_debug_types_IndexBound_fec7ed95(v_65);
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = k_strata_kernel_debug_types_StateNeed_daab0f04_k6e490395();
t_82 = __nm_cat(t_80, &*{t_81});
t_83 = k_strata_kernel_debug_types_IndexBound_fec7ed95(v_66);
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = k_strata_kernel_debug_types_StateNeed_daab0f04_k9b11ce8a();
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = k_strata_kernel_debug_bool_a84b00b3(v_67);
t_88 = __nm_cat(t_86, &*{t_87});
t_89 = k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e();
t_90 = __nm_cat(t_88, &*{t_89});
t_91 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<String> { k_strata_kernel_debug_types_IndexPosition_a0d3e96c(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>) };
t_92 = k_strata_kernel_debug_option_f6a40fe6_u(t_91, v_68);
t_93 = __nm_cat(t_90, &*{t_92});
t_94 = k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0();
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = k_strata_kernel_debug_u32_b59a57a5(v_69);
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8();
r_140 = __nm_cat(t_97, &*{t_98});
return r_140;
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_o3(mut v_99: Tstrata_types_ObjectTypeId, mut v_100: Tstrata_types_FieldId, mut v_101: Tstrata_types_Value, mut v_102: Arc<String>, mut v_103: u8, mut v_104: Tstd_Option_7793767e, mut v_105: u32) -> Arc<String> {
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut r_140: Arc<String>;
t_106 = k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef();
t_107 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_99);
t_108 = __nm_cat(t_106, &*{t_107});
t_109 = k_strata_kernel_debug_types_StateNeed_daab0f04_k5b0055f8();
t_110 = __nm_cat(t_108, &*{t_109});
t_111 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_100);
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = k_strata_kernel_debug_types_StateNeed_daab0f04_k2cf73fa7();
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = k_strata_kernel_debug_types_Value_e585e563(v_101);
t_116 = __nm_cat(t_114, &*{t_115});
t_117 = k_strata_kernel_debug_types_StateNeed_daab0f04_ka8e8420b();
t_118 = __nm_cat(t_116, &*{t_117});
t_119 = k_strata_kernel_debug_str_366768f8(v_102);
t_120 = __nm_cat(t_118, &*{t_119});
t_121 = k_strata_kernel_debug_types_StateNeed_daab0f04_k9b11ce8a();
t_122 = __nm_cat(t_120, &*{t_121});
t_123 = k_strata_kernel_debug_bool_a84b00b3(v_103);
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = k_strata_kernel_debug_types_StateNeed_daab0f04_kb5d3e78e();
t_126 = __nm_cat(t_124, &*{t_125});
t_127 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<String> { k_strata_kernel_debug_types_IndexPosition_a0d3e96c(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>) };
t_128 = k_strata_kernel_debug_option_f6a40fe6_u(t_127, v_104);
t_129 = __nm_cat(t_126, &*{t_128});
t_130 = k_strata_kernel_debug_types_StateNeed_daab0f04_k4393d9e0();
t_131 = __nm_cat(t_129, &*{t_130});
t_132 = k_strata_kernel_debug_u32_b59a57a5(v_105);
t_133 = __nm_cat(t_131, &*{t_132});
t_134 = k_strata_kernel_debug_types_StateNeed_daab0f04_k812dcac8();
r_140 = __nm_cat(t_133, &*{t_134});
return r_140;
}

pub fn k_strata_kernel_debug_types_SummaryDecl_c77b88c6(mut a0: Tstrata_types_SummaryDecl) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<String>>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<dyn Fn(u32) -> Arc<String>>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
t_0 = k_strata_kernel_debug_types_SummaryDecl_c77b88c6_kba5c7683();
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<String> { k_strata_kernel_debug_types_RoleId_b47b78db(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<String>>) };
t_2 = k_strata_kernel_debug_set_9a013951_u(t_1, a0.f_0);
t_3 = __nm_cat(t_0, &*{t_2});
t_4 = k_strata_kernel_debug_types_SummaryDecl_c77b88c6_k5cdc0161();
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = { (Arc::new(move |_a0: u32| -> Arc<String> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<String>>) };
t_7 = k_strata_kernel_debug_option_20a64c27_u(t_6, a0.f_1);
t_8 = __nm_cat(t_5, &*{t_7});
t_9 = k_strata_kernel_debug_types_SummaryDecl_c77b88c6_k15074b0b();
return __nm_cat(t_8, &*{t_9});
}

fn k_strata_kernel_debug_types_SummaryDecl_c77b88c6_k15074b0b__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_SummaryDecl_c77b88c6_k15074b0b() -> Arc<String> { __nm_konst(17062035843924401553u64, "k_strata_kernel_debug_types_SummaryDecl_c77b88c6_k15074b0b", k_strata_kernel_debug_types_SummaryDecl_c77b88c6_k15074b0b__nm_init) }

fn k_strata_kernel_debug_types_SummaryDecl_c77b88c6_k5cdc0161__nm_init() -> Arc<String> {
return Arc::new(String::from(", fan_out: "));
}

pub fn k_strata_kernel_debug_types_SummaryDecl_c77b88c6_k5cdc0161() -> Arc<String> { __nm_konst(10607484040803310726u64, "k_strata_kernel_debug_types_SummaryDecl_c77b88c6_k5cdc0161", k_strata_kernel_debug_types_SummaryDecl_c77b88c6_k5cdc0161__nm_init) }

fn k_strata_kernel_debug_types_SummaryDecl_c77b88c6_kba5c7683__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SummaryDecl { ")), &*{Arc::new(String::from("audience: "))});
}

pub fn k_strata_kernel_debug_types_SummaryDecl_c77b88c6_kba5c7683() -> Arc<String> { __nm_konst(2789735599515128822u64, "k_strata_kernel_debug_types_SummaryDecl_c77b88c6_kba5c7683", k_strata_kernel_debug_types_SummaryDecl_c77b88c6_kba5c7683__nm_init) }

pub fn k_strata_kernel_debug_types_TenantOperatio_84b3e754(mut a0: Tstrata_types_TenantOperationId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_TenantOperatio_84b3e754_kef0a058d();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TenantOperatio_84b3e754_kb3105684();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_TenantOperatio_84b3e754_kb3105684__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_84b3e754_kb3105684() -> Arc<String> { __nm_konst(6854902832711473250u64, "k_strata_kernel_debug_types_TenantOperatio_84b3e754_kb3105684", k_strata_kernel_debug_types_TenantOperatio_84b3e754_kb3105684__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_84b3e754_kef0a058d__nm_init() -> Arc<String> {
return Arc::new(String::from("TenantOperationId("));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_84b3e754_kef0a058d() -> Arc<String> { __nm_konst(6472063552664671583u64, "k_strata_kernel_debug_types_TenantOperatio_84b3e754_kef0a058d", k_strata_kernel_debug_types_TenantOperatio_84b3e754_kef0a058d__nm_init) }

pub fn k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6(mut a0: Tstrata_types_TimeBucketUnit) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TimeBucketUnit::C0 => {
r_0 = k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_k1ba654d6();
}
__nm_Tstrata_types_TimeBucketUnit::C1 => {
r_0 = k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_kb8335b40();
}
__nm_Tstrata_types_TimeBucketUnit::C2 => {
r_0 = k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_k2de92dbd();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_k1ba654d6__nm_init() -> Arc<String> {
return Arc::new(String::from("Day"));
}

pub fn k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_k1ba654d6() -> Arc<String> { __nm_konst(16719192852378978813u64, "k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_k1ba654d6", k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_k1ba654d6__nm_init) }

fn k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_k2de92dbd__nm_init() -> Arc<String> {
return Arc::new(String::from("Month"));
}

pub fn k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_k2de92dbd() -> Arc<String> { __nm_konst(2472396170962375517u64, "k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_k2de92dbd", k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_k2de92dbd__nm_init) }

fn k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_kb8335b40__nm_init() -> Arc<String> {
return Arc::new(String::from("Week"));
}

pub fn k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_kb8335b40() -> Arc<String> { __nm_konst(1538521831309071642u64, "k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_kb8335b40", k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6_kb8335b40__nm_init) }

pub fn k_strata_kernel_debug_types_TimeBucket_51cc12f1(mut a0: Tstrata_types_TimeBucket) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(i64) -> Arc<String>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<dyn Fn(u32) -> Arc<String>>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
t_0 = k_strata_kernel_debug_types_TimeBucket_51cc12f1_kcc7cf942();
t_1 = k_strata_kernel_debug_types_TimeBucketUnit_dd20a0f6(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TimeBucket_51cc12f1_k7e3f39e9();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: i64| -> Arc<String> { k_strata_kernel_debug_i64_83d260ae(_a0) }) as Arc<dyn Fn(i64) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_538d709b_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_TimeBucket_51cc12f1_k5909a6d3();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = { (Arc::new(move |_a0: u32| -> Arc<String> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<String>>) };
t_11 = k_strata_kernel_debug_option_20a64c27_u(t_10, a0.f_2);
t_12 = __nm_cat(t_9, &*{t_11});
t_13 = k_strata_kernel_debug_types_TimeBucket_51cc12f1_k42e43485();
return __nm_cat(t_12, &*{t_13});
}

fn k_strata_kernel_debug_types_TimeBucket_51cc12f1_k42e43485__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TimeBucket_51cc12f1_k42e43485() -> Arc<String> { __nm_konst(8166161793443998957u64, "k_strata_kernel_debug_types_TimeBucket_51cc12f1_k42e43485", k_strata_kernel_debug_types_TimeBucket_51cc12f1_k42e43485__nm_init) }

fn k_strata_kernel_debug_types_TimeBucket_51cc12f1_k5909a6d3__nm_init() -> Arc<String> {
return Arc::new(String::from(", week_start: "));
}

pub fn k_strata_kernel_debug_types_TimeBucket_51cc12f1_k5909a6d3() -> Arc<String> { __nm_konst(3832318530504838966u64, "k_strata_kernel_debug_types_TimeBucket_51cc12f1_k5909a6d3", k_strata_kernel_debug_types_TimeBucket_51cc12f1_k5909a6d3__nm_init) }

fn k_strata_kernel_debug_types_TimeBucket_51cc12f1_k7e3f39e9__nm_init() -> Arc<String> {
return Arc::new(String::from(", offset_minutes: "));
}

pub fn k_strata_kernel_debug_types_TimeBucket_51cc12f1_k7e3f39e9() -> Arc<String> { __nm_konst(15808472402254955643u64, "k_strata_kernel_debug_types_TimeBucket_51cc12f1_k7e3f39e9", k_strata_kernel_debug_types_TimeBucket_51cc12f1_k7e3f39e9__nm_init) }

fn k_strata_kernel_debug_types_TimeBucket_51cc12f1_kcc7cf942__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("TimeBucket { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_TimeBucket_51cc12f1_kcc7cf942() -> Arc<String> { __nm_konst(1623524338203008514u64, "k_strata_kernel_debug_types_TimeBucket_51cc12f1_kcc7cf942", k_strata_kernel_debug_types_TimeBucket_51cc12f1_kcc7cf942__nm_init) }

pub fn k_strata_kernel_debug_types_Timestamp_b0cd8496(mut a0: Tstrata_types_Timestamp) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_Timestamp_b0cd8496_k8d719563();
t_1 = k_strata_kernel_debug_i64_83d260ae(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_Timestamp_b0cd8496_k7d564b7d();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_Timestamp_b0cd8496_k7d564b7d__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_Timestamp_b0cd8496_k7d564b7d() -> Arc<String> { __nm_konst(990828779761766841u64, "k_strata_kernel_debug_types_Timestamp_b0cd8496_k7d564b7d", k_strata_kernel_debug_types_Timestamp_b0cd8496_k7d564b7d__nm_init) }

fn k_strata_kernel_debug_types_Timestamp_b0cd8496_k8d719563__nm_init() -> Arc<String> {
return Arc::new(String::from("Timestamp("));
}

pub fn k_strata_kernel_debug_types_Timestamp_b0cd8496_k8d719563() -> Arc<String> { __nm_konst(10268705152081024252u64, "k_strata_kernel_debug_types_Timestamp_b0cd8496_k8d719563", k_strata_kernel_debug_types_Timestamp_b0cd8496_k8d719563__nm_init) }

pub fn k_strata_kernel_debug_types_TreeDef_e356ef60(mut a0: Tstrata_types_TreeDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_0 = k_strata_kernel_debug_types_TreeDef_e356ef60_kd2edac8b();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TreeDef_e356ef60_k4ac5d87a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_TreeDef_e356ef60_ke2e65af9();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_u32_b59a57a5(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_TreeDef_e356ef60_k12d6f90d();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_TreeDef_e356ef60_k12d6f90d__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TreeDef_e356ef60_k12d6f90d() -> Arc<String> { __nm_konst(15374068183505106202u64, "k_strata_kernel_debug_types_TreeDef_e356ef60_k12d6f90d", k_strata_kernel_debug_types_TreeDef_e356ef60_k12d6f90d__nm_init) }

fn k_strata_kernel_debug_types_TreeDef_e356ef60_k4ac5d87a__nm_init() -> Arc<String> {
return Arc::new(String::from(", root: "));
}

pub fn k_strata_kernel_debug_types_TreeDef_e356ef60_k4ac5d87a() -> Arc<String> { __nm_konst(15780307506665853765u64, "k_strata_kernel_debug_types_TreeDef_e356ef60_k4ac5d87a", k_strata_kernel_debug_types_TreeDef_e356ef60_k4ac5d87a__nm_init) }

fn k_strata_kernel_debug_types_TreeDef_e356ef60_kd2edac8b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("TreeDef { ")), &*{Arc::new(String::from("via: "))});
}

pub fn k_strata_kernel_debug_types_TreeDef_e356ef60_kd2edac8b() -> Arc<String> { __nm_konst(6880727291014848017u64, "k_strata_kernel_debug_types_TreeDef_e356ef60_kd2edac8b", k_strata_kernel_debug_types_TreeDef_e356ef60_kd2edac8b__nm_init) }

fn k_strata_kernel_debug_types_TreeDef_e356ef60_ke2e65af9__nm_init() -> Arc<String> {
return Arc::new(String::from(", max_depth: "));
}

pub fn k_strata_kernel_debug_types_TreeDef_e356ef60_ke2e65af9() -> Arc<String> { __nm_konst(14294511134218089002u64, "k_strata_kernel_debug_types_TreeDef_e356ef60_ke2e65af9", k_strata_kernel_debug_types_TreeDef_e356ef60_ke2e65af9__nm_init) }

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a(mut a0: Tstrata_types_UiDisplayType) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiDisplayType::C0 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k42e87d76();
}
__nm_Tstrata_types_UiDisplayType::C1 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k36c1bc1b();
}
__nm_Tstrata_types_UiDisplayType::C2 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd26ac09e();
}
__nm_Tstrata_types_UiDisplayType::C3 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k9bf31a96();
}
__nm_Tstrata_types_UiDisplayType::C4 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k725ea14a();
}
__nm_Tstrata_types_UiDisplayType::C5 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k5b8b524c();
}
__nm_Tstrata_types_UiDisplayType::C6 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k4844ab38();
}
__nm_Tstrata_types_UiDisplayType::C7 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k003edb95();
}
__nm_Tstrata_types_UiDisplayType::C8 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd739bba0();
}
__nm_Tstrata_types_UiDisplayType::C9 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf8c10d7f();
}
__nm_Tstrata_types_UiDisplayType::C10 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k22b790e5();
}
__nm_Tstrata_types_UiDisplayType::C11 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kb54af189();
}
__nm_Tstrata_types_UiDisplayType::C12 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k167eaacc();
}
__nm_Tstrata_types_UiDisplayType::C13 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k368c4d5d();
}
__nm_Tstrata_types_UiDisplayType::C14 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd545d329();
}
__nm_Tstrata_types_UiDisplayType::C15 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k839848d3();
}
__nm_Tstrata_types_UiDisplayType::C16 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf9b9d5aa();
}
__nm_Tstrata_types_UiDisplayType::C17 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k1b90527a();
}
__nm_Tstrata_types_UiDisplayType::C18 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf34e6d7c();
}
__nm_Tstrata_types_UiDisplayType::C19 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k1af85ea9();
}
__nm_Tstrata_types_UiDisplayType::C20 => {
r_0 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kb3224297();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k003edb95__nm_init() -> Arc<String> {
return Arc::new(String::from("Money"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k003edb95() -> Arc<String> { __nm_konst(11052615752182609680u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k003edb95", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k003edb95__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k167eaacc__nm_init() -> Arc<String> {
return Arc::new(String::from("Person"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k167eaacc() -> Arc<String> { __nm_konst(9330398588736405282u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k167eaacc", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k167eaacc__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k1af85ea9__nm_init() -> Arc<String> {
return Arc::new(String::from("Email"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k1af85ea9() -> Arc<String> { __nm_konst(15909768824759762965u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k1af85ea9", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k1af85ea9__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k1b90527a__nm_init() -> Arc<String> {
return Arc::new(String::from("Media"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k1b90527a() -> Arc<String> { __nm_konst(6735042136649549702u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k1b90527a", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k1b90527a__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k22b790e5__nm_init() -> Arc<String> {
return Arc::new(String::from("Status"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k22b790e5() -> Arc<String> { __nm_konst(11929557120237425593u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k22b790e5", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k22b790e5__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k368c4d5d__nm_init() -> Arc<String> {
return Arc::new(String::from("Reference"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k368c4d5d() -> Arc<String> { __nm_konst(7619590160016959423u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k368c4d5d", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k368c4d5d__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k36c1bc1b__nm_init() -> Arc<String> {
return Arc::new(String::from("RichText"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k36c1bc1b() -> Arc<String> { __nm_konst(16996165748183794072u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k36c1bc1b", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k36c1bc1b__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k42e87d76__nm_init() -> Arc<String> {
return Arc::new(String::from("Text"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k42e87d76() -> Arc<String> { __nm_konst(10869134155505614605u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k42e87d76", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k42e87d76__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k4844ab38__nm_init() -> Arc<String> {
return Arc::new(String::from("Number"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k4844ab38() -> Arc<String> { __nm_konst(11811454961490272226u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k4844ab38", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k4844ab38__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k5b8b524c__nm_init() -> Arc<String> {
return Arc::new(String::from("Count"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k5b8b524c() -> Arc<String> { __nm_konst(5225239685286577661u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k5b8b524c", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k5b8b524c__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k725ea14a__nm_init() -> Arc<String> {
return Arc::new(String::from("Duration"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k725ea14a() -> Arc<String> { __nm_konst(6025894268734496182u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k725ea14a", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k725ea14a__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k839848d3__nm_init() -> Arc<String> {
return Arc::new(String::from("Tags"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k839848d3() -> Arc<String> { __nm_konst(11142861183425493514u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k839848d3", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k839848d3__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k9bf31a96__nm_init() -> Arc<String> {
return Arc::new(String::from("Date"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k9bf31a96() -> Arc<String> { __nm_konst(10198509016763235677u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k9bf31a96", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_k9bf31a96__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kb3224297__nm_init() -> Arc<String> {
return Arc::new(String::from("Code"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kb3224297() -> Arc<String> { __nm_konst(10576340749620584757u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kb3224297", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kb3224297__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kb54af189__nm_init() -> Arc<String> {
return Arc::new(String::from("Choice"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kb54af189() -> Arc<String> { __nm_konst(16698823776502638668u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kb54af189", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kb54af189__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd26ac09e__nm_init() -> Arc<String> {
return Arc::new(String::from("Datetime"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd26ac09e() -> Arc<String> { __nm_konst(10542190568127239278u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd26ac09e", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd26ac09e__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd545d329__nm_init() -> Arc<String> {
return Arc::new(String::from("References"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd545d329() -> Arc<String> { __nm_konst(10945225980038313621u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd545d329", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd545d329__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd739bba0__nm_init() -> Arc<String> {
return Arc::new(String::from("Percent"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd739bba0() -> Arc<String> { __nm_konst(14664190440136169667u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd739bba0", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kd739bba0__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf34e6d7c__nm_init() -> Arc<String> {
return Arc::new(String::from("Url"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf34e6d7c() -> Arc<String> { __nm_konst(1089585991453216724u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf34e6d7c", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf34e6d7c__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf8c10d7f__nm_init() -> Arc<String> {
return Arc::new(String::from("Boolean"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf8c10d7f() -> Arc<String> { __nm_konst(17935265026618262667u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf8c10d7f", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf8c10d7f__nm_init) }

fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf9b9d5aa__nm_init() -> Arc<String> {
return Arc::new(String::from("Language"));
}

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf9b9d5aa() -> Arc<String> { __nm_konst(18195073288334653724u64, "k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf9b9d5aa", k_strata_kernel_debug_types_UiDisplayType_3bb9891a_kf9b9d5aa__nm_init) }

pub fn k_strata_kernel_debug_types_Uuid_92683a93(mut a0: Tstrata_types_Uuid) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_debug_types_Value_e585e563(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut r_31: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_31 = k_strata_kernel_debug_types_Value_e585e563_kc2c2def6();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_0: u8;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_Value_e585e563_kb5d94da3();
t_2 = k_strata_kernel_debug_bool_a84b00b3(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_5: i64;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_Value_e585e563_k05d55120();
t_7 = k_strata_kernel_debug_i64_83d260ae(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_debug_types_Value_e585e563_ke9752282();
t_12 = k_strata_kernel_debug_str_366768f8(v_10);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_13, &*{t_14});
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_15: i64;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
v_15 = __f0;
t_16 = k_strata_kernel_debug_types_Value_e585e563_k7861fda8();
t_17 = k_strata_kernel_debug_i64_83d260ae(v_15);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_18, &*{t_19});
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_20: Tstrata_types_RecordId;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
v_20 = __f0;
t_21 = k_strata_kernel_debug_types_Value_e585e563_kafb2c3b0();
t_22 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_20);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_23, &*{t_24});
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_25: Arc<Vec<Tstrata_types_Value>>;
let mut t_26: Arc<String>;
let mut t_27: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
v_25 = __f0;
t_26 = k_strata_kernel_debug_types_Value_e585e563_k6dda0392();
t_27 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_28 = k_strata_kernel_debug_array_0944478f_u(t_27, v_25);
t_29 = __nm_cat(t_26, &*{t_28});
t_30 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_29, &*{t_30});
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

fn k_strata_kernel_debug_types_Value_e585e563_k05d55120__nm_init() -> Arc<String> {
return Arc::new(String::from("Int("));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_k05d55120() -> Arc<String> { __nm_konst(18408420473460462148u64, "k_strata_kernel_debug_types_Value_e585e563_k05d55120", k_strata_kernel_debug_types_Value_e585e563_k05d55120__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_k6dda0392__nm_init() -> Arc<String> {
return Arc::new(String::from("List("));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_k6dda0392() -> Arc<String> { __nm_konst(13675521136250700453u64, "k_strata_kernel_debug_types_Value_e585e563_k6dda0392", k_strata_kernel_debug_types_Value_e585e563_k6dda0392__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_k7861fda8__nm_init() -> Arc<String> {
return Arc::new(String::from("Time("));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_k7861fda8() -> Arc<String> { __nm_konst(3626239566581341737u64, "k_strata_kernel_debug_types_Value_e585e563_k7861fda8", k_strata_kernel_debug_types_Value_e585e563_k7861fda8__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_k8191c9e1__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_k8191c9e1() -> Arc<String> { __nm_konst(17841665939138509093u64, "k_strata_kernel_debug_types_Value_e585e563_k8191c9e1", k_strata_kernel_debug_types_Value_e585e563_k8191c9e1__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_kafb2c3b0__nm_init() -> Arc<String> {
return Arc::new(String::from("Ref("));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_kafb2c3b0() -> Arc<String> { __nm_konst(13627449567003527397u64, "k_strata_kernel_debug_types_Value_e585e563_kafb2c3b0", k_strata_kernel_debug_types_Value_e585e563_kafb2c3b0__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_kb5d94da3__nm_init() -> Arc<String> {
return Arc::new(String::from("Bool("));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_kb5d94da3() -> Arc<String> { __nm_konst(7171547451215124650u64, "k_strata_kernel_debug_types_Value_e585e563_kb5d94da3", k_strata_kernel_debug_types_Value_e585e563_kb5d94da3__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_kc2c2def6__nm_init() -> Arc<String> {
return Arc::new(String::from("Null"));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_kc2c2def6() -> Arc<String> { __nm_konst(6920526780802805552u64, "k_strata_kernel_debug_types_Value_e585e563_kc2c2def6", k_strata_kernel_debug_types_Value_e585e563_kc2c2def6__nm_init) }

fn k_strata_kernel_debug_types_Value_e585e563_ke9752282__nm_init() -> Arc<String> {
return Arc::new(String::from("Str("));
}

pub fn k_strata_kernel_debug_types_Value_e585e563_ke9752282() -> Arc<String> { __nm_konst(3974116609961072768u64, "k_strata_kernel_debug_types_Value_e585e563_ke9752282", k_strata_kernel_debug_types_Value_e585e563_ke9752282__nm_init) }

pub fn k_strata_kernel_debug_types_WorkflowDef_b4075c49(mut a0: Tstrata_types_WorkflowDef) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<String>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_0 = k_strata_kernel_debug_types_WorkflowDef_b4075c49_kbe6a2427();
t_1 = k_strata_kernel_debug_types_WorkflowId_c309540a(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_WorkflowDef_b4075c49_kc7b70e29();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_WorkflowDef_b4075c49_k443e9dab();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_WorkflowDef_b4075c49_kd6abda4d();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_set_21f093e8_u(t_13, a0.f_3);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_kernel_debug_types_WorkflowDef_b4075c49_k06e61e15();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = { (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> Arc<String> { k_strata_kernel_debug_types_WorkflowTransi_30c81d06(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> Arc<String>>) };
t_19 = k_strata_kernel_debug_array_01dc73ff_u(t_18, a0.f_4);
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = k_strata_kernel_debug_types_WorkflowDef_b4075c49_ke86e9975();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_types_WorkflowDef_b4075c49_k06e61e15__nm_init() -> Arc<String> {
return Arc::new(String::from(", transitions: "));
}

pub fn k_strata_kernel_debug_types_WorkflowDef_b4075c49_k06e61e15() -> Arc<String> { __nm_konst(3396405556106348311u64, "k_strata_kernel_debug_types_WorkflowDef_b4075c49_k06e61e15", k_strata_kernel_debug_types_WorkflowDef_b4075c49_k06e61e15__nm_init) }

fn k_strata_kernel_debug_types_WorkflowDef_b4075c49_k443e9dab__nm_init() -> Arc<String> {
return Arc::new(String::from(", field: "));
}

pub fn k_strata_kernel_debug_types_WorkflowDef_b4075c49_k443e9dab() -> Arc<String> { __nm_konst(11164496411901344848u64, "k_strata_kernel_debug_types_WorkflowDef_b4075c49_k443e9dab", k_strata_kernel_debug_types_WorkflowDef_b4075c49_k443e9dab__nm_init) }

fn k_strata_kernel_debug_types_WorkflowDef_b4075c49_kbe6a2427__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("WorkflowDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_WorkflowDef_b4075c49_kbe6a2427() -> Arc<String> { __nm_konst(14514004298734826153u64, "k_strata_kernel_debug_types_WorkflowDef_b4075c49_kbe6a2427", k_strata_kernel_debug_types_WorkflowDef_b4075c49_kbe6a2427__nm_init) }

fn k_strata_kernel_debug_types_WorkflowDef_b4075c49_kc7b70e29__nm_init() -> Arc<String> {
return Arc::new(String::from(", object: "));
}

pub fn k_strata_kernel_debug_types_WorkflowDef_b4075c49_kc7b70e29() -> Arc<String> { __nm_konst(10358141050101550409u64, "k_strata_kernel_debug_types_WorkflowDef_b4075c49_kc7b70e29", k_strata_kernel_debug_types_WorkflowDef_b4075c49_kc7b70e29__nm_init) }

fn k_strata_kernel_debug_types_WorkflowDef_b4075c49_kd6abda4d__nm_init() -> Arc<String> {
return Arc::new(String::from(", initial: "));
}

pub fn k_strata_kernel_debug_types_WorkflowDef_b4075c49_kd6abda4d() -> Arc<String> { __nm_konst(7374776823365518855u64, "k_strata_kernel_debug_types_WorkflowDef_b4075c49_kd6abda4d", k_strata_kernel_debug_types_WorkflowDef_b4075c49_kd6abda4d__nm_init) }

fn k_strata_kernel_debug_types_WorkflowDef_b4075c49_ke86e9975__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_WorkflowDef_b4075c49_ke86e9975() -> Arc<String> { __nm_konst(17876241182202647122u64, "k_strata_kernel_debug_types_WorkflowDef_b4075c49_ke86e9975", k_strata_kernel_debug_types_WorkflowDef_b4075c49_ke86e9975__nm_init) }

pub fn k_strata_kernel_debug_types_WorkflowId_c309540a(mut a0: Tstrata_types_WorkflowId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_debug_types_WorkflowId_c309540a_k5912e12e();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_WorkflowId_c309540a_k0f8ce534();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_WorkflowId_c309540a_k0f8ce534__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_WorkflowId_c309540a_k0f8ce534() -> Arc<String> { __nm_konst(7531809126354608883u64, "k_strata_kernel_debug_types_WorkflowId_c309540a_k0f8ce534", k_strata_kernel_debug_types_WorkflowId_c309540a_k0f8ce534__nm_init) }

fn k_strata_kernel_debug_types_WorkflowId_c309540a_k5912e12e__nm_init() -> Arc<String> {
return Arc::new(String::from("WorkflowId("));
}

pub fn k_strata_kernel_debug_types_WorkflowId_c309540a_k5912e12e() -> Arc<String> { __nm_konst(2877671438124081882u64, "k_strata_kernel_debug_types_WorkflowId_c309540a_k5912e12e", k_strata_kernel_debug_types_WorkflowId_c309540a_k5912e12e__nm_init) }

pub fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06(mut a0: Tstrata_types_WorkflowTransition) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_19: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
t_0 = k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k5feb8d8c();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k44c9a87d();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_WorkflowTransi_30c81d06_kacc3353c();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k49f1d6c6();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_option_1f5f57a2_u(t_13, a0.f_3);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k43e7d8ee();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_20 = k_strata_kernel_debug_map_dd8188b6_u(t_18, t_19, a0.f_4);
t_21 = __nm_cat(t_17, &*{t_20});
t_22 = k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k85ad337a();
return __nm_cat(t_21, &*{t_22});
}

fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k43e7d8ee__nm_init() -> Arc<String> {
return Arc::new(String::from(", set: "));
}

pub fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k43e7d8ee() -> Arc<String> { __nm_konst(1000424502942226606u64, "k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k43e7d8ee", k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k43e7d8ee__nm_init) }

fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k44c9a87d__nm_init() -> Arc<String> {
return Arc::new(String::from(", from: "));
}

pub fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k44c9a87d() -> Arc<String> { __nm_konst(17306330819145799929u64, "k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k44c9a87d", k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k44c9a87d__nm_init) }

fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k49f1d6c6__nm_init() -> Arc<String> {
return Arc::new(String::from(", guard: "));
}

pub fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k49f1d6c6() -> Arc<String> { __nm_konst(14963713695148351746u64, "k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k49f1d6c6", k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k49f1d6c6__nm_init) }

fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k5feb8d8c__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("WorkflowTransition { ")), &*{Arc::new(String::from("name: "))});
}

pub fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k5feb8d8c() -> Arc<String> { __nm_konst(2429025934069779800u64, "k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k5feb8d8c", k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k5feb8d8c__nm_init) }

fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k85ad337a__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k85ad337a() -> Arc<String> { __nm_konst(2734246576075783222u64, "k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k85ad337a", k_strata_kernel_debug_types_WorkflowTransi_30c81d06_k85ad337a__nm_init) }

fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06_kacc3353c__nm_init() -> Arc<String> {
return Arc::new(String::from(", to: "));
}

pub fn k_strata_kernel_debug_types_WorkflowTransi_30c81d06_kacc3353c() -> Arc<String> { __nm_konst(3877656583036180298u64, "k_strata_kernel_debug_types_WorkflowTransi_30c81d06_kacc3353c", k_strata_kernel_debug_types_WorkflowTransi_30c81d06_kacc3353c__nm_init) }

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
let mut r_24: Arc<String>;
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_24 = __nm_cat(a3, &*{a2});
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Arc<Vec<Big>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_10: u64;
let mut t_11: u64;
let mut t_23: Arc<String>;
t_3 = Big::S(0i64);
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = k_std_array_range_b5e8a0dd_u(t_3, t_4);
t_6 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k35ef7235();
t_7 = __nm_cat(a3, &*{t_6});
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_5.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.write_joined");
let mut t_9: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Big;
let mut t_21: Tstrata_types_Expr;
let mut t_22: Arc<String>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_5[__nm_ix(t_10)].clone();
t_13 = Big::S(0i64);
t_14 = __nm_beq(t_9.clone(), t_13);
if (t_14) != 0 {
r_18 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_kd2cc295d();
} else {
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_15 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k4696a280();
t_16 = __nm_cat(t_15, &*{a1.clone()});
t_17 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k4696a280();
r_18 = __nm_cat(t_16, &*{t_17});
}
t_19 = __nm_cat(t_8, &*{r_18});
t_20 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_9.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.write_joined", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = a0[__nm_ix(((__nm_btos(t_9)) as u64))].clone();
t_22 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_21);
t_8 = __nm_cat(t_19, &*{t_22});
t_10 = (t_10).wrapping_add(1u64);
}
t_23 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k2c5e80d3();
r_24 = __nm_cat(t_8, &*{t_23});
}
return r_24;
}

fn k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k2c5e80d3__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k2c5e80d3() -> Arc<String> { __nm_konst(2677644066435552162u64, "k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k2c5e80d3", k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k2c5e80d3__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k35ef7235__nm_init() -> Arc<String> {
return Arc::new(String::from("("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k35ef7235() -> Arc<String> { __nm_konst(798863027027832213u64, "k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k35ef7235", k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k35ef7235__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k4696a280__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k4696a280() -> Arc<String> { __nm_konst(1545097341677047106u64, "k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k4696a280", k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_k4696a280__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_kd2cc295d__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_kd2cc295d() -> Arc<String> { __nm_konst(18296129689549261494u64, "k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_kd2cc295d", k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u_kd2cc295d__nm_init) }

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
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2() -> Tstrata_types_Result_862bda5f { __nm_konst(15304146257517717985u64, "k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2", k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_26aca3c2(mut a0: Arc<String>) -> u8 {
let mut x_0: Arc<Vec<Arc<String>>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_7: u8;
x_0 = k_std_str_graphemes_7bbe3377(a0);
t_1 = __nm_bofu((((x_0.len() as u64)) as u128));
t_2 = Big::S(1i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Arc<String>;
t_4 = Big::S(0i64);
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_ble(t_5, t_4.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_6 = {x_0}[__nm_ix(((__nm_btos(t_4)) as u64))].clone();
r_7 = k_strata_kernel_model_core_tenant_rule_lan_3550992f(t_6);
} else {
r_7 = 0u8;
}
return r_7;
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
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595() -> Tstrata_types_Result_862bda5f { __nm_konst(13024701108705582506u64, "k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595", k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_34350459(mut a0: Tstd_Option_2ae9e396) -> u8 {
let mut r_17: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_17 = 0u8;
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_0: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut r_16: u8;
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
t_8 = __nm_seq(&*{t_4}, &*{v_1.clone()});
t_3 = ((t_3) | (t_8));
t_5 = (t_5).wrapping_add(1u64);
}
r_16 = ((t_3) ^ (1u8));
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
let mut v_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: u8;
let mut t_14: Arc<String>;
let mut t_15: u8;
v_11 = __f0;
t_12 = k_strata_kernel_model_core_tenant_rule_lan_34350459_kb3c6bb6a();
t_13 = __nm_seq(&*{v_11.clone()}, &*{t_12});
t_14 = k_strata_kernel_model_core_tenant_rule_lan_34350459_k154f1385();
t_15 = __nm_seq(&*{v_11}, &*{t_14});
r_16 = ((t_13) | (t_15));
}
_ => {
r_16 = 1u8;
}
}
}
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_strata_kernel_model_core_tenant_rule_lan_34350459_k0f9d5bf4__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("or")); __nm_push("strata.kernel.model_core.tenant_rule_language.ends_operand", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("and")); __nm_push("strata.kernel.model_core.tenant_rule_language.ends_operand", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("not")); __nm_push("strata.kernel.model_core.tenant_rule_language.ends_operand", &mut __t, __v); __t };
return { let mut __t = t_3; let __v = Arc::new(String::from("in")); __nm_push("strata.kernel.model_core.tenant_rule_language.ends_operand", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_34350459_k0f9d5bf4() -> Arc<Vec<Arc<String>>> { __nm_konst(5662384375873674134u64, "k_strata_kernel_model_core_tenant_rule_lan_34350459_k0f9d5bf4", k_strata_kernel_model_core_tenant_rule_lan_34350459_k0f9d5bf4__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_34350459_k154f1385__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_34350459_k154f1385() -> Arc<String> { __nm_konst(16875789948679201481u64, "k_strata_kernel_model_core_tenant_rule_lan_34350459_k154f1385", k_strata_kernel_model_core_tenant_rule_lan_34350459_k154f1385__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_34350459_kb3c6bb6a__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_34350459_kb3c6bb6a() -> Arc<String> { __nm_konst(5773041505187608067u64, "k_strata_kernel_model_core_tenant_rule_lan_34350459_kb3c6bb6a", k_strata_kernel_model_core_tenant_rule_lan_34350459_kb3c6bb6a__nm_init) }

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

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983() -> Arc<Vec<u32>> { __nm_konst(8829087171209369275u64, "k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983", k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d__nm_init() -> Tstd_Tuple2_ae8f356c {
let mut t_0: Arc<Vec<Arc<Vec<u32>>>>;
let mut t_1: Arc<Vec<u32>>;
t_0 = Arc::new(Vec::<Arc<Vec<u32>>>::new());
t_1 = Arc::new(Vec::<u32>::new());
return Tstd_Tuple2_ae8f356c { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d() -> Tstd_Tuple2_ae8f356c { __nm_konst(17430654928750364829u64, "k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d", k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d__nm_init) }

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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_149 = a0[__nm_ix(((__nm_btos(t_147)) as u64))].clone();
t_150 = Big::S(1i64);
x_151 = __nm_bsub(x_144, t_150);
t_152 = Big::S(1i64);
t_153 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_152.clone(), Big::S(0i64))) | (((__nm_blt(x_151.clone(), Big::S(0i64))) | (((__nm_blt(t_153.clone(), t_152.clone())) | (__nm_blt(__nm_bsub(t_153.clone(), t_152.clone()), x_151.clone())))))))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_14 = x_8[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
t_15 = __nm_ble(t_11, t_14);
t_16 = Big::S(0i64);
t_17 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_18 = x_8[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
t_19 = Big::S(57i64);
t_20 = __nm_ble(t_18, t_19);
t_21 = ((t_15) & (t_20));
t_22 = Big::S(0i64);
t_23 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_ble(t_23, t_22.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_24 = x_8[__nm_ix(((__nm_btos(t_22)) as u64))].clone();
t_25 = Big::S(35i64);
t_26 = __nm_beq(t_24, t_25);
t_27 = ((t_21) | (t_26));
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = x_8[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
t_31 = Big::S(42i64);
t_32 = __nm_beq(t_30, t_31);
t_33 = ((t_27) | (t_32));
t_34 = Big::S(1i64);
t_35 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_ble(t_35, t_34.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_43 = x_8[__nm_ix(((__nm_btos(t_41)) as u64))].clone();
t_44 = __nm_ble(t_40, t_43);
t_45 = Big::S(0i64);
t_46 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (__nm_ble(t_46, t_45.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_54 = x_8[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
t_55 = __nm_ble(t_51, t_54);
t_56 = Big::S(1i64);
t_57 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_ble(t_57, t_56.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_67 = x_8[__nm_ix(((__nm_btos(t_65)) as u64))].clone();
t_68 = Big::S(65039i64);
t_69 = __nm_beq(t_67, t_68);
t_70 = Big::S(2i64);
t_71 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (__nm_ble(t_71, t_70.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_79 = x_8[__nm_ix(((__nm_btos(t_77)) as u64))].clone();
t_80 = __nm_ble(t_76, t_79);
t_81 = Big::S(0i64);
t_82 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_ble(t_82, t_81.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_83 = x_8[__nm_ix(((__nm_btos(t_81)) as u64))].clone();
t_84 = Big::S(57i64);
t_85 = __nm_ble(t_83, t_84);
t_86 = ((t_80) & (t_85));
t_87 = Big::S(0i64);
t_88 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_87.clone(), Big::S(0i64))) | (__nm_ble(t_88, t_87.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_89 = x_8[__nm_ix(((__nm_btos(t_87)) as u64))].clone();
t_90 = Big::S(35i64);
t_91 = __nm_beq(t_89, t_90);
t_92 = ((t_86) | (t_91));
t_93 = Big::S(0i64);
t_94 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_93.clone(), Big::S(0i64))) | (__nm_ble(t_94, t_93.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_105 = x_8[__nm_ix(((__nm_btos(t_103)) as u64))].clone();
t_106 = Big::S(127988i64);
t_107 = __nm_beq(t_105, t_106);
t_108 = Big::S(1i64);
t_109 = __nm_bsub(x_1.clone(), t_108);
t_110 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_109.clone(), Big::S(0i64))) | (__nm_ble(t_110, t_109.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{Arc::new(String::from("array: out of bounds"))});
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_3dcb459a_k4cd7cc54() -> Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> { __nm_konst(14738017968697883449u64, "k_strata_kernel_model_core_tenant_rule_lan_3dcb459a_k4cd7cc54", k_strata_kernel_model_core_tenant_rule_lan_3dcb459a_k4cd7cc54__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(mut a0: Arc<String>, mut a1: Tstrata_types_Value) -> Tstrata_types_EvalError {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u_k5d0ab2a7();
t_1 = __nm_cat(a0, &*{t_0});
t_2 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a1);
t_3 = __nm_cat(t_1, &*{t_2});
return Tstrata_types_EvalError { f_0: t_3 };
}

fn k_strata_kernel_model_core_tenant_rule_lan_428319ed_u_k5d0ab2a7__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not apply to a "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_428319ed_u_k5d0ab2a7() -> Arc<String> { __nm_konst(4080696684251831375u64, "k_strata_kernel_model_core_tenant_rule_lan_428319ed_u_k5d0ab2a7", k_strata_kernel_model_core_tenant_rule_lan_428319ed_u_k5d0ab2a7__nm_init) }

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
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.next", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_3 = a0.f_0[__nm_ix(((__nm_btos(a0.f_1.clone())) as u64))].clone();
r_4 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C1(t_3)) };
} else {
r_4 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b_kbd747d5b();
}
t_5 = Big::S(1i64);
t_6 = __nm_badd(a0.f_1, t_5);
t_7 = Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: a0.f_0, f_1: t_6 };
return Tstd_Tuple2_97668a25 { f_0: r_4, f_1: t_7 };
}

fn k_strata_kernel_model_core_tenant_rule_lan_4eee708b_kbd747d5b__nm_init() -> Tstd_Option_2ae9e396 {
return Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C0) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_4eee708b_kbd747d5b() -> Tstd_Option_2ae9e396 { __nm_konst(4121223772225660053u64, "k_strata_kernel_model_core_tenant_rule_lan_4eee708b_kbd747d5b", k_strata_kernel_model_core_tenant_rule_lan_4eee708b_kbd747d5b__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_54a29b73(mut a0: Arc<String>) -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Result_fe8fc072;
let mut r_23: Tstrata_types_Result_51e0da99;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_3dcb459a(a0.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fe8fc072::C0(__f0) => {
let mut v_1: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
let mut t_2: Big;
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Parser;
let mut t_4: Tstd_Tuple2_47d36745;
let mut r_21: Tstrata_types_Result_51e0da99;
v_1 = __f0;
t_2 = Big::S(0i64);
t_3 = Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: v_1, f_1: t_2 };
t_4 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_3);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_5: Tstrata_types_Expr;
let mut t_6: Tstd_Option_2ae9e396;
let mut r_15: Tstrata_types_Result_51e0da99;
v_5 = __f0;
t_6 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(t_4.f_1);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_15 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_5)) };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_7: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_7 = __f0;
t_8 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73_kd448910d();
t_9 = k_strata_kernel_debug_model_core_tenant_ru_eb124835(v_7);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73_kfe1a30d9();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_str_366768f8(a0);
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_14)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_15;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
v_16 = __f0;
t_17 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73_k57119008();
t_18 = __nm_cat(v_16, &*{t_17});
t_19 = k_strata_kernel_debug_str_366768f8(a0);
t_20 = __nm_cat(t_18, &*{t_19});
r_21 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_fe8fc072::C1(__f0) => {
let mut v_22: Arc<String>;
v_22 = __f0;
r_23 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_22)) };
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

fn k_strata_kernel_model_core_tenant_rule_lan_54a29b73_k57119008__nm_init() -> Arc<String> {
return Arc::new(String::from(" in "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_54a29b73_k57119008() -> Arc<String> { __nm_konst(15265762632803847972u64, "k_strata_kernel_model_core_tenant_rule_lan_54a29b73_k57119008", k_strata_kernel_model_core_tenant_rule_lan_54a29b73_k57119008__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_54a29b73_kd448910d__nm_init() -> Arc<String> {
return Arc::new(String::from("unexpected "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_54a29b73_kd448910d() -> Arc<String> { __nm_konst(11546351708569760342u64, "k_strata_kernel_model_core_tenant_rule_lan_54a29b73_kd448910d", k_strata_kernel_model_core_tenant_rule_lan_54a29b73_kd448910d__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_54a29b73_kfe1a30d9__nm_init() -> Arc<String> {
return Arc::new(String::from(" after the expression in "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_54a29b73_kfe1a30d9() -> Arc<String> { __nm_konst(11437846974319727058u64, "k_strata_kernel_model_core_tenant_rule_lan_54a29b73_kfe1a30d9", k_strata_kernel_model_core_tenant_rule_lan_54a29b73_kfe1a30d9__nm_init) }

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
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_3 = k_std_char_is_ascii_alnum_1395ebdd(t_2);
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_4, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_6 = k_std_char_code_b1b749bb(t_5);
t_7 = Big::S(95i64);
t_8 = __nm_beq(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_9, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop0", &*{Arc::new(String::from("array: out of bounds"))});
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
let mut r_15: Tstrata_types_Result_6525f067;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k2fcbe96c();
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
r_15 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60();
} else {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_9 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k8f6f133b();
t_10 = __nm_cat(a2, &*{t_9});
t_11 = k_strata_kernel_debug_types_Shape_d236c0b5(a0);
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k0bac8e80();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_14)) };
}
return r_15;
}

fn k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k0bac8e80__nm_init() -> Arc<String> {
return Arc::new(String::from(" operand"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k0bac8e80() -> Arc<String> { __nm_konst(16882908493019941233u64, "k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k0bac8e80", k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k0bac8e80__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k2fcbe96c__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k2fcbe96c() -> Tstrata_types_Shape { __nm_konst(15782690786479092960u64, "k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k2fcbe96c", k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k2fcbe96c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k8f6f133b__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not accept a "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k8f6f133b() -> Arc<String> { __nm_konst(13453254099227432901u64, "k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k8f6f133b", k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k8f6f133b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60() -> Tstrata_types_Result_6525f067 { __nm_konst(3997638779639863052u64, "k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60", k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u(mut a0: Big, mut a1: Arc<Vec<u32>>, mut a2: Big, mut a3: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>) -> Tstrata_types_Result_fe8fc072 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
let mut t_0: u8;
let mut r_252: Tstrata_types_Result_fe8fc072;
t_0 = __nm_blt(a2.clone(), a0.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut x_2: u32;
let mut x_3: Big;
let mut t_4: u8;
let mut r_251: Tstrata_types_Result_fe8fc072;
let mut tcp_a0: Big;
let mut tcp_a1: Arc<Vec<u32>>;
let mut tcp_a2: Big;
let mut tcp_a3: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_1, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{Arc::new(String::from("array: out of bounds"))});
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
let mut r_250: Tstrata_types_Result_fe8fc072;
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
let mut t_19: Arc<String>;
let mut t_21: u64;
let mut t_22: u64;
let mut t_30: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_31: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_14 = Big::S(1i64);
t_15 = __nm_badd(a2.clone(), t_14);
x_16 = k_strata_kernel_model_core_tenant_rule_lan_5686ac61_u(a1.clone(), a0.clone(), t_15);
t_17 = k_std_array_range_b5e8a0dd_u(a2, x_16.clone());
t_18 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4645aaf1();
t_19 = t_18;
t_21 = 0u64;
t_22 = (t_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
let mut t_20: Big;
let mut t_24: Arc<Vec<Big>>;
let mut t_25: Big;
let mut t_26: u32;
let mut t_27: Big;
let mut t_28: Arc<Vec<Big>>;
let mut t_29: Arc<String>;
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_17[__nm_ix(t_21)].clone();
t_24 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc();
t_25 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_20.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = a1[__nm_ix(((__nm_btos(t_20)) as u64))].clone();
t_27 = k_std_char_code_b1b749bb(t_26);
t_28 = { let mut __t = t_24; let __v = t_27; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
t_29 = k_std_unicode_encode_7dd1ca56(t_28);
t_19 = __nm_cat(t_19, &*{t_29});
t_21 = (t_21).wrapping_add(1u64);
}
t_30 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(t_19)) };
t_31 = { let mut __t = a3; let __v = t_30; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = x_16;
tcp_a3 = t_31;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_32: u8;
let mut t_33: Big;
let mut t_34: u8;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: u8;
let mut r_42: u8;
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: u8;
let mut r_51: Tstd_Option_2ae9e396;
let mut t_52: u8;
let mut t_53: u8;
let mut t_54: u8;
let mut t_55: u8;
let mut t_56: u8;
let mut r_249: Tstrata_types_Result_fe8fc072;
t_32 = k_std_char_is_ascii_digit_17c11b4a(x_2);
t_33 = Big::S(45i64);
t_34 = __nm_beq(x_3.clone(), t_33);
t_35 = Big::S(1i64);
t_36 = __nm_badd(a2.clone(), t_35);
t_37 = __nm_blt(t_36, a0.clone());
if (t_37) != 0 {
r_42 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o0(a2.clone(), a1.clone());
} else {
r_42 = 0u8;
}
t_43 = Big::S(0i64);
t_44 = __nm_bofu((((a3.len() as u64)) as u128));
t_45 = __nm_blt(t_43, t_44);
if (t_45) != 0 {
r_51 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o1(a3.clone());
} else {
r_51 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0f157b0c();
}
t_52 = k_strata_kernel_model_core_tenant_rule_lan_34350459(r_51);
t_53 = ((t_52) ^ (1u8));
t_54 = ((r_42) & (t_53));
t_55 = ((t_34) & (t_54));
t_56 = ((t_32) | (t_55));
if (t_56) != 0 {
let mut t_57: Big;
let mut t_58: Big;
let mut x_59: Big;
let mut t_60: Arc<Vec<Big>>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_64: u64;
let mut t_65: u64;
let mut x_73: Arc<String>;
let mut t_74: Big;
let mut t_75: u8;
let mut r_77: Big;
let mut t_78: Arc<Vec<Big>>;
let mut t_79: Big;
let mut t_80: Big;
let mut t_82: u64;
let mut t_83: u64;
let mut x_92: Big;
let mut t_93: Big;
let mut t_94: u8;
let mut r_95: Big;
let mut x_96: Big;
let mut t_97: Big;
let mut t_98: u8;
let mut t_99: Big;
let mut t_100: u8;
let mut t_101: u8;
let mut r_107: Tstrata_types_Result_fe8fc072;
t_57 = Big::S(1i64);
t_58 = __nm_badd(a2.clone(), t_57);
x_59 = k_strata_kernel_model_core_tenant_rule_lan_aa42b699_u(a1.clone(), a0.clone(), t_58);
t_60 = k_std_array_range_b5e8a0dd_u(a2.clone(), x_59.clone());
t_61 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4645aaf1();
t_62 = t_61;
t_64 = 0u64;
t_65 = (t_60.len() as u64);
'l_L_66: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
let mut t_63: Big;
let mut t_67: Arc<Vec<Big>>;
let mut t_68: Big;
let mut t_69: u32;
let mut t_70: Big;
let mut t_71: Arc<Vec<Big>>;
let mut t_72: Arc<String>;
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = t_60[__nm_ix(t_64)].clone();
t_67 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc();
t_68 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (__nm_ble(t_68, t_63.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_69 = a1[__nm_ix(((__nm_btos(t_63)) as u64))].clone();
t_70 = k_std_char_code_b1b749bb(t_69);
t_71 = { let mut __t = t_67; let __v = t_70; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
t_72 = k_std_unicode_encode_7dd1ca56(t_71);
t_62 = __nm_cat(t_62, &*{t_72});
t_64 = (t_64).wrapping_add(1u64);
}
x_73 = t_62;
t_74 = Big::S(45i64);
t_75 = __nm_beq(x_3.clone(), t_74);
if (t_75) != 0 {
let mut t_76: Big;
t_76 = Big::S(1i64);
r_77 = __nm_badd(a2, t_76);
} else {
r_77 = a2;
}
t_78 = k_std_array_range_b5e8a0dd_u(r_77, x_59.clone());
t_79 = Big::S(0i64);
t_80 = t_79;
t_82 = 0u64;
t_83 = (t_78.len() as u64);
'l_L_84: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
let mut t_81: Big;
let mut t_85: Big;
let mut t_86: Big;
let mut t_87: Big;
let mut t_88: u32;
let mut t_89: Big;
let mut t_90: Big;
let mut t_91: Big;
if ((((t_82) >= (t_83)) as u8)) != 0 {
break 'l_L_84;
} else {
}
t_81 = t_78[__nm_ix(t_82)].clone();
t_85 = Big::S(10i64);
t_86 = __nm_bmul(t_80, t_85);
t_87 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_ble(t_87, t_81.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_88 = a1[__nm_ix(((__nm_btos(t_81)) as u64))].clone();
t_89 = k_std_char_code_b1b749bb(t_88);
t_90 = Big::S(48i64);
t_91 = __nm_bsub(t_89, t_90);
t_80 = __nm_badd(t_86, t_91);
t_82 = (t_82).wrapping_add(1u64);
}
x_92 = t_80;
t_93 = Big::S(45i64);
t_94 = __nm_beq(x_3, t_93);
if (t_94) != 0 {
r_95 = __nm_bneg(x_92);
} else {
r_95 = x_92;
}
x_96 = r_95;
t_97 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4699560f();
t_98 = __nm_ble(t_97, x_96.clone());
t_99 = Big::S(9223372036854775807i64);
t_100 = __nm_ble(x_96.clone(), t_99);
t_101 = ((t_98) & (t_100));
if (t_101) != 0 {
let mut t_102: i64;
let mut t_103: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_104: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
if (((__nm_blt(x_96.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_96.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_102 = ((__nm_btos(x_96)) as i64);
t_103 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(t_102)) };
t_104 = { let mut __t = a3; let __v = t_103; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = x_59;
tcp_a3 = t_104;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
r_107 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o2(x_73);
}
r_249 = r_107;
} else {
let mut t_108: Big;
let mut t_109: u8;
let mut r_248: Tstrata_types_Result_fe8fc072;
t_108 = Big::S(39i64);
t_109 = __nm_beq(x_3, t_108);
if (t_109) != 0 {
let mut t_110: Big;
let mut t_111: Big;
let mut t_112: Arc<String>;
let mut t_113: Tstrata_types_Result_30827ff8;
let mut r_120: Tstrata_types_Result_fe8fc072;
t_110 = Big::S(1i64);
t_111 = __nm_badd(a2, t_110);
t_112 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4645aaf1();
t_113 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u(a1.clone(), a0.clone(), t_111, t_112);
{ let __nm_s = t_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_30827ff8::C0(__f0) => {
let mut v_114: Tstd_Tuple2_95bd9b77;
let mut t_115: Big;
let mut t_116: Big;
let mut t_117: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_118: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
v_114 = __f0;
t_115 = Big::S(1i64);
t_116 = __nm_badd(v_114.f_0, t_115);
t_117 = Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(v_114.f_1)) };
t_118 = { let mut __t = a3; let __v = t_117; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_116;
tcp_a3 = t_118;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Result_30827ff8::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_248 = r_120;
} else {
let mut t_121: Big;
let mut t_122: Big;
let mut t_123: u8;
let mut r_125: Big;
let mut t_126: Arc<Vec<Big>>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_130: u64;
let mut t_131: u64;
let mut x_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: u8;
let mut r_247: Tstrata_types_Result_fe8fc072;
t_121 = Big::S(2i64);
t_122 = __nm_badd(a2.clone(), t_121);
t_123 = __nm_blt(t_122, a0.clone());
if (t_123) != 0 {
let mut t_124: Big;
t_124 = Big::S(2i64);
r_125 = __nm_badd(a2.clone(), t_124);
} else {
r_125 = a0.clone();
}
t_126 = k_std_array_range_b5e8a0dd_u(a2.clone(), r_125);
t_127 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4645aaf1();
t_128 = t_127;
t_130 = 0u64;
t_131 = (t_126.len() as u64);
'l_L_132: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
let mut t_129: Big;
let mut t_133: Arc<Vec<Big>>;
let mut t_134: Big;
let mut t_135: u32;
let mut t_136: Big;
let mut t_137: Arc<Vec<Big>>;
let mut t_138: Arc<String>;
if ((((t_130) >= (t_131)) as u8)) != 0 {
break 'l_L_132;
} else {
}
t_129 = t_126[__nm_ix(t_130)].clone();
t_133 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc();
t_134 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_129.clone(), Big::S(0i64))) | (__nm_ble(t_134, t_129.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_135 = a1[__nm_ix(((__nm_btos(t_129)) as u64))].clone();
t_136 = k_std_char_code_b1b749bb(t_135);
t_137 = { let mut __t = t_133; let __v = t_136; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
t_138 = k_std_unicode_encode_7dd1ca56(t_137);
t_128 = __nm_cat(t_128, &*{t_138});
t_130 = (t_130).wrapping_add(1u64);
}
x_139 = t_128;
t_140 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k3b16dacb();
t_141 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_140);
if (t_141) != 0 {
let mut t_142: Big;
let mut t_143: Big;
let mut t_144: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_145: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_142 = Big::S(2i64);
t_143 = __nm_badd(a2, t_142);
t_144 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kad21edd6();
t_145 = { let mut __t = a3; let __v = t_144; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_143;
tcp_a3 = t_145;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_146: Arc<String>;
let mut t_147: u8;
let mut r_246: Tstrata_types_Result_fe8fc072;
t_146 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1ecf3206();
t_147 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_146);
if (t_147) != 0 {
let mut t_148: Big;
let mut t_149: Big;
let mut t_150: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_151: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_148 = Big::S(2i64);
t_149 = __nm_badd(a2, t_148);
t_150 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1343f97c();
t_151 = { let mut __t = a3; let __v = t_150; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_149;
tcp_a3 = t_151;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_152: Arc<String>;
let mut t_153: u8;
let mut r_245: Tstrata_types_Result_fe8fc072;
t_152 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kddf01a15();
t_153 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_152);
if (t_153) != 0 {
let mut t_154: Big;
let mut t_155: Big;
let mut t_156: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_157: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_154 = Big::S(2i64);
t_155 = __nm_badd(a2, t_154);
t_156 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb5e57070();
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
let mut t_158: Arc<String>;
let mut t_159: u8;
let mut r_244: Tstrata_types_Result_fe8fc072;
t_158 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k86b35fe3();
t_159 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_158);
if (t_159) != 0 {
let mut t_160: Big;
let mut t_161: Big;
let mut t_162: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_163: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_160 = Big::S(2i64);
t_161 = __nm_badd(a2, t_160);
t_162 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kcddaf27a();
t_163 = { let mut __t = a3; let __v = t_162; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_161;
tcp_a3 = t_163;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_164: Arc<String>;
let mut t_165: u8;
let mut r_243: Tstrata_types_Result_fe8fc072;
t_164 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke2cede1f();
t_165 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_164);
if (t_165) != 0 {
let mut t_166: Big;
let mut t_167: Big;
let mut t_168: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_169: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_166 = Big::S(1i64);
t_167 = __nm_badd(a2, t_166);
t_168 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k73fa2007();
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
let mut t_170: Arc<String>;
let mut t_171: u8;
let mut r_242: Tstrata_types_Result_fe8fc072;
t_170 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k53f8daa1();
t_171 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_170);
if (t_171) != 0 {
let mut t_172: Big;
let mut t_173: Big;
let mut t_174: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_175: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_172 = Big::S(1i64);
t_173 = __nm_badd(a2, t_172);
t_174 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc7992ee8();
t_175 = { let mut __t = a3; let __v = t_174; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_173;
tcp_a3 = t_175;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_176: Arc<String>;
let mut t_177: u8;
let mut r_241: Tstrata_types_Result_fe8fc072;
t_176 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kdba618d5();
t_177 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_176);
if (t_177) != 0 {
let mut t_178: Big;
let mut t_179: Big;
let mut t_180: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_181: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_178 = Big::S(1i64);
t_179 = __nm_badd(a2, t_178);
t_180 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k44e32010();
t_181 = { let mut __t = a3; let __v = t_180; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_179;
tcp_a3 = t_181;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_182: Arc<String>;
let mut t_183: u8;
let mut r_240: Tstrata_types_Result_fe8fc072;
t_182 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kca2bfc7c();
t_183 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_182);
if (t_183) != 0 {
let mut t_184: Big;
let mut t_185: Big;
let mut t_186: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_187: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_184 = Big::S(1i64);
t_185 = __nm_badd(a2, t_184);
t_186 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kd2d56434();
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
let mut t_188: Arc<String>;
let mut t_189: u8;
let mut r_239: Tstrata_types_Result_fe8fc072;
t_188 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k8f5ad05d();
t_189 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_188);
if (t_189) != 0 {
let mut t_190: Big;
let mut t_191: Big;
let mut t_192: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_193: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_190 = Big::S(1i64);
t_191 = __nm_badd(a2, t_190);
t_192 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k34339f08();
t_193 = { let mut __t = a3; let __v = t_192; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_191;
tcp_a3 = t_193;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_194: Arc<String>;
let mut t_195: u8;
let mut r_238: Tstrata_types_Result_fe8fc072;
t_194 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb181b0d8();
t_195 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_194);
if (t_195) != 0 {
let mut t_196: Big;
let mut t_197: Big;
let mut t_198: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_199: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_196 = Big::S(1i64);
t_197 = __nm_badd(a2, t_196);
t_198 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0e2d6b57();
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
let mut t_200: Arc<String>;
let mut t_201: u8;
let mut r_237: Tstrata_types_Result_fe8fc072;
t_200 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc454b14b();
t_201 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_200);
if (t_201) != 0 {
let mut t_202: Big;
let mut t_203: Big;
let mut t_204: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_205: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_202 = Big::S(1i64);
t_203 = __nm_badd(a2, t_202);
t_204 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc24aa311();
t_205 = { let mut __t = a3; let __v = t_204; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_203;
tcp_a3 = t_205;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_206: Arc<String>;
let mut t_207: u8;
let mut r_236: Tstrata_types_Result_fe8fc072;
t_206 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k9797154b();
t_207 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_206);
if (t_207) != 0 {
let mut t_208: Big;
let mut t_209: Big;
let mut t_210: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_211: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_208 = Big::S(1i64);
t_209 = __nm_badd(a2, t_208);
t_210 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k38f6c5b0();
t_211 = { let mut __t = a3; let __v = t_210; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_209;
tcp_a3 = t_211;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_212: Arc<String>;
let mut t_213: u8;
let mut r_235: Tstrata_types_Result_fe8fc072;
t_212 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k67cc872c();
t_213 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_212);
if (t_213) != 0 {
let mut t_214: Big;
let mut t_215: Big;
let mut t_216: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_217: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_214 = Big::S(1i64);
t_215 = __nm_badd(a2, t_214);
t_216 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke190c19d();
t_217 = { let mut __t = a3; let __v = t_216; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_215;
tcp_a3 = t_217;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_218: Arc<String>;
let mut t_219: u8;
let mut r_234: Tstrata_types_Result_fe8fc072;
t_218 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k42204bed();
t_219 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_218);
if (t_219) != 0 {
let mut t_220: Big;
let mut t_221: Big;
let mut t_222: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_223: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_220 = Big::S(1i64);
t_221 = __nm_badd(a2, t_220);
t_222 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0cb3817c();
t_223 = { let mut __t = a3; let __v = t_222; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_221;
tcp_a3 = t_223;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
let mut t_224: Arc<String>;
let mut t_225: u8;
let mut r_233: Tstrata_types_Result_fe8fc072;
t_224 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k7d0521b0();
t_225 = k_std_str_starts_with_27c40306_u(x_139, t_224);
if (t_225) != 0 {
let mut t_226: Big;
let mut t_227: Big;
let mut t_228: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut t_229: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>;
t_226 = Big::S(1i64);
t_227 = __nm_badd(a2, t_226);
t_228 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k50acb3b9();
t_229 = { let mut __t = a3; let __v = t_228; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_227;
tcp_a3 = t_229;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
} else {
r_233 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o3(x_2);
}
r_234 = r_233;
}
r_235 = r_234;
}
r_236 = r_235;
}
r_237 = r_236;
}
r_238 = r_237;
}
r_239 = r_238;
}
r_240 = r_239;
}
r_241 = r_240;
}
r_242 = r_241;
}
r_243 = r_242;
}
r_244 = r_243;
}
r_245 = r_244;
}
r_246 = r_245;
}
r_247 = r_246;
}
r_248 = r_247;
}
r_249 = r_248;
}
r_250 = r_249;
}
r_251 = r_250;
}
r_252 = r_251;
} else {
r_252 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C0(a3)) };
}
return r_252;
}
}

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0cb3817c__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from(",")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0cb3817c() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(6791440123449926793u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0cb3817c", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0cb3817c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0e2d6b57__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from("(")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0e2d6b57() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(12351085001331862538u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0e2d6b57", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0e2d6b57__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0f157b0c__nm_init() -> Tstd_Option_2ae9e396 {
return Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C0) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0f157b0c() -> Tstd_Option_2ae9e396 { __nm_konst(13362645706929885944u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0f157b0c", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0f157b0c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1343f97c__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from("!=")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1343f97c() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(15847966776981676952u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1343f97c", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1343f97c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1ecf3206__nm_init() -> Arc<String> {
return Arc::new(String::from("!="));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1ecf3206() -> Arc<String> { __nm_konst(788150993527061506u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1ecf3206", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1ecf3206__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k34339f08__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from("*")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k34339f08() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(13805515519597022200u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k34339f08", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k34339f08__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k38f6c5b0__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from("[")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k38f6c5b0() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(3206187757531008520u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k38f6c5b0", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k38f6c5b0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k3b16dacb__nm_init() -> Arc<String> {
return Arc::new(String::from("=="));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k3b16dacb() -> Arc<String> { __nm_konst(7122279526941321230u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k3b16dacb", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k3b16dacb__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k42204bed__nm_init() -> Arc<String> {
return Arc::new(String::from(","));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k42204bed() -> Arc<String> { __nm_konst(6458549574794061526u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k42204bed", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k42204bed__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k44e32010__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from("+")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k44e32010() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(5020370279556596531u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k44e32010", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k44e32010__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4645aaf1__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4645aaf1() -> Arc<String> { __nm_konst(309018716715788728u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4645aaf1", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4645aaf1__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4699560f__nm_init() -> Big {
let mut t_0: Big;
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4699560f() -> Big { __nm_konst(12563808029885055589u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4699560f", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4699560f__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k50acb3b9__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from(".")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k50acb3b9() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(5156378958774406333u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k50acb3b9", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k50acb3b9__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k53f8daa1__nm_init() -> Arc<String> {
return Arc::new(String::from(">"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k53f8daa1() -> Arc<String> { __nm_konst(15392359228471154368u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k53f8daa1", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k53f8daa1__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k67cc872c__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k67cc872c() -> Arc<String> { __nm_konst(3547414251125585005u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k67cc872c", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k67cc872c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k73fa2007__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from("<")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k73fa2007() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(8798996149347456041u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k73fa2007", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k73fa2007__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k7d0521b0__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k7d0521b0() -> Arc<String> { __nm_konst(8212079671711505852u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k7d0521b0", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k7d0521b0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k86b35fe3__nm_init() -> Arc<String> {
return Arc::new(String::from(">="));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k86b35fe3() -> Arc<String> { __nm_konst(1104151932738188374u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k86b35fe3", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k86b35fe3__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k8d74efc4__nm_init() -> Arc<String> {
return Arc::new(String::from("unexpected character "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k8d74efc4() -> Arc<String> { __nm_konst(2159605937079423067u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k8d74efc4", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k8d74efc4__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k8f5ad05d__nm_init() -> Arc<String> {
return Arc::new(String::from("*"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k8f5ad05d() -> Arc<String> { __nm_konst(4691484500653021379u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k8f5ad05d", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k8f5ad05d__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k9797154b__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k9797154b() -> Arc<String> { __nm_konst(18436594018929851583u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k9797154b", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k9797154b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc() -> Arc<Vec<Big>> { __nm_konst(1278270844012820666u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ka68fcfbc__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kad21edd6__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from("==")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kad21edd6() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(3174867247426144699u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kad21edd6", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kad21edd6__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb181b0d8__nm_init() -> Arc<String> {
return Arc::new(String::from("("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb181b0d8() -> Arc<String> { __nm_konst(15885277501124738160u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb181b0d8", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb181b0d8__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb5e57070__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from("<=")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb5e57070() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(3548774871387481287u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb5e57070", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb5e57070__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc24aa311__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from(")")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc24aa311() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(9716149848259182001u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc24aa311", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc24aa311__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc454b14b__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc454b14b() -> Arc<String> { __nm_konst(4404517315187682022u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc454b14b", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc454b14b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc7992ee8__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from(">")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc7992ee8() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(5727483976826140690u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc7992ee8", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc7992ee8__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kca2bfc7c__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kca2bfc7c() -> Arc<String> { __nm_konst(3415880542558214272u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kca2bfc7c", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kca2bfc7c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kcddaf27a__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from(">=")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kcddaf27a() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(11551340927326750376u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kcddaf27a", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kcddaf27a__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kd2d56434__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from("-")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kd2d56434() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(16809569168013204020u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kd2d56434", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kd2d56434__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kdba618d5__nm_init() -> Arc<String> {
return Arc::new(String::from("+"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kdba618d5() -> Arc<String> { __nm_konst(4885138523272925381u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kdba618d5", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kdba618d5__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kddf01a15__nm_init() -> Arc<String> {
return Arc::new(String::from("<="));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kddf01a15() -> Arc<String> { __nm_konst(8138187891291503763u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kddf01a15", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kddf01a15__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke190c19d__nm_init() -> Tstrata_kernel_model_core_tenant_rule_language_Token {
return Tstrata_kernel_model_core_tenant_rule_language_Token { v: Arc::new(__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(Arc::new(String::from("]")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke190c19d() -> Tstrata_kernel_model_core_tenant_rule_language_Token { __nm_konst(316750397523594019u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke190c19d", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke190c19d__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke2cede1f__nm_init() -> Arc<String> {
return Arc::new(String::from("<"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke2cede1f() -> Arc<String> { __nm_konst(1591517160896969121u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke2cede1f", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke2cede1f__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kff70a8d9__nm_init() -> Arc<String> {
return Arc::new(String::from("number out of range: "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kff70a8d9() -> Arc<String> { __nm_konst(13544319582841120508u64, "k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kff70a8d9", k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kff70a8d9__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o0(mut a2: Big, mut a1: Arc<Vec<u32>>) -> u8 {
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: u32;
let mut r_42: u8;
t_38 = Big::S(1i64);
t_39 = __nm_badd(a2, t_38);
t_40 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (__nm_ble(t_40, t_39.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_41 = {a1}[__nm_ix(((__nm_btos(t_39)) as u64))].clone();
r_42 = k_std_char_is_ascii_digit_17c11b4a(t_41);
return r_42;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o1(mut a3: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>) -> Tstd_Option_2ae9e396 {
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut r_51: Tstd_Option_2ae9e396;
t_46 = __nm_bofu((((a3.len() as u64)) as u128));
t_47 = Big::S(1i64);
t_48 = __nm_bsub(t_46, t_47);
t_49 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (__nm_ble(t_49, t_48.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_50 = {a3}[__nm_ix(((__nm_btos(t_48)) as u64))].clone();
r_51 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C1(t_50)) };
return r_51;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o2(mut x_73: Arc<String>) -> Tstrata_types_Result_fe8fc072 {
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut r_107: Tstrata_types_Result_fe8fc072;
t_105 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kff70a8d9();
t_106 = __nm_cat(t_105, &*{x_73});
r_107 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C1(t_106)) };
return r_107;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_o3(mut x_2: u32) -> Tstrata_types_Result_fe8fc072 {
let mut t_230: Arc<String>;
let mut t_231: Arc<String>;
let mut t_232: Arc<String>;
let mut r_233: Tstrata_types_Result_fe8fc072;
t_230 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k8d74efc4();
t_231 = k_strata_kernel_debug_char_094ea685(x_2);
t_232 = __nm_cat(t_230, &*{t_231});
r_233 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C1(t_232)) };
return r_233;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(mut a0: Tstd_Option_59b01493, mut a1: Tstrata_types_Scope, mut a2: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut r_12: Tstrata_types_Result_862bda5f;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59b01493::C0 => {
r_12 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae();
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
let mut v_0: Tstrata_kernel_model_core_tenant_rule_language_Record;
let mut t_1: Tstd_Option_4876a7a4;
let mut r_11: Tstrata_types_Result_862bda5f;
v_0 = __f0;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(a1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4876a7a4::C0 => {
let mut x_2: Tstrata_types_Result_fb6d630f;
let mut r_8: Tstrata_types_Result_862bda5f;
x_2 = (&*(v_0.f_1))(a2.clone());
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_3: Tstrata_types_Value;
v_3 = __f0;
r_8 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_3)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_EvalError;
t_5 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k1739848d();
t_6 = __nm_cat(t_5, &*{a2});
t_7 = Tstrata_types_EvalError { f_0: t_6 };
r_8 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_7)) };
}
_ => {
__nm_trap();
}
}
}
r_11 = r_8;
}
__nm_Tstd_Option_4876a7a4::C1(__f0) => {
let mut t_10: Tstrata_types_Value;
t_10 = (&*(v_0.f_0))(a2);
r_11 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_10)) };
}
_ => {
__nm_trap();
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

fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae() -> Tstrata_types_Result_862bda5f { __nm_konst(15838382573002564828u64, "k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae", k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k1739848d__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown attribute "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k1739848d() -> Arc<String> { __nm_konst(3535315141908348248u64, "k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k1739848d", k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k1739848d__nm_init) }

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
let mut t_0: Arc<String>;
let mut x_1: Tstd_Tuple2_39acfd07;
let mut r_40: Tstd_Tuple2_9bdd9158;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k3c333781();
x_1 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(a0, t_0);
{ let __nm_s = x_1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut x_3: Tstd_Tuple2_97668a25;
let mut r_37: Tstd_Tuple2_9bdd9158;
x_3 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b(x_1.f_1);
{ let __nm_s = x_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_Result_4dad7280;
t_4 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k72361e55();
t_5 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_ebf99868_u(t_5, x_3.f_0);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(t_7)) };
r_37 = Tstd_Tuple2_9bdd9158 { f_0: t_8, f_1: x_3.f_1 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_9: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut r_36: Tstd_Tuple2_9bdd9158;
v_9 = __f0.clone();
{ let __nm_s = v_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
let mut v_16: i64;
let mut t_17: Arc<String>;
let mut x_18: Tstd_Tuple2_39acfd07;
let mut r_23: Tstd_Tuple2_9bdd9158;
v_16 = __f0;
t_17 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k573813ca();
x_18 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(x_3.f_1, t_17);
{ let __nm_s = x_18.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_20: Tstrata_types_Result_4dad7280;
t_20 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C0(v_16)) };
r_23 = Tstd_Tuple2_9bdd9158 { f_0: t_20, f_1: x_18.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_21: Arc<String>;
let mut t_22: Tstrata_types_Result_4dad7280;
v_21 = __f0;
t_22 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(v_21)) };
r_23 = Tstd_Tuple2_9bdd9158 { f_0: t_22, f_1: x_18.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_23;
}
_ => {
let mut t_11: Arc<String>;
let mut t_12: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Tstrata_types_Result_4dad7280;
t_11 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k72361e55();
t_12 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_13 = k_strata_kernel_debug_option_ebf99868_u(t_12, x_3.f_0);
t_14 = __nm_cat(t_11, &*{t_13});
t_15 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(t_14)) };
r_36 = Tstd_Tuple2_9bdd9158 { f_0: t_15, f_1: x_3.f_1 };
}
}
}
r_37 = r_36;
}
_ => {
__nm_trap();
}
}
}
r_40 = r_37;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_38: Arc<String>;
let mut t_39: Tstrata_types_Result_4dad7280;
v_38 = __f0;
t_39 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(v_38)) };
r_40 = Tstd_Tuple2_9bdd9158 { f_0: t_39, f_1: x_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_40;
}

fn k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k3c333781__nm_init() -> Arc<String> {
return Arc::new(String::from("("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k3c333781() -> Arc<String> { __nm_konst(4400121162090951230u64, "k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k3c333781", k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k3c333781__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k573813ca__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k573813ca() -> Arc<String> { __nm_konst(11748762413161469960u64, "k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k573813ca", k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k573813ca__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k72361e55__nm_init() -> Arc<String> {
return Arc::new(String::from("expected a number, found "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k72361e55() -> Arc<String> { __nm_konst(16343015644162880636u64, "k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k72361e55", k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k72361e55__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser, mut a1: Arc<String>) -> Tstd_Tuple2_39acfd07 {
let mut x_0: Tstd_Tuple2_ba8de39a;
let mut r_12: Tstd_Tuple2_39acfd07;
x_0 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a0, a1.clone());
if (x_0.f_0) != 0 {
let mut t_1: Tstrata_types_Result_6525f067;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d();
r_12 = Tstd_Tuple2_39acfd07 { f_0: t_1, f_1: x_0.f_1 };
} else {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_8: Tstd_Option_2ae9e396;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_Result_6525f067;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_k84ddb751();
t_3 = k_strata_kernel_debug_str_366768f8(a1);
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_ka37d6c31();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_8 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(x_0.f_1.clone());
t_9 = k_strata_kernel_debug_option_ebf99868_u(t_7, t_8);
t_10 = __nm_cat(t_6, &*{t_9});
t_11 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_10)) };
r_12 = Tstd_Tuple2_39acfd07 { f_0: t_11, f_1: x_0.f_1 };
}
return r_12;
}

fn k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_k84ddb751__nm_init() -> Arc<String> {
return Arc::new(String::from("expected "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_k84ddb751() -> Arc<String> { __nm_konst(13268928657360093809u64, "k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_k84ddb751", k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_k84ddb751__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_ka37d6c31__nm_init() -> Arc<String> {
return Arc::new(String::from(", found "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_ka37d6c31() -> Arc<String> { __nm_konst(2373219121525231222u64, "k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_ka37d6c31", k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_ka37d6c31__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d() -> Tstrata_types_Result_6525f067 { __nm_konst(10897774644237160171u64, "k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d", k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_78636de6(mut a0: Tstrata_types_Value) -> Tstrata_types_Shape {
let mut r_6: Tstrata_types_Shape;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_k0ee7c747();
}
__nm_Tstrata_types_Value::C1(__f0) => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_kdc2734c7();
}
__nm_Tstrata_types_Value::C2(__f0) => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_k00653b17();
}
__nm_Tstrata_types_Value::C3(__f0) => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_k74e1fbca();
}
__nm_Tstrata_types_Value::C4(__f0) => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_k63d1d46f();
}
__nm_Tstrata_types_Value::C5(__f0) => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_k4b18679b();
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_k4c93647a();
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_k00653b17__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_k00653b17() -> Tstrata_types_Shape { __nm_konst(4389914611259618394u64, "k_strata_kernel_model_core_tenant_rule_lan_78636de6_k00653b17", k_strata_kernel_model_core_tenant_rule_lan_78636de6_k00653b17__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_k0ee7c747__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_k0ee7c747() -> Tstrata_types_Shape { __nm_konst(6490804617697172515u64, "k_strata_kernel_model_core_tenant_rule_lan_78636de6_k0ee7c747", k_strata_kernel_model_core_tenant_rule_lan_78636de6_k0ee7c747__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_k4b18679b__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_k4b18679b() -> Tstrata_types_Shape { __nm_konst(9414581629736414576u64, "k_strata_kernel_model_core_tenant_rule_lan_78636de6_k4b18679b", k_strata_kernel_model_core_tenant_rule_lan_78636de6_k4b18679b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_k4c93647a__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_k4c93647a() -> Tstrata_types_Shape { __nm_konst(13576911942876092084u64, "k_strata_kernel_model_core_tenant_rule_lan_78636de6_k4c93647a", k_strata_kernel_model_core_tenant_rule_lan_78636de6_k4c93647a__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_k63d1d46f__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_k63d1d46f() -> Tstrata_types_Shape { __nm_konst(13773310852334518266u64, "k_strata_kernel_model_core_tenant_rule_lan_78636de6_k63d1d46f", k_strata_kernel_model_core_tenant_rule_lan_78636de6_k63d1d46f__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_k74e1fbca__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_k74e1fbca() -> Tstrata_types_Shape { __nm_konst(17755006735955487875u64, "k_strata_kernel_model_core_tenant_rule_lan_78636de6_k74e1fbca", k_strata_kernel_model_core_tenant_rule_lan_78636de6_k74e1fbca__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_kdc2734c7__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_78636de6_kdc2734c7() -> Tstrata_types_Shape { __nm_konst(3050167014462450636u64, "k_strata_kernel_model_core_tenant_rule_lan_78636de6_kdc2734c7", k_strata_kernel_model_core_tenant_rule_lan_78636de6_kdc2734c7__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
let mut r_1260: Tstrata_types_Result_862bda5f;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
v_0 = __f0;
r_1260 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_0)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_1: Tstrata_types_Scope;
let mut v_2: Arc<String>;
let mut t_3: Tstd_Option_59b01493;
v_1 = __f0;
v_2 = __f1;
t_3 = (&*(a1.f_0))(v_1.clone());
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(t_3, v_1, v_2);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_4: Tstrata_types_Scope;
let mut v_5: Arc<String>;
let mut v_6: Arc<String>;
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o0(a1, v_4, v_5, v_6);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_41: Arc<String>;
let mut t_42: Tstd_Option_c822ccc5;
let mut r_44: Tstrata_types_Result_862bda5f;
v_41 = __f0;
t_42 = (&*(a1.f_3))(v_41);
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_44 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_43: Tstrata_types_Value;
v_43 = __f0;
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_43)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_44;
}
__nm_Tstrata_types_Expr::C4 => {
let mut t_45: i64;
let mut t_46: Tstrata_types_Value;
t_45 = (&*(a1.f_4))(0u8);
t_46 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_45)) };
r_1260 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_46)) };
}
__nm_Tstrata_types_Expr::C5 => {
let mut t_47: Tstd_Option_ac72a09a;
let mut r_50: Tstrata_types_Result_862bda5f;
t_47 = (&*(a1.f_5))(0u8);
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_50 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_48: Arc<String>;
let mut t_49: Tstrata_types_Value;
v_48 = __f0;
t_49 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_48)) };
r_50 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_49)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_50;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_51: Tstrata_types_RoleId;
let mut t_52: u8;
let mut t_53: Tstrata_types_Value;
v_51 = __f0;
t_52 = (&*(a1.f_6))(v_51.f_0);
t_53 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_52)) };
r_1260 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_53)) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_54: Tstrata_types_Expr;
v_54 = __f0;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o1(v_54, a1);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_78: Arc<Vec<Tstrata_types_Expr>>;
let mut t_81: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>;
let mut t_82: Arc<Vec<Tstrata_types_Result_862bda5f>>;
let mut t_83: u64;
let mut t_84: u64;
let mut t_86: Arc<String>;
v_78 = __f0;
t_81 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_862bda5f { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_79(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>) };
t_82 = Arc::new(Vec::<Tstrata_types_Result_862bda5f>::new());
t_83 = 0u64;
t_84 = (v_78.len() as u64);
'l_L_85: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
if ((((t_83) >= (t_84)) as u8)) != 0 {
break 'l_L_85;
} else {
}
{ let __v = (&*(t_81.clone()))(v_78[__nm_ix(t_83)].clone()); __nm_push("strata.kernel.model_core.tenant_rule_language.eval", &mut t_82, __v); }
t_83 = (t_83).wrapping_add(1u64);
}
t_86 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k6cc620ca();
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u(t_82, 0u8, t_86);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_87: Arc<Vec<Tstrata_types_Expr>>;
let mut t_90: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>;
let mut t_91: Arc<Vec<Tstrata_types_Result_862bda5f>>;
let mut t_92: u64;
let mut t_93: u64;
let mut t_95: Arc<String>;
v_87 = __f0;
t_90 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_862bda5f { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_88(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>) };
t_91 = Arc::new(Vec::<Tstrata_types_Result_862bda5f>::new());
t_92 = 0u64;
t_93 = (v_87.len() as u64);
'l_L_94: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
if ((((t_92) >= (t_93)) as u8)) != 0 {
break 'l_L_94;
} else {
}
{ let __v = (&*(t_90.clone()))(v_87[__nm_ix(t_92)].clone()); __nm_push("strata.kernel.model_core.tenant_rule_language.eval", &mut t_91, __v); }
t_92 = (t_92).wrapping_add(1u64);
}
t_95 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k3fa2a6d1();
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u(t_91, 1u8, t_95);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_96: Tstrata_types_CmpOp;
let mut v_97: Tstrata_types_Expr;
let mut v_98: Tstrata_types_Expr;
v_96 = __f0;
v_97 = __f1;
v_98 = __f2;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o2(v_96, v_97, a1, v_98);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_160: Tstrata_types_Expr;
let mut v_161: Tstrata_types_Expr;
v_160 = __f0;
v_161 = __f1;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o3(v_160, a1, v_161);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_210: Tstrata_types_Expr;
let mut t_211: Tstrata_types_Result_862bda5f;
let mut r_222: Tstrata_types_Result_862bda5f;
v_210 = __f0;
t_211 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_210, a1);
{ let __nm_s = t_211;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_212: Tstrata_types_Value;
let mut r_219: u8;
let mut t_220: Tstrata_types_Value;
v_212 = __f0;
{ let __nm_s = v_212;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_219 = 1u8;
}
_ => {
r_219 = 0u8;
}
}
}
t_220 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(r_219)) };
r_222 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_220)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_221: Tstrata_types_EvalError;
v_221 = __f0;
r_222 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_221)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_222;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_223: Tstrata_types_Expr;
v_223 = __f0;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o4(v_223, a1);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_250: Tstrata_types_Expr;
v_250 = __f0;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o5(v_250, a1);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_274: Tstrata_types_Expr;
let mut v_275: Tstrata_types_Expr;
v_274 = __f0;
v_275 = __f1;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o6(v_274, a1, v_275);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_341: Tstrata_types_Expr;
let mut v_342: Tstrata_types_Expr;
v_341 = __f0;
v_342 = __f1;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o7(v_341, a1, v_342);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_403: Tstrata_types_Expr;
v_403 = __f0;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o8(v_403, a1);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_427: Tstrata_types_Expr;
v_427 = __f0;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o9(v_427, a1);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_451: Tstrata_types_Expr;
v_451 = __f0;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o10(v_451, a1);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_475: Tstrata_types_Expr;
let mut v_476: Tstrata_types_Expr;
let mut v_477: Tstrata_types_Expr;
let mut v_478: Tstrata_types_Expr;
v_475 = __f0;
v_476 = __f1;
v_477 = __f2;
v_478 = __f3;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o11(v_475, a1, v_476, v_477, v_478);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_555: Tstrata_types_Expr;
let mut v_556: Tstrata_types_Expr;
let mut v_557: Tstrata_types_Expr;
let mut t_558: Tstrata_types_Result_862bda5f;
let mut r_579: Tstrata_types_Result_862bda5f;
v_555 = __f0;
v_556 = __f1;
v_557 = __f2;
t_558 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_555, a1.clone());
{ let __nm_s = t_558;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_559: Tstrata_types_Value;
let mut r_577: Tstrata_types_Result_862bda5f;
let mut tcp_a0: Tstrata_types_Expr;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Env;
v_559 = __f0;
{ let __nm_s = v_559.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
tcp_a0 = v_557;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_560: u8;
let mut r_561: Tstrata_types_Result_862bda5f;
v_560 = __f0.clone();
if (v_560) != 0 {
tcp_a0 = v_556;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
tcp_a0 = v_557;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
r_577 = r_561;
}
_ => {
let mut t_563: Arc<String>;
let mut t_564: Tstrata_types_EvalError;
t_563 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd60cf957();
t_564 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_563, v_559);
r_577 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_564)) };
}
}
}
r_579 = r_577;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_578: Tstrata_types_EvalError;
v_578 = __f0;
r_579 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_578)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_579;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_580: Tstrata_types_ArithOp;
let mut v_581: Tstrata_types_Expr;
let mut v_582: Tstrata_types_Expr;
v_580 = __f0;
v_581 = __f1;
v_582 = __f2;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o12(v_580, v_581, a1, v_582);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_937: Tstrata_types_Expr;
let mut v_938: Tstrata_types_Expr;
v_937 = __f0;
v_938 = __f1;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o16(v_937, a1, v_938);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_1026: Tstrata_types_DurationUnit;
let mut v_1027: Tstrata_types_Expr;
v_1026 = __f0;
v_1027 = __f1;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o17(v_1026, v_1027, a1);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_1167: Tstrata_types_Expr;
let mut v_1168: Tstrata_types_Expr;
v_1167 = __f0;
v_1168 = __f1;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o21(v_1167, a1, v_1168);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_1234: Tstrata_types_Expr;
v_1234 = __f0;
r_1260 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o22(v_1234, a1);
}
_ => {
__nm_trap();
}
}
}
return r_1260;
}
}

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k048554b7__nm_init() -> Arc<String> {
return Arc::new(String::from("len"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k048554b7() -> Arc<String> { __nm_konst(5655708508314793567u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k048554b7", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k048554b7__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k1ca912af__nm_init() -> Arc<String> {
return Arc::new(String::from("days"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k1ca912af() -> Arc<String> { __nm_konst(17097673877637973407u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k1ca912af", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k1ca912af__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee__nm_init() -> Big {
let mut t_0: Big;
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee() -> Big { __nm_konst(1873121700806073455u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd() -> Tstrata_types_Result_862bda5f { __nm_konst(14637109238106649680u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k30d4061c__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k30d4061c() -> Arc<String> { __nm_konst(6170116279985501865u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k30d4061c", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k30d4061c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k3fa2a6d1__nm_init() -> Arc<String> {
return Arc::new(String::from("or"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k3fa2a6d1() -> Arc<String> { __nm_konst(3982796665776089275u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k3fa2a6d1", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k3fa2a6d1__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k4240f6c1__nm_init() -> Arc<String> {
return Arc::new(String::from("contains"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k4240f6c1() -> Arc<String> { __nm_konst(14402540869343577000u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k4240f6c1", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k4240f6c1__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266__nm_init() -> Tstd_Option_960e8fd3 {
return Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266() -> Tstd_Option_960e8fd3 { __nm_konst(6277968350924509868u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k4f0938d3__nm_init() -> Arc<String> {
return Arc::new(String::from("ancestor_of"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k4f0938d3() -> Arc<String> { __nm_konst(5961140531235693871u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k4f0938d3", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k4f0938d3__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k65f4634b__nm_init() -> Arc<String> {
return Arc::new(String::from("is_emoji"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k65f4634b() -> Arc<String> { __nm_konst(4592771499504031297u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k65f4634b", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k65f4634b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k6c64ff5b__nm_init() -> Arc<String> {
return Arc::new(String::from("false"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k6c64ff5b() -> Arc<String> { __nm_konst(7581054601953427634u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k6c64ff5b", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k6c64ff5b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k6cc620ca__nm_init() -> Arc<String> {
return Arc::new(String::from("and"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k6cc620ca() -> Arc<String> { __nm_konst(15999926337156224869u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k6cc620ca", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k6cc620ca__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k759ba599__nm_init() -> Arc<String> {
return Arc::new(String::from("ms_between"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k759ba599() -> Arc<String> { __nm_konst(13377238876538535969u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k759ba599", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k759ba599__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k8318950b__nm_init() -> Arc<String> {
return Arc::new(String::from("following a reference"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k8318950b() -> Arc<String> { __nm_konst(6396528867267747811u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k8318950b", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k8318950b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k8f60ae6f__nm_init() -> Arc<String> {
return Arc::new(String::from("concat"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k8f60ae6f() -> Arc<String> { __nm_konst(9786316005172937784u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k8f60ae6f", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k8f60ae6f__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k96425c01__nm_init() -> Arc<String> {
return Arc::new(String::from("minutes"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k96425c01() -> Arc<String> { __nm_konst(15618958452348701618u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k96425c01", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k96425c01__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_ka5932062__nm_init() -> Arc<String> {
return Arc::new(String::from("graphemes"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_ka5932062() -> Arc<String> { __nm_konst(14661070581604128779u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_ka5932062", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_ka5932062__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kae538d6c__nm_init() -> Arc<String> {
return Arc::new(String::from("true"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kae538d6c() -> Arc<String> { __nm_konst(6828703407087116004u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kae538d6c", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kae538d6c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kb1b4e907__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kb1b4e907() -> Arc<String> { __nm_konst(17199609681412527249u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kb1b4e907", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kb1b4e907__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kcd895430__nm_init() -> Arc<String> {
return Arc::new(String::from("hours"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kcd895430() -> Arc<String> { __nm_konst(9730635262208612318u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kcd895430", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kcd895430__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_EvalError;
t_0 = Tstrata_types_EvalError { f_0: Arc::new(String::from("string-too-long")) };
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f() -> Tstrata_types_Result_862bda5f { __nm_konst(12035264410531866611u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd60cf957__nm_init() -> Arc<String> {
return Arc::new(String::from("if"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd60cf957() -> Arc<String> { __nm_konst(6116288166636334565u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd60cf957", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd60cf957__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd6dce702__nm_init() -> Arc<String> {
return Arc::new(String::from("*"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd6dce702() -> Arc<String> { __nm_konst(2557301192274683624u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd6dce702", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd6dce702__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kda6efbdb__nm_init() -> Arc<String> {
return Arc::new(String::from("not"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kda6efbdb() -> Arc<String> { __nm_konst(3257817240353725121u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kda6efbdb", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kda6efbdb__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kde5b6dbc__nm_init() -> Arc<String> {
return Arc::new(String::from("+"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kde5b6dbc() -> Arc<String> { __nm_konst(16925068029312729167u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kde5b6dbc", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kde5b6dbc__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kdf9c821b__nm_init() -> Arc<String> {
return Arc::new(String::from("in"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kdf9c821b() -> Arc<String> { __nm_konst(8303042003463445123u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kdf9c821b", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kdf9c821b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kea5a115c__nm_init() -> Arc<String> {
return Arc::new(String::from("is_slug"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kea5a115c() -> Arc<String> { __nm_konst(14148226750340499449u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kea5a115c", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kea5a115c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kf89661b1__nm_init() -> Arc<String> {
return Arc::new(String::from("lower"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kf89661b1() -> Arc<String> { __nm_konst(16994646480181403458u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kf89661b1", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kf89661b1__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kfa81db29__nm_init() -> Arc<String> {
return Arc::new(String::from("starts_with"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kfa81db29() -> Arc<String> { __nm_konst(17219489230507901409u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kfa81db29", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kfa81db29__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_119(mut a0: Tstd_Ordering) -> u8 {
let mut r_120: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_120 = 1u8;
}
_ => {
r_120 = 0u8;
}
}
}
return r_120;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_130(mut a0: Tstd_Ordering) -> u8 {
let mut r_131: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_131 = 0u8;
}
_ => {
r_131 = 1u8;
}
}
}
return r_131;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_141(mut a0: Tstd_Ordering) -> u8 {
let mut r_142: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_142 = 1u8;
}
_ => {
r_142 = 0u8;
}
}
}
return r_142;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_152(mut a0: Tstd_Ordering) -> u8 {
let mut r_153: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_153 = 0u8;
}
_ => {
r_153 = 1u8;
}
}
}
return r_153;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_79(mut cp_80: Tstrata_kernel_model_core_tenant_rule_language_Env, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, cp_80);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_88(mut cp_89: Tstrata_kernel_model_core_tenant_rule_language_Env, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, cp_89);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o0(mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_4: Tstrata_types_Scope, mut v_5: Arc<String>, mut v_6: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut t_7: Tstd_Option_59b01493;
let mut r_40: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_7 = (&*(a1.f_0))(v_4.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59b01493::C0 => {
r_40 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
let mut v_8: Tstrata_kernel_model_core_tenant_rule_language_Record;
let mut t_9: Tstrata_types_Result_fb6d630f;
let mut r_39: Tstrata_types_Result_862bda5f;
v_8 = __f0;
t_9 = (&*(v_8.f_1))(v_5.clone());
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_10: Tstrata_types_Value;
let mut r_36: Tstrata_types_Result_862bda5f;
v_10 = __f0;
{ let __nm_s = v_10.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_36 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_23: Tstrata_types_RecordId;
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>;
let mut t_25: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>;
let mut t_26: Tstrata_types_Result_7ece02a5;
let mut r_32: Tstrata_types_Result_862bda5f;
v_23 = __f0.clone();
t_24 = (&*(a1.f_1))(v_4.clone());
t_25 = (&*(t_24))(v_5);
t_26 = (&*(t_25))(v_23);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7ece02a5::C0(__f0) => {
let mut v_27: Tstd_Option_59b01493;
let mut r_30: Tstrata_types_Result_862bda5f;
v_27 = __f0;
{ let __nm_s = v_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59b01493::C0 => {
r_30 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
let mut v_28: Tstrata_kernel_model_core_tenant_rule_language_Record;
let mut t_29: Tstd_Option_59b01493;
v_28 = __f0;
t_29 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(v_28)) };
r_30 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(t_29, v_4, v_6);
}
_ => {
__nm_trap();
}
}
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_7ece02a5::C1(__f0) => {
let mut v_31: Tstrata_types_EvalError;
v_31 = __f0;
r_32 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_32;
}
_ => {
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_EvalError;
t_12 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k8318950b();
t_13 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_12, v_10);
r_36 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_13)) };
}
}
}
r_39 = r_36;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_37: Arc<String>;
let mut t_38: Tstrata_types_EvalError;
v_37 = __f0;
t_38 = Tstrata_types_EvalError { f_0: v_37 };
r_39 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_40;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o1(mut v_54: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_55: Tstrata_types_Result_862bda5f;
let mut r_77: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_55 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_54, a1);
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_56: Tstrata_types_Value;
let mut r_75: Tstrata_types_Result_862bda5f;
v_56 = __f0;
{ let __nm_s = v_56.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_75 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_57: u8;
let mut t_58: u8;
let mut t_59: Tstrata_types_Value;
v_57 = __f0.clone();
t_58 = ((v_57) ^ (1u8));
t_59 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_58)) };
r_75 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_59)) };
}
_ => {
let mut t_61: Arc<String>;
let mut t_62: Tstrata_types_EvalError;
t_61 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kda6efbdb();
t_62 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_61, v_56);
r_75 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_62)) };
}
}
}
r_77 = r_75;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_76: Tstrata_types_EvalError;
v_76 = __f0;
r_77 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_76)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_77;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o10(mut v_451: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_452: Tstrata_types_Result_862bda5f;
let mut r_474: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_452 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_451, a1);
{ let __nm_s = t_452;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_453: Tstrata_types_Value;
let mut r_472: Tstrata_types_Result_862bda5f;
v_453 = __f0;
{ let __nm_s = v_453.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_472 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_460: Arc<String>;
let mut t_461: u8;
let mut t_462: Tstrata_types_Value;
v_460 = __f0.clone();
t_461 = k_strata_kernel_model_core_tenant_rule_lan_26aca3c2(v_460);
t_462 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_461)) };
r_472 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_462)) };
}
_ => {
let mut t_455: Arc<String>;
let mut t_456: Tstrata_types_EvalError;
t_455 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k65f4634b();
t_456 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_455, v_453);
r_472 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_456)) };
}
}
}
r_474 = r_472;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_473: Tstrata_types_EvalError;
v_473 = __f0;
r_474 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_473)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_474;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o11(mut v_475: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_476: Tstrata_types_Expr, mut v_477: Tstrata_types_Expr, mut v_478: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_479: Tstrata_types_Result_862bda5f;
let mut r_554: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_479 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_475, a1.clone());
{ let __nm_s = t_479;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_480: Tstrata_types_Value;
let mut t_481: Tstrata_types_Result_862bda5f;
let mut r_552: Tstrata_types_Result_862bda5f;
v_480 = __f0;
t_481 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_476, a1.clone());
{ let __nm_s = t_481;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_482: Tstrata_types_Value;
let mut t_483: Tstrata_types_Result_bf59562b;
let mut r_550: Tstrata_types_Result_862bda5f;
v_482 = __f0;
t_483 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_477);
{ let __nm_s = t_483;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_484: Arc<String>;
let mut t_485: Tstrata_types_Result_bf59562b;
let mut r_547: Tstrata_types_Result_862bda5f;
v_484 = __f0;
t_485 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_478);
{ let __nm_s = t_485;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_486: Arc<String>;
let mut r_493: u8;
let mut r_500: u8;
let mut t_501: u8;
let mut r_544: Tstrata_types_Result_862bda5f;
v_486 = __f0;
{ let __nm_s = v_480.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_493 = 1u8;
}
_ => {
r_493 = 0u8;
}
}
}
{ let __nm_s = v_482.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_500 = 1u8;
}
_ => {
r_500 = 0u8;
}
}
}
t_501 = ((r_493) | (r_500));
if (t_501) != 0 {
r_544 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_543: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_480.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_543 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_514: Tstrata_types_RecordId;
let mut r_539: Tstrata_types_Result_862bda5f;
v_514 = __f0.clone();
{ let __nm_s = v_482;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_539 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_527: Tstrata_types_RecordId;
let mut t_528: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>;
let mut t_529: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>;
let mut t_530: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>;
let mut t_531: Tstrata_types_Result_f9bc265d;
let mut r_535: Tstrata_types_Result_862bda5f;
v_527 = __f0;
t_528 = (&*(a1.f_2))(v_484);
t_529 = (&*(t_528))(v_486);
t_530 = (&*(t_529))(v_514);
t_531 = (&*(t_530))(v_527);
{ let __nm_s = t_531;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_532: u8;
let mut t_533: Tstrata_types_Value;
v_532 = __f0;
t_533 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(v_532)) };
r_535 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_533)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_534: Tstrata_types_EvalError;
v_534 = __f0;
r_535 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_534)) };
}
_ => {
__nm_trap();
}
}
}
r_539 = r_535;
}
_ => {
let mut t_516: Arc<String>;
let mut t_517: Tstrata_types_EvalError;
t_516 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k4f0938d3();
t_517 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_516, v_480);
r_539 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_517)) };
}
}
}
r_543 = r_539;
}
_ => {
let mut t_503: Arc<String>;
let mut t_504: Tstrata_types_EvalError;
t_503 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k4f0938d3();
t_504 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_503, v_480);
r_543 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_504)) };
}
}
}
r_544 = r_543;
}
r_547 = r_544;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_545: Arc<String>;
let mut t_546: Tstrata_types_EvalError;
v_545 = __f0;
t_546 = Tstrata_types_EvalError { f_0: v_545 };
r_547 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_546)) };
}
_ => {
__nm_trap();
}
}
}
r_550 = r_547;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_548: Arc<String>;
let mut t_549: Tstrata_types_EvalError;
v_548 = __f0;
t_549 = Tstrata_types_EvalError { f_0: v_548 };
r_550 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_549)) };
}
_ => {
__nm_trap();
}
}
}
r_552 = r_550;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_551: Tstrata_types_EvalError;
v_551 = __f0;
r_552 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_551)) };
}
_ => {
__nm_trap();
}
}
}
r_554 = r_552;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_553: Tstrata_types_EvalError;
v_553 = __f0;
r_554 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_553)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_554;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o12(mut v_580: Tstrata_types_ArithOp, mut v_581: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_582: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut r_936: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_580;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
r_936 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o13(v_581, a1, v_582);
}
__nm_Tstrata_types_ArithOp::C1 => {
r_936 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o14(v_581, a1, v_582);
}
__nm_Tstrata_types_ArithOp::C2 => {
r_936 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o15(v_581, a1, v_582);
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_936;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o13(mut v_581: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_582: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_583: Tstrata_types_Result_862bda5f;
let mut r_715: Tstrata_types_Result_862bda5f;
let mut r_936: Tstrata_types_Result_862bda5f;
t_583 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_581, a1.clone());
{ let __nm_s = t_583;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_584: Tstrata_types_Value;
let mut t_585: Tstrata_types_Result_862bda5f;
let mut r_713: Tstrata_types_Result_862bda5f;
v_584 = __f0;
t_585 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_582, a1);
{ let __nm_s = t_585;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_586: Tstrata_types_Value;
let mut r_593: u8;
let mut r_600: u8;
let mut t_601: u8;
let mut r_711: Tstrata_types_Result_862bda5f;
v_586 = __f0;
{ let __nm_s = v_584.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_593 = 1u8;
}
_ => {
r_593 = 0u8;
}
}
}
{ let __nm_s = v_586.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_600 = 1u8;
}
_ => {
r_600 = 0u8;
}
}
}
t_601 = ((r_593) | (r_600));
if (t_601) != 0 {
r_711 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_710: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_584.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_710 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_605: i64;
let mut r_651: Tstrata_types_Result_862bda5f;
v_605 = __f0.clone();
{ let __nm_s = v_586.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_651 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_609: i64;
let mut t_610: Tstrata_types_Result_bbb79185;
let mut r_638: Tstrata_types_Result_862bda5f;
v_609 = __f0.clone();
t_610 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_605);
{ let __nm_s = t_610;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_611: i64;
let mut t_612: Tstrata_types_Result_bbb79185;
let mut r_636: Tstrata_types_Result_862bda5f;
v_611 = __f0;
t_612 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_609);
{ let __nm_s = t_612;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_613: i64;
let mut t_614: Big;
let mut t_615: Big;
let mut t_616: Big;
let mut t_617: Big;
let mut t_618: u8;
let mut t_619: Big;
let mut t_620: Big;
let mut t_621: Big;
let mut t_622: Big;
let mut t_623: u8;
let mut t_624: u8;
let mut r_629: Tstd_Option_960e8fd3;
let mut t_630: Tstrata_types_Result_bbb79185;
let mut r_634: Tstrata_types_Result_862bda5f;
v_613 = __f0;
t_614 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_615 = __nm_bofs(((v_611) as i128));
t_616 = __nm_bofs(((v_613) as i128));
t_617 = __nm_badd(t_615, t_616);
t_618 = __nm_ble(t_614, t_617);
t_619 = __nm_bofs(((v_611) as i128));
t_620 = __nm_bofs(((v_613) as i128));
t_621 = __nm_badd(t_619, t_620);
t_622 = Big::S(9223372036854775807i64);
t_623 = __nm_ble(t_621, t_622);
t_624 = ((t_618) & (t_623));
if (t_624) != 0 {
let mut t_625: Big;
let mut t_626: Big;
let mut t_627: Big;
let mut t_628: i64;
t_625 = __nm_bofs(((v_611) as i128));
t_626 = __nm_bofs(((v_613) as i128));
t_627 = __nm_badd(t_625, t_626);
if (((__nm_blt(t_627.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_627.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_628 = ((__nm_btos(t_627)) as i64);
r_629 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_628)) };
} else {
r_629 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266();
}
t_630 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_629);
{ let __nm_s = t_630;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_631: i64;
let mut t_632: Tstrata_types_Value;
v_631 = __f0;
t_632 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_631)) };
r_634 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_632)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_633: Tstrata_types_EvalError;
v_633 = __f0;
r_634 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_633)) };
}
_ => {
__nm_trap();
}
}
}
r_636 = r_634;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_635: Tstrata_types_EvalError;
v_635 = __f0;
r_636 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_635)) };
}
_ => {
__nm_trap();
}
}
}
r_638 = r_636;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_637: Tstrata_types_EvalError;
v_637 = __f0;
r_638 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_637)) };
}
_ => {
__nm_trap();
}
}
}
r_651 = r_638;
}
_ => {
let mut t_607: Arc<String>;
let mut t_608: Tstrata_types_EvalError;
t_607 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kde5b6dbc();
t_608 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_607, v_586);
r_651 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_608)) };
}
}
}
r_710 = r_651;
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_655: i64;
let mut r_703: Tstrata_types_Result_862bda5f;
v_655 = __f0.clone();
{ let __nm_s = v_586.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_661: i64;
let mut t_662: Tstrata_types_Result_bbb79185;
let mut r_690: Tstrata_types_Result_862bda5f;
v_661 = __f0.clone();
t_662 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_655);
{ let __nm_s = t_662;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_663: i64;
let mut t_664: Tstrata_types_Result_bbb79185;
let mut r_688: Tstrata_types_Result_862bda5f;
v_663 = __f0;
t_664 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_661);
{ let __nm_s = t_664;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_665: i64;
let mut t_666: Big;
let mut t_667: Big;
let mut t_668: Big;
let mut t_669: Big;
let mut t_670: u8;
let mut t_671: Big;
let mut t_672: Big;
let mut t_673: Big;
let mut t_674: Big;
let mut t_675: u8;
let mut t_676: u8;
let mut r_681: Tstd_Option_960e8fd3;
let mut t_682: Tstrata_types_Result_bbb79185;
let mut r_686: Tstrata_types_Result_862bda5f;
v_665 = __f0;
t_666 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_667 = __nm_bofs(((v_663) as i128));
t_668 = __nm_bofs(((v_665) as i128));
t_669 = __nm_badd(t_667, t_668);
t_670 = __nm_ble(t_666, t_669);
t_671 = __nm_bofs(((v_663) as i128));
t_672 = __nm_bofs(((v_665) as i128));
t_673 = __nm_badd(t_671, t_672);
t_674 = Big::S(9223372036854775807i64);
t_675 = __nm_ble(t_673, t_674);
t_676 = ((t_670) & (t_675));
if (t_676) != 0 {
let mut t_677: Big;
let mut t_678: Big;
let mut t_679: Big;
let mut t_680: i64;
t_677 = __nm_bofs(((v_663) as i128));
t_678 = __nm_bofs(((v_665) as i128));
t_679 = __nm_badd(t_677, t_678);
if (((__nm_blt(t_679.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_679.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_680 = ((__nm_btos(t_679)) as i64);
r_681 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_680)) };
} else {
r_681 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266();
}
t_682 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_681);
{ let __nm_s = t_682;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_683: i64;
let mut t_684: Tstrata_types_Value;
v_683 = __f0;
t_684 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_683)) };
r_686 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_684)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_685: Tstrata_types_EvalError;
v_685 = __f0;
r_686 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_685)) };
}
_ => {
__nm_trap();
}
}
}
r_688 = r_686;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_687: Tstrata_types_EvalError;
v_687 = __f0;
r_688 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_687)) };
}
_ => {
__nm_trap();
}
}
}
r_690 = r_688;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_689: Tstrata_types_EvalError;
v_689 = __f0;
r_690 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_689)) };
}
_ => {
__nm_trap();
}
}
}
r_703 = r_690;
}
_ => {
let mut t_656: Arc<String>;
let mut t_657: Tstrata_types_EvalError;
t_656 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kde5b6dbc();
t_657 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_656, v_586);
r_703 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_657)) };
}
}
}
r_710 = r_703;
}
_ => {
let mut t_603: Arc<String>;
let mut t_604: Tstrata_types_EvalError;
t_603 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kde5b6dbc();
t_604 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_603, v_584);
r_710 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_604)) };
}
}
}
r_711 = r_710;
}
r_713 = r_711;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_712: Tstrata_types_EvalError;
v_712 = __f0;
r_713 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_712)) };
}
_ => {
__nm_trap();
}
}
}
r_715 = r_713;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_714: Tstrata_types_EvalError;
v_714 = __f0;
r_715 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_714)) };
}
_ => {
__nm_trap();
}
}
}
r_936 = r_715;
return r_936;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o14(mut v_581: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_582: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_716: Tstrata_types_Result_862bda5f;
let mut r_848: Tstrata_types_Result_862bda5f;
let mut r_936: Tstrata_types_Result_862bda5f;
t_716 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_581, a1.clone());
{ let __nm_s = t_716;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_717: Tstrata_types_Value;
let mut t_718: Tstrata_types_Result_862bda5f;
let mut r_846: Tstrata_types_Result_862bda5f;
v_717 = __f0;
t_718 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_582, a1);
{ let __nm_s = t_718;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_719: Tstrata_types_Value;
let mut r_726: u8;
let mut r_733: u8;
let mut t_734: u8;
let mut r_844: Tstrata_types_Result_862bda5f;
v_719 = __f0;
{ let __nm_s = v_717.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_726 = 1u8;
}
_ => {
r_726 = 0u8;
}
}
}
{ let __nm_s = v_719.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_733 = 1u8;
}
_ => {
r_733 = 0u8;
}
}
}
t_734 = ((r_726) | (r_733));
if (t_734) != 0 {
r_844 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_843: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_717.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_843 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_738: i64;
let mut r_784: Tstrata_types_Result_862bda5f;
v_738 = __f0.clone();
{ let __nm_s = v_719.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_784 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_742: i64;
let mut t_743: Tstrata_types_Result_bbb79185;
let mut r_771: Tstrata_types_Result_862bda5f;
v_742 = __f0.clone();
t_743 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_738);
{ let __nm_s = t_743;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_744: i64;
let mut t_745: Tstrata_types_Result_bbb79185;
let mut r_769: Tstrata_types_Result_862bda5f;
v_744 = __f0;
t_745 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_742);
{ let __nm_s = t_745;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_746: i64;
let mut t_747: Big;
let mut t_748: Big;
let mut t_749: Big;
let mut t_750: Big;
let mut t_751: u8;
let mut t_752: Big;
let mut t_753: Big;
let mut t_754: Big;
let mut t_755: Big;
let mut t_756: u8;
let mut t_757: u8;
let mut r_762: Tstd_Option_960e8fd3;
let mut t_763: Tstrata_types_Result_bbb79185;
let mut r_767: Tstrata_types_Result_862bda5f;
v_746 = __f0;
t_747 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_748 = __nm_bofs(((v_744) as i128));
t_749 = __nm_bofs(((v_746) as i128));
t_750 = __nm_bsub(t_748, t_749);
t_751 = __nm_ble(t_747, t_750);
t_752 = __nm_bofs(((v_744) as i128));
t_753 = __nm_bofs(((v_746) as i128));
t_754 = __nm_bsub(t_752, t_753);
t_755 = Big::S(9223372036854775807i64);
t_756 = __nm_ble(t_754, t_755);
t_757 = ((t_751) & (t_756));
if (t_757) != 0 {
let mut t_758: Big;
let mut t_759: Big;
let mut t_760: Big;
let mut t_761: i64;
t_758 = __nm_bofs(((v_744) as i128));
t_759 = __nm_bofs(((v_746) as i128));
t_760 = __nm_bsub(t_758, t_759);
if (((__nm_blt(t_760.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_760.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_761 = ((__nm_btos(t_760)) as i64);
r_762 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_761)) };
} else {
r_762 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266();
}
t_763 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_762);
{ let __nm_s = t_763;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_764: i64;
let mut t_765: Tstrata_types_Value;
v_764 = __f0;
t_765 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_764)) };
r_767 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_765)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_766: Tstrata_types_EvalError;
v_766 = __f0;
r_767 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_766)) };
}
_ => {
__nm_trap();
}
}
}
r_769 = r_767;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_768: Tstrata_types_EvalError;
v_768 = __f0;
r_769 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_768)) };
}
_ => {
__nm_trap();
}
}
}
r_771 = r_769;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_770: Tstrata_types_EvalError;
v_770 = __f0;
r_771 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_770)) };
}
_ => {
__nm_trap();
}
}
}
r_784 = r_771;
}
_ => {
let mut t_740: Arc<String>;
let mut t_741: Tstrata_types_EvalError;
t_740 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kb1b4e907();
t_741 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_740, v_719);
r_784 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_741)) };
}
}
}
r_843 = r_784;
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_788: i64;
let mut r_836: Tstrata_types_Result_862bda5f;
v_788 = __f0.clone();
{ let __nm_s = v_719.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_794: i64;
let mut t_795: Tstrata_types_Result_bbb79185;
let mut r_823: Tstrata_types_Result_862bda5f;
v_794 = __f0.clone();
t_795 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_788);
{ let __nm_s = t_795;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_796: i64;
let mut t_797: Tstrata_types_Result_bbb79185;
let mut r_821: Tstrata_types_Result_862bda5f;
v_796 = __f0;
t_797 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_794);
{ let __nm_s = t_797;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_798: i64;
let mut t_799: Big;
let mut t_800: Big;
let mut t_801: Big;
let mut t_802: Big;
let mut t_803: u8;
let mut t_804: Big;
let mut t_805: Big;
let mut t_806: Big;
let mut t_807: Big;
let mut t_808: u8;
let mut t_809: u8;
let mut r_814: Tstd_Option_960e8fd3;
let mut t_815: Tstrata_types_Result_bbb79185;
let mut r_819: Tstrata_types_Result_862bda5f;
v_798 = __f0;
t_799 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_800 = __nm_bofs(((v_796) as i128));
t_801 = __nm_bofs(((v_798) as i128));
t_802 = __nm_bsub(t_800, t_801);
t_803 = __nm_ble(t_799, t_802);
t_804 = __nm_bofs(((v_796) as i128));
t_805 = __nm_bofs(((v_798) as i128));
t_806 = __nm_bsub(t_804, t_805);
t_807 = Big::S(9223372036854775807i64);
t_808 = __nm_ble(t_806, t_807);
t_809 = ((t_803) & (t_808));
if (t_809) != 0 {
let mut t_810: Big;
let mut t_811: Big;
let mut t_812: Big;
let mut t_813: i64;
t_810 = __nm_bofs(((v_796) as i128));
t_811 = __nm_bofs(((v_798) as i128));
t_812 = __nm_bsub(t_810, t_811);
if (((__nm_blt(t_812.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_812.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_813 = ((__nm_btos(t_812)) as i64);
r_814 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_813)) };
} else {
r_814 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266();
}
t_815 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_814);
{ let __nm_s = t_815;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_816: i64;
let mut t_817: Tstrata_types_Value;
v_816 = __f0;
t_817 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_816)) };
r_819 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_817)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_818: Tstrata_types_EvalError;
v_818 = __f0;
r_819 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_818)) };
}
_ => {
__nm_trap();
}
}
}
r_821 = r_819;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_820: Tstrata_types_EvalError;
v_820 = __f0;
r_821 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_820)) };
}
_ => {
__nm_trap();
}
}
}
r_823 = r_821;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_822: Tstrata_types_EvalError;
v_822 = __f0;
r_823 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_822)) };
}
_ => {
__nm_trap();
}
}
}
r_836 = r_823;
}
_ => {
let mut t_789: Arc<String>;
let mut t_790: Tstrata_types_EvalError;
t_789 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kb1b4e907();
t_790 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_789, v_719);
r_836 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_790)) };
}
}
}
r_843 = r_836;
}
_ => {
let mut t_736: Arc<String>;
let mut t_737: Tstrata_types_EvalError;
t_736 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kb1b4e907();
t_737 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_736, v_717);
r_843 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_737)) };
}
}
}
r_844 = r_843;
}
r_846 = r_844;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_845: Tstrata_types_EvalError;
v_845 = __f0;
r_846 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_845)) };
}
_ => {
__nm_trap();
}
}
}
r_848 = r_846;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_847: Tstrata_types_EvalError;
v_847 = __f0;
r_848 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_847)) };
}
_ => {
__nm_trap();
}
}
}
r_936 = r_848;
return r_936;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o15(mut v_581: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_582: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_849: Tstrata_types_Result_862bda5f;
let mut r_935: Tstrata_types_Result_862bda5f;
let mut r_936: Tstrata_types_Result_862bda5f;
t_849 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_581, a1.clone());
{ let __nm_s = t_849;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_850: Tstrata_types_Value;
let mut t_851: Tstrata_types_Result_862bda5f;
let mut r_933: Tstrata_types_Result_862bda5f;
v_850 = __f0;
t_851 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_582, a1);
{ let __nm_s = t_851;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_852: Tstrata_types_Value;
let mut r_859: u8;
let mut r_866: u8;
let mut t_867: u8;
let mut r_931: Tstrata_types_Result_862bda5f;
v_852 = __f0;
{ let __nm_s = v_850.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_859 = 1u8;
}
_ => {
r_859 = 0u8;
}
}
}
{ let __nm_s = v_852.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_866 = 1u8;
}
_ => {
r_866 = 0u8;
}
}
}
t_867 = ((r_859) | (r_866));
if (t_867) != 0 {
r_931 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_930: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_850.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_930 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_871: i64;
let mut r_917: Tstrata_types_Result_862bda5f;
v_871 = __f0.clone();
{ let __nm_s = v_852.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_917 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_875: i64;
let mut t_876: Tstrata_types_Result_bbb79185;
let mut r_904: Tstrata_types_Result_862bda5f;
v_875 = __f0.clone();
t_876 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_871);
{ let __nm_s = t_876;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_877: i64;
let mut t_878: Tstrata_types_Result_bbb79185;
let mut r_902: Tstrata_types_Result_862bda5f;
v_877 = __f0;
t_878 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_875);
{ let __nm_s = t_878;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_879: i64;
let mut t_880: Big;
let mut t_881: Big;
let mut t_882: Big;
let mut t_883: Big;
let mut t_884: u8;
let mut t_885: Big;
let mut t_886: Big;
let mut t_887: Big;
let mut t_888: Big;
let mut t_889: u8;
let mut t_890: u8;
let mut r_895: Tstd_Option_960e8fd3;
let mut t_896: Tstrata_types_Result_bbb79185;
let mut r_900: Tstrata_types_Result_862bda5f;
v_879 = __f0;
t_880 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_881 = __nm_bofs(((v_877) as i128));
t_882 = __nm_bofs(((v_879) as i128));
t_883 = __nm_bmul(t_881, t_882);
t_884 = __nm_ble(t_880, t_883);
t_885 = __nm_bofs(((v_877) as i128));
t_886 = __nm_bofs(((v_879) as i128));
t_887 = __nm_bmul(t_885, t_886);
t_888 = Big::S(9223372036854775807i64);
t_889 = __nm_ble(t_887, t_888);
t_890 = ((t_884) & (t_889));
if (t_890) != 0 {
let mut t_891: Big;
let mut t_892: Big;
let mut t_893: Big;
let mut t_894: i64;
t_891 = __nm_bofs(((v_877) as i128));
t_892 = __nm_bofs(((v_879) as i128));
t_893 = __nm_bmul(t_891, t_892);
if (((__nm_blt(t_893.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_893.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_894 = ((__nm_btos(t_893)) as i64);
r_895 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_894)) };
} else {
r_895 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266();
}
t_896 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_895);
{ let __nm_s = t_896;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_897: i64;
let mut t_898: Tstrata_types_Value;
v_897 = __f0;
t_898 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_897)) };
r_900 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_898)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_899: Tstrata_types_EvalError;
v_899 = __f0;
r_900 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_899)) };
}
_ => {
__nm_trap();
}
}
}
r_902 = r_900;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_901: Tstrata_types_EvalError;
v_901 = __f0;
r_902 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_901)) };
}
_ => {
__nm_trap();
}
}
}
r_904 = r_902;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_903: Tstrata_types_EvalError;
v_903 = __f0;
r_904 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_903)) };
}
_ => {
__nm_trap();
}
}
}
r_917 = r_904;
}
_ => {
let mut t_873: Arc<String>;
let mut t_874: Tstrata_types_EvalError;
t_873 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd6dce702();
t_874 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_873, v_852);
r_917 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_874)) };
}
}
}
r_930 = r_917;
}
_ => {
let mut t_869: Arc<String>;
let mut t_870: Tstrata_types_EvalError;
t_869 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd6dce702();
t_870 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_869, v_850);
r_930 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_870)) };
}
}
}
r_931 = r_930;
}
r_933 = r_931;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_932: Tstrata_types_EvalError;
v_932 = __f0;
r_933 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_932)) };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_933;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_934: Tstrata_types_EvalError;
v_934 = __f0;
r_935 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_934)) };
}
_ => {
__nm_trap();
}
}
}
r_936 = r_935;
return r_936;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o16(mut v_937: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_938: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_939: Tstrata_types_Result_862bda5f;
let mut r_1025: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_939 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_937, a1.clone());
{ let __nm_s = t_939;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_940: Tstrata_types_Value;
let mut t_941: Tstrata_types_Result_862bda5f;
let mut r_1023: Tstrata_types_Result_862bda5f;
v_940 = __f0;
t_941 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_938, a1);
{ let __nm_s = t_941;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_942: Tstrata_types_Value;
let mut r_949: u8;
let mut r_956: u8;
let mut t_957: u8;
let mut r_1021: Tstrata_types_Result_862bda5f;
v_942 = __f0;
{ let __nm_s = v_940.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_949 = 1u8;
}
_ => {
r_949 = 0u8;
}
}
}
{ let __nm_s = v_942.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_956 = 1u8;
}
_ => {
r_956 = 0u8;
}
}
}
t_957 = ((r_949) | (r_956));
if (t_957) != 0 {
r_1021 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_1020: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_940.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1020 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_967: i64;
let mut r_1013: Tstrata_types_Result_862bda5f;
v_967 = __f0.clone();
{ let __nm_s = v_942.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1013 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_977: i64;
let mut t_978: Tstrata_types_Result_bbb79185;
let mut r_1006: Tstrata_types_Result_862bda5f;
v_977 = __f0.clone();
t_978 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_977);
{ let __nm_s = t_978;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_979: i64;
let mut t_980: Tstrata_types_Result_bbb79185;
let mut r_1004: Tstrata_types_Result_862bda5f;
v_979 = __f0;
t_980 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_967);
{ let __nm_s = t_980;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_981: i64;
let mut t_982: Big;
let mut t_983: Big;
let mut t_984: Big;
let mut t_985: Big;
let mut t_986: u8;
let mut t_987: Big;
let mut t_988: Big;
let mut t_989: Big;
let mut t_990: Big;
let mut t_991: u8;
let mut t_992: u8;
let mut r_997: Tstd_Option_960e8fd3;
let mut t_998: Tstrata_types_Result_bbb79185;
let mut r_1002: Tstrata_types_Result_862bda5f;
v_981 = __f0;
t_982 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_983 = __nm_bofs(((v_979) as i128));
t_984 = __nm_bofs(((v_981) as i128));
t_985 = __nm_bsub(t_983, t_984);
t_986 = __nm_ble(t_982, t_985);
t_987 = __nm_bofs(((v_979) as i128));
t_988 = __nm_bofs(((v_981) as i128));
t_989 = __nm_bsub(t_987, t_988);
t_990 = Big::S(9223372036854775807i64);
t_991 = __nm_ble(t_989, t_990);
t_992 = ((t_986) & (t_991));
if (t_992) != 0 {
let mut t_993: Big;
let mut t_994: Big;
let mut t_995: Big;
let mut t_996: i64;
t_993 = __nm_bofs(((v_979) as i128));
t_994 = __nm_bofs(((v_981) as i128));
t_995 = __nm_bsub(t_993, t_994);
if (((__nm_blt(t_995.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_995.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_996 = ((__nm_btos(t_995)) as i64);
r_997 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_996)) };
} else {
r_997 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266();
}
t_998 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_997);
{ let __nm_s = t_998;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_999: i64;
let mut t_1000: Tstrata_types_Value;
v_999 = __f0;
t_1000 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_999)) };
r_1002 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1000)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1001: Tstrata_types_EvalError;
v_1001 = __f0;
r_1002 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1001)) };
}
_ => {
__nm_trap();
}
}
}
r_1004 = r_1002;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1003: Tstrata_types_EvalError;
v_1003 = __f0;
r_1004 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1003)) };
}
_ => {
__nm_trap();
}
}
}
r_1006 = r_1004;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1005: Tstrata_types_EvalError;
v_1005 = __f0;
r_1006 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1005)) };
}
_ => {
__nm_trap();
}
}
}
r_1013 = r_1006;
}
_ => {
let mut t_969: Arc<String>;
let mut t_970: Tstrata_types_EvalError;
t_969 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k759ba599();
t_970 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_969, v_942);
r_1013 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_970)) };
}
}
}
r_1020 = r_1013;
}
_ => {
let mut t_959: Arc<String>;
let mut t_960: Tstrata_types_EvalError;
t_959 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k759ba599();
t_960 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_959, v_940);
r_1020 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_960)) };
}
}
}
r_1021 = r_1020;
}
r_1023 = r_1021;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1022: Tstrata_types_EvalError;
v_1022 = __f0;
r_1023 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1022)) };
}
_ => {
__nm_trap();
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
r_1260 = r_1025;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o17(mut v_1026: Tstrata_types_DurationUnit, mut v_1027: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut r_1166: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_1026;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
r_1166 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o18(v_1027, a1);
}
__nm_Tstrata_types_DurationUnit::C1 => {
r_1166 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o19(v_1027, a1);
}
__nm_Tstrata_types_DurationUnit::C2 => {
r_1166 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o20(v_1027, a1);
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_1166;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o18(mut v_1027: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_1028: Tstrata_types_Result_862bda5f;
let mut r_1073: Tstrata_types_Result_862bda5f;
let mut r_1166: Tstrata_types_Result_862bda5f;
t_1028 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1027, a1);
{ let __nm_s = t_1028;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1029: Tstrata_types_Value;
let mut r_1071: Tstrata_types_Result_862bda5f;
v_1029 = __f0;
{ let __nm_s = v_1029.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1071 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_1033: i64;
let mut t_1034: Tstrata_types_Result_bbb79185;
let mut r_1058: Tstrata_types_Result_862bda5f;
v_1033 = __f0.clone();
t_1034 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_1033);
{ let __nm_s = t_1034;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_1035: i64;
let mut t_1036: Big;
let mut t_1037: Big;
let mut t_1038: Big;
let mut t_1039: Big;
let mut t_1040: u8;
let mut t_1041: Big;
let mut t_1042: Big;
let mut t_1043: Big;
let mut t_1044: Big;
let mut t_1045: u8;
let mut t_1046: u8;
let mut r_1051: Tstd_Option_960e8fd3;
let mut t_1052: Tstrata_types_Result_bbb79185;
let mut r_1056: Tstrata_types_Result_862bda5f;
v_1035 = __f0;
t_1036 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_1037 = __nm_bofs(((v_1035) as i128));
t_1038 = Big::S(86400000i64);
t_1039 = __nm_bmul(t_1037, t_1038);
t_1040 = __nm_ble(t_1036, t_1039);
t_1041 = __nm_bofs(((v_1035) as i128));
t_1042 = Big::S(86400000i64);
t_1043 = __nm_bmul(t_1041, t_1042);
t_1044 = Big::S(9223372036854775807i64);
t_1045 = __nm_ble(t_1043, t_1044);
t_1046 = ((t_1040) & (t_1045));
if (t_1046) != 0 {
let mut t_1047: Big;
let mut t_1048: Big;
let mut t_1049: Big;
let mut t_1050: i64;
t_1047 = __nm_bofs(((v_1035) as i128));
t_1048 = Big::S(86400000i64);
t_1049 = __nm_bmul(t_1047, t_1048);
if (((__nm_blt(t_1049.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_1049.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_1050 = ((__nm_btos(t_1049)) as i64);
r_1051 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_1050)) };
} else {
r_1051 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266();
}
t_1052 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_1051);
{ let __nm_s = t_1052;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_1053: i64;
let mut t_1054: Tstrata_types_Value;
v_1053 = __f0;
t_1054 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_1053)) };
r_1056 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1054)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1055: Tstrata_types_EvalError;
v_1055 = __f0;
r_1056 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1055)) };
}
_ => {
__nm_trap();
}
}
}
r_1058 = r_1056;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1057: Tstrata_types_EvalError;
v_1057 = __f0;
r_1058 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1057)) };
}
_ => {
__nm_trap();
}
}
}
r_1071 = r_1058;
}
_ => {
let mut t_1031: Arc<String>;
let mut t_1032: Tstrata_types_EvalError;
t_1031 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k1ca912af();
t_1032 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_1031, v_1029);
r_1071 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1032)) };
}
}
}
r_1073 = r_1071;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1072: Tstrata_types_EvalError;
v_1072 = __f0;
r_1073 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1072)) };
}
_ => {
__nm_trap();
}
}
}
r_1166 = r_1073;
return r_1166;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o19(mut v_1027: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_1074: Tstrata_types_Result_862bda5f;
let mut r_1119: Tstrata_types_Result_862bda5f;
let mut r_1166: Tstrata_types_Result_862bda5f;
t_1074 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1027, a1);
{ let __nm_s = t_1074;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1075: Tstrata_types_Value;
let mut r_1117: Tstrata_types_Result_862bda5f;
v_1075 = __f0;
{ let __nm_s = v_1075.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1117 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_1079: i64;
let mut t_1080: Tstrata_types_Result_bbb79185;
let mut r_1104: Tstrata_types_Result_862bda5f;
v_1079 = __f0.clone();
t_1080 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_1079);
{ let __nm_s = t_1080;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_1081: i64;
let mut t_1082: Big;
let mut t_1083: Big;
let mut t_1084: Big;
let mut t_1085: Big;
let mut t_1086: u8;
let mut t_1087: Big;
let mut t_1088: Big;
let mut t_1089: Big;
let mut t_1090: Big;
let mut t_1091: u8;
let mut t_1092: u8;
let mut r_1097: Tstd_Option_960e8fd3;
let mut t_1098: Tstrata_types_Result_bbb79185;
let mut r_1102: Tstrata_types_Result_862bda5f;
v_1081 = __f0;
t_1082 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_1083 = __nm_bofs(((v_1081) as i128));
t_1084 = Big::S(3600000i64);
t_1085 = __nm_bmul(t_1083, t_1084);
t_1086 = __nm_ble(t_1082, t_1085);
t_1087 = __nm_bofs(((v_1081) as i128));
t_1088 = Big::S(3600000i64);
t_1089 = __nm_bmul(t_1087, t_1088);
t_1090 = Big::S(9223372036854775807i64);
t_1091 = __nm_ble(t_1089, t_1090);
t_1092 = ((t_1086) & (t_1091));
if (t_1092) != 0 {
let mut t_1093: Big;
let mut t_1094: Big;
let mut t_1095: Big;
let mut t_1096: i64;
t_1093 = __nm_bofs(((v_1081) as i128));
t_1094 = Big::S(3600000i64);
t_1095 = __nm_bmul(t_1093, t_1094);
if (((__nm_blt(t_1095.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_1095.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_1096 = ((__nm_btos(t_1095)) as i64);
r_1097 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_1096)) };
} else {
r_1097 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266();
}
t_1098 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_1097);
{ let __nm_s = t_1098;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_1099: i64;
let mut t_1100: Tstrata_types_Value;
v_1099 = __f0;
t_1100 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_1099)) };
r_1102 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1100)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1101: Tstrata_types_EvalError;
v_1101 = __f0;
r_1102 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1101)) };
}
_ => {
__nm_trap();
}
}
}
r_1104 = r_1102;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1103: Tstrata_types_EvalError;
v_1103 = __f0;
r_1104 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1103)) };
}
_ => {
__nm_trap();
}
}
}
r_1117 = r_1104;
}
_ => {
let mut t_1077: Arc<String>;
let mut t_1078: Tstrata_types_EvalError;
t_1077 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kcd895430();
t_1078 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_1077, v_1075);
r_1117 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1078)) };
}
}
}
r_1119 = r_1117;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1118: Tstrata_types_EvalError;
v_1118 = __f0;
r_1119 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1118)) };
}
_ => {
__nm_trap();
}
}
}
r_1166 = r_1119;
return r_1166;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o2(mut v_96: Tstrata_types_CmpOp, mut v_97: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_98: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut r_159: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
let mut t_99: Tstrata_types_Result_862bda5f;
let mut r_106: Tstrata_types_Result_862bda5f;
t_99 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_97, a1.clone());
{ let __nm_s = t_99;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_100: Tstrata_types_Value;
let mut t_101: Tstrata_types_Result_862bda5f;
let mut r_104: Tstrata_types_Result_862bda5f;
v_100 = __f0;
t_101 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_98, a1);
{ let __nm_s = t_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_102: Tstrata_types_Value;
v_102 = __f0;
r_104 = k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u(v_100, v_102, 1u8);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_103: Tstrata_types_EvalError;
v_103 = __f0;
r_104 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_105: Tstrata_types_EvalError;
v_105 = __f0;
r_106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_105)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_106;
}
__nm_Tstrata_types_CmpOp::C1 => {
let mut t_107: Tstrata_types_Result_862bda5f;
let mut r_114: Tstrata_types_Result_862bda5f;
t_107 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_97, a1.clone());
{ let __nm_s = t_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_108: Tstrata_types_Value;
let mut t_109: Tstrata_types_Result_862bda5f;
let mut r_112: Tstrata_types_Result_862bda5f;
v_108 = __f0;
t_109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_98, a1);
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_110: Tstrata_types_Value;
v_110 = __f0;
r_112 = k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u(v_108, v_110, 0u8);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_111: Tstrata_types_EvalError;
v_111 = __f0;
r_112 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_111)) };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_112;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_113: Tstrata_types_EvalError;
v_113 = __f0;
r_114 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_113)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_114;
}
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_115: Tstrata_types_Result_862bda5f;
let mut r_125: Tstrata_types_Result_862bda5f;
t_115 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_97, a1.clone());
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_116: Tstrata_types_Value;
let mut t_117: Tstrata_types_Result_862bda5f;
let mut r_123: Tstrata_types_Result_862bda5f;
v_116 = __f0;
t_117 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_98, a1);
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_118: Tstrata_types_Value;
let mut t_121: Arc<dyn Fn(Tstd_Ordering) -> u8>;
v_118 = __f0;
t_121 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_119(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_123 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_116, v_118, t_121);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_122: Tstrata_types_EvalError;
v_122 = __f0;
r_123 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_122)) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_123;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_124: Tstrata_types_EvalError;
v_124 = __f0;
r_125 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_124)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_125;
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_126: Tstrata_types_Result_862bda5f;
let mut r_136: Tstrata_types_Result_862bda5f;
t_126 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_97, a1.clone());
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_127: Tstrata_types_Value;
let mut t_128: Tstrata_types_Result_862bda5f;
let mut r_134: Tstrata_types_Result_862bda5f;
v_127 = __f0;
t_128 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_98, a1);
{ let __nm_s = t_128;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_129: Tstrata_types_Value;
let mut t_132: Arc<dyn Fn(Tstd_Ordering) -> u8>;
v_129 = __f0;
t_132 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_130(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_134 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_127, v_129, t_132);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_133: Tstrata_types_EvalError;
v_133 = __f0;
r_134 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_133)) };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_134;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_135: Tstrata_types_EvalError;
v_135 = __f0;
r_136 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_135)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_136;
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_137: Tstrata_types_Result_862bda5f;
let mut r_147: Tstrata_types_Result_862bda5f;
t_137 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_97, a1.clone());
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_138: Tstrata_types_Value;
let mut t_139: Tstrata_types_Result_862bda5f;
let mut r_145: Tstrata_types_Result_862bda5f;
v_138 = __f0;
t_139 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_98, a1);
{ let __nm_s = t_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_140: Tstrata_types_Value;
let mut t_143: Arc<dyn Fn(Tstd_Ordering) -> u8>;
v_140 = __f0;
t_143 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_141(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_145 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_138, v_140, t_143);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_144: Tstrata_types_EvalError;
v_144 = __f0;
r_145 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_144)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_145;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_146: Tstrata_types_EvalError;
v_146 = __f0;
r_147 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_146)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_147;
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_148: Tstrata_types_Result_862bda5f;
let mut r_158: Tstrata_types_Result_862bda5f;
t_148 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_97, a1.clone());
{ let __nm_s = t_148;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_149: Tstrata_types_Value;
let mut t_150: Tstrata_types_Result_862bda5f;
let mut r_156: Tstrata_types_Result_862bda5f;
v_149 = __f0;
t_150 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_98, a1);
{ let __nm_s = t_150;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_151: Tstrata_types_Value;
let mut t_154: Arc<dyn Fn(Tstd_Ordering) -> u8>;
v_151 = __f0;
t_154 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_152(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_156 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_149, v_151, t_154);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_155: Tstrata_types_EvalError;
v_155 = __f0;
r_156 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_155)) };
}
_ => {
__nm_trap();
}
}
}
r_158 = r_156;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_157: Tstrata_types_EvalError;
v_157 = __f0;
r_158 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_157)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_158;
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_159;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o20(mut v_1027: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_1120: Tstrata_types_Result_862bda5f;
let mut r_1165: Tstrata_types_Result_862bda5f;
let mut r_1166: Tstrata_types_Result_862bda5f;
t_1120 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1027, a1);
{ let __nm_s = t_1120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1121: Tstrata_types_Value;
let mut r_1163: Tstrata_types_Result_862bda5f;
v_1121 = __f0;
{ let __nm_s = v_1121.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1163 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_1125: i64;
let mut t_1126: Tstrata_types_Result_bbb79185;
let mut r_1150: Tstrata_types_Result_862bda5f;
v_1125 = __f0.clone();
t_1126 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_1125);
{ let __nm_s = t_1126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_1127: i64;
let mut t_1128: Big;
let mut t_1129: Big;
let mut t_1130: Big;
let mut t_1131: Big;
let mut t_1132: u8;
let mut t_1133: Big;
let mut t_1134: Big;
let mut t_1135: Big;
let mut t_1136: Big;
let mut t_1137: u8;
let mut t_1138: u8;
let mut r_1143: Tstd_Option_960e8fd3;
let mut t_1144: Tstrata_types_Result_bbb79185;
let mut r_1148: Tstrata_types_Result_862bda5f;
v_1127 = __f0;
t_1128 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_1129 = __nm_bofs(((v_1127) as i128));
t_1130 = Big::S(60000i64);
t_1131 = __nm_bmul(t_1129, t_1130);
t_1132 = __nm_ble(t_1128, t_1131);
t_1133 = __nm_bofs(((v_1127) as i128));
t_1134 = Big::S(60000i64);
t_1135 = __nm_bmul(t_1133, t_1134);
t_1136 = Big::S(9223372036854775807i64);
t_1137 = __nm_ble(t_1135, t_1136);
t_1138 = ((t_1132) & (t_1137));
if (t_1138) != 0 {
let mut t_1139: Big;
let mut t_1140: Big;
let mut t_1141: Big;
let mut t_1142: i64;
t_1139 = __nm_bofs(((v_1127) as i128));
t_1140 = Big::S(60000i64);
t_1141 = __nm_bmul(t_1139, t_1140);
if (((__nm_blt(t_1141.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_1141.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_1142 = ((__nm_btos(t_1141)) as i64);
r_1143 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_1142)) };
} else {
r_1143 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k499bc266();
}
t_1144 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_1143);
{ let __nm_s = t_1144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_1145: i64;
let mut t_1146: Tstrata_types_Value;
v_1145 = __f0;
t_1146 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_1145)) };
r_1148 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1146)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1147: Tstrata_types_EvalError;
v_1147 = __f0;
r_1148 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1147)) };
}
_ => {
__nm_trap();
}
}
}
r_1150 = r_1148;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1149: Tstrata_types_EvalError;
v_1149 = __f0;
r_1150 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1149)) };
}
_ => {
__nm_trap();
}
}
}
r_1163 = r_1150;
}
_ => {
let mut t_1123: Arc<String>;
let mut t_1124: Tstrata_types_EvalError;
t_1123 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k96425c01();
t_1124 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_1123, v_1121);
r_1163 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1124)) };
}
}
}
r_1165 = r_1163;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1164: Tstrata_types_EvalError;
v_1164 = __f0;
r_1165 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1164)) };
}
_ => {
__nm_trap();
}
}
}
r_1166 = r_1165;
return r_1166;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o21(mut v_1167: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_1168: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_1169: Tstrata_types_Result_862bda5f;
let mut r_1233: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_1169 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1167, a1.clone());
{ let __nm_s = t_1169;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1170: Tstrata_types_Value;
let mut t_1171: Tstrata_types_Result_862bda5f;
let mut r_1231: Tstrata_types_Result_862bda5f;
v_1170 = __f0;
t_1171 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1168, a1);
{ let __nm_s = t_1171;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1172: Tstrata_types_Value;
let mut r_1179: u8;
let mut r_1186: u8;
let mut t_1187: u8;
let mut r_1229: Tstrata_types_Result_862bda5f;
v_1172 = __f0;
{ let __nm_s = v_1170.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1179 = 1u8;
}
_ => {
r_1179 = 0u8;
}
}
}
{ let __nm_s = v_1172.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1186 = 1u8;
}
_ => {
r_1186 = 0u8;
}
}
}
t_1187 = ((r_1179) | (r_1186));
if (t_1187) != 0 {
r_1229 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_1228: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_1170.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1228 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_1194: Arc<String>;
let mut r_1218: Tstrata_types_Result_862bda5f;
v_1194 = __f0.clone();
{ let __nm_s = v_1172.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1218 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_1201: Arc<String>;
let mut t_1202: Big;
let mut t_1203: Arc<String>;
let mut t_1204: Big;
let mut t_1205: u8;
let mut r_1208: Tstrata_types_Result_862bda5f;
v_1201 = __f0.clone();
t_1202 = k_strata_kernel_model_core_tenant_rule_lan_ecc8bafc(0u8);
t_1203 = __nm_cat(v_1194.clone(), &*{v_1201.clone()});
t_1204 = __nm_bofu(((__nm_sblen(&*{t_1203})) as u128));
t_1205 = __nm_blt(t_1202, t_1204);
if (t_1205) != 0 {
r_1208 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f();
} else {
let mut t_1206: Arc<String>;
let mut t_1207: Tstrata_types_Value;
t_1206 = __nm_cat(v_1194, &*{v_1201});
t_1207 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1206)) };
r_1208 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1207)) };
}
r_1218 = r_1208;
}
_ => {
let mut t_1196: Arc<String>;
let mut t_1197: Tstrata_types_EvalError;
t_1196 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k8f60ae6f();
t_1197 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_1196, v_1172);
r_1218 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1197)) };
}
}
}
r_1228 = r_1218;
}
_ => {
let mut t_1189: Arc<String>;
let mut t_1190: Tstrata_types_EvalError;
t_1189 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k8f60ae6f();
t_1190 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_1189, v_1170);
r_1228 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1190)) };
}
}
}
r_1229 = r_1228;
}
r_1231 = r_1229;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1230: Tstrata_types_EvalError;
v_1230 = __f0;
r_1231 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1230)) };
}
_ => {
__nm_trap();
}
}
}
r_1233 = r_1231;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1232: Tstrata_types_EvalError;
v_1232 = __f0;
r_1233 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1232)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_1233;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o22(mut v_1234: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_1235: Tstrata_types_Result_862bda5f;
let mut r_1259: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_1235 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1234, a1);
{ let __nm_s = t_1235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1236: Tstrata_types_Value;
let mut r_1257: Tstrata_types_Result_862bda5f;
v_1236 = __f0;
{ let __nm_s = v_1236.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1257 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_1237: u8;
let mut r_1238: Arc<String>;
let mut t_1239: Tstrata_types_Value;
v_1237 = __f0.clone();
if (v_1237) != 0 {
r_1238 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kae538d6c();
} else {
r_1238 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k6c64ff5b();
}
t_1239 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(r_1238)) };
r_1257 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1239)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_1240: i64;
let mut t_1241: Big;
let mut t_1242: Arc<String>;
let mut t_1243: Tstrata_types_Value;
v_1240 = __f0.clone();
t_1241 = __nm_bofs(((v_1240) as i128));
t_1242 = __nm_bdec(t_1241);
t_1243 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1242)) };
r_1257 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1243)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_1244: Arc<String>;
let mut t_1245: Tstrata_types_Value;
v_1244 = __f0.clone();
t_1245 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_1244)) };
r_1257 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1245)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_1246: i64;
let mut t_1247: Big;
let mut t_1248: Arc<String>;
let mut t_1249: Tstrata_types_Value;
v_1246 = __f0.clone();
t_1247 = __nm_bofs(((v_1246) as i128));
t_1248 = __nm_bdec(t_1247);
t_1249 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1248)) };
r_1257 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1249)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_1250: Tstrata_types_RecordId;
let mut t_1251: Big;
let mut t_1252: Arc<String>;
let mut t_1253: Tstrata_types_Value;
v_1250 = __f0.clone();
t_1251 = __nm_bofu(((v_1250.f_0) as u128));
t_1252 = __nm_bdec(t_1251);
t_1253 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1252)) };
r_1257 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1253)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut t_1255: Arc<String>;
let mut t_1256: Tstrata_types_EvalError;
t_1255 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k30d4061c();
t_1256 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_1255, v_1236);
r_1257 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1256)) };
}
_ => {
__nm_trap();
}
}
}
r_1259 = r_1257;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1258: Tstrata_types_EvalError;
v_1258 = __f0;
r_1259 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1258)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_1259;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o3(mut v_160: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_161: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_162: Tstrata_types_Result_862bda5f;
let mut r_209: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_162 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_160, a1.clone());
{ let __nm_s = t_162;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_163: Tstrata_types_Value;
let mut t_164: Tstrata_types_Result_862bda5f;
let mut r_207: Tstrata_types_Result_862bda5f;
v_163 = __f0;
t_164 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_161, a1);
{ let __nm_s = t_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_165: Tstrata_types_Value;
let mut r_172: u8;
let mut r_179: u8;
let mut t_180: u8;
let mut r_205: Tstrata_types_Result_862bda5f;
v_165 = __f0;
{ let __nm_s = v_163.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_172 = 1u8;
}
_ => {
r_172 = 0u8;
}
}
}
{ let __nm_s = v_165.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_179 = 1u8;
}
_ => {
r_179 = 0u8;
}
}
}
t_180 = ((r_172) | (r_179));
if (t_180) != 0 {
r_205 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_204: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_165.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_204 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_196: Arc<Vec<Tstrata_types_Value>>;
let mut t_197: u8;
let mut t_199: u64;
let mut t_200: u64;
let mut t_203: Tstrata_types_Value;
v_196 = __f0.clone();
t_197 = 0u8;
t_199 = 0u64;
t_200 = (v_196.len() as u64);
'l_L_201: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
let mut t_198: Tstrata_types_Value;
let mut t_202: u8;
if ((((t_199) >= (t_200)) as u8)) != 0 {
break 'l_L_201;
} else {
}
t_198 = v_196[__nm_ix(t_199)].clone();
t_202 = k_strata_types_Value_eq_f48447d0_u(t_198, v_163.clone());
t_197 = ((t_197) | (t_202));
t_199 = (t_199).wrapping_add(1u64);
}
t_203 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_197)) };
r_204 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_203)) };
}
_ => {
let mut t_182: Arc<String>;
let mut t_183: Tstrata_types_EvalError;
t_182 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kdf9c821b();
t_183 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_182, v_165);
r_204 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_183)) };
}
}
}
r_205 = r_204;
}
r_207 = r_205;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_206: Tstrata_types_EvalError;
v_206 = __f0;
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
let mut v_208: Tstrata_types_EvalError;
v_208 = __f0;
r_209 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_208)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_209;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o4(mut v_223: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_224: Tstrata_types_Result_862bda5f;
let mut r_249: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_224 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_223, a1);
{ let __nm_s = t_224;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_225: Tstrata_types_Value;
let mut r_247: Tstrata_types_Result_862bda5f;
v_225 = __f0;
{ let __nm_s = v_225.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_247 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_232: Arc<String>;
let mut t_233: Arc<Vec<u32>>;
let mut t_234: Big;
let mut t_235: i64;
let mut t_236: Tstrata_types_Value;
v_232 = __f0.clone();
t_233 = k_std_str_chars_34ebed42(v_232);
t_234 = __nm_bofu(((({t_233}.len() as u64)) as u128));
if (((__nm_blt(t_234.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_234.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_235 = ((__nm_btos(t_234)) as i64);
t_236 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_235)) };
r_247 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_236)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_243: Arc<Vec<Tstrata_types_Value>>;
let mut t_244: Big;
let mut t_245: i64;
let mut t_246: Tstrata_types_Value;
v_243 = __f0.clone();
t_244 = __nm_bofu(((({v_243}.len() as u64)) as u128));
if (((__nm_blt(t_244.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_244.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_245 = ((__nm_btos(t_244)) as i64);
t_246 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_245)) };
r_247 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_246)) };
}
_ => {
let mut t_227: Arc<String>;
let mut t_228: Tstrata_types_EvalError;
t_227 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k048554b7();
t_228 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_227, v_225);
r_247 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_228)) };
}
}
}
r_249 = r_247;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_248: Tstrata_types_EvalError;
v_248 = __f0;
r_249 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_248)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_249;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o5(mut v_250: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_251: Tstrata_types_Result_862bda5f;
let mut r_273: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_251 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_250, a1);
{ let __nm_s = t_251;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_252: Tstrata_types_Value;
let mut r_271: Tstrata_types_Result_862bda5f;
v_252 = __f0;
{ let __nm_s = v_252.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_271 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_259: Arc<String>;
let mut t_260: Arc<String>;
let mut t_261: Tstrata_types_Value;
v_259 = __f0.clone();
t_260 = k_std_str_to_lowercase_dad1948f(v_259);
t_261 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_260)) };
r_271 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_261)) };
}
_ => {
let mut t_254: Arc<String>;
let mut t_255: Tstrata_types_EvalError;
t_254 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kf89661b1();
t_255 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_254, v_252);
r_271 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_255)) };
}
}
}
r_273 = r_271;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_272: Tstrata_types_EvalError;
v_272 = __f0;
r_273 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_272)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_273;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o6(mut v_274: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_275: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_276: Tstrata_types_Result_862bda5f;
let mut r_340: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_276 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_274, a1.clone());
{ let __nm_s = t_276;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_277: Tstrata_types_Value;
let mut t_278: Tstrata_types_Result_862bda5f;
let mut r_338: Tstrata_types_Result_862bda5f;
v_277 = __f0;
t_278 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_275, a1);
{ let __nm_s = t_278;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_279: Tstrata_types_Value;
let mut r_286: u8;
let mut r_293: u8;
let mut t_294: u8;
let mut r_336: Tstrata_types_Result_862bda5f;
v_279 = __f0;
{ let __nm_s = v_277.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_286 = 1u8;
}
_ => {
r_286 = 0u8;
}
}
}
{ let __nm_s = v_279.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_293 = 1u8;
}
_ => {
r_293 = 0u8;
}
}
}
t_294 = ((r_286) | (r_293));
if (t_294) != 0 {
r_336 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_335: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_277.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_335 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_301: Arc<String>;
let mut r_320: Tstrata_types_Result_862bda5f;
v_301 = __f0.clone();
{ let __nm_s = v_279;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_320 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_308: Arc<String>;
let mut t_309: u8;
let mut t_310: Tstrata_types_Value;
v_308 = __f0;
t_309 = k_std_str_contains_d3ca5232_u(v_301, v_308);
t_310 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_309)) };
r_320 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_310)) };
}
_ => {
let mut t_303: Arc<String>;
let mut t_304: Tstrata_types_EvalError;
t_303 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k4240f6c1();
t_304 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_303, v_277);
r_320 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_304)) };
}
}
}
r_335 = r_320;
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_327: Arc<Vec<Tstrata_types_Value>>;
let mut t_328: u8;
let mut t_330: u64;
let mut t_331: u64;
let mut t_334: Tstrata_types_Value;
v_327 = __f0.clone();
t_328 = 0u8;
t_330 = 0u64;
t_331 = (v_327.len() as u64);
'l_L_332: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
let mut t_329: Tstrata_types_Value;
let mut t_333: u8;
if ((((t_330) >= (t_331)) as u8)) != 0 {
break 'l_L_332;
} else {
}
t_329 = v_327[__nm_ix(t_330)].clone();
t_333 = k_strata_types_Value_eq_f48447d0_u(t_329, v_279.clone());
t_328 = ((t_328) | (t_333));
t_330 = (t_330).wrapping_add(1u64);
}
t_334 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_328)) };
r_335 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_334)) };
}
_ => {
let mut t_296: Arc<String>;
let mut t_297: Tstrata_types_EvalError;
t_296 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k4240f6c1();
t_297 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_296, v_277);
r_335 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_297)) };
}
}
}
r_336 = r_335;
}
r_338 = r_336;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_337: Tstrata_types_EvalError;
v_337 = __f0;
r_338 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_337)) };
}
_ => {
__nm_trap();
}
}
}
r_340 = r_338;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_339: Tstrata_types_EvalError;
v_339 = __f0;
r_340 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_339)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_340;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o7(mut v_341: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_342: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_343: Tstrata_types_Result_862bda5f;
let mut r_402: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_343 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_341, a1.clone());
{ let __nm_s = t_343;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_344: Tstrata_types_Value;
let mut t_345: Tstrata_types_Result_862bda5f;
let mut r_400: Tstrata_types_Result_862bda5f;
v_344 = __f0;
t_345 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_342, a1);
{ let __nm_s = t_345;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_346: Tstrata_types_Value;
let mut r_353: u8;
let mut r_360: u8;
let mut t_361: u8;
let mut r_398: Tstrata_types_Result_862bda5f;
v_346 = __f0;
{ let __nm_s = v_344.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_353 = 1u8;
}
_ => {
r_353 = 0u8;
}
}
}
{ let __nm_s = v_346.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_360 = 1u8;
}
_ => {
r_360 = 0u8;
}
}
}
t_361 = ((r_353) | (r_360));
if (t_361) != 0 {
r_398 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_397: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_344.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_397 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_368: Arc<String>;
let mut r_387: Tstrata_types_Result_862bda5f;
v_368 = __f0.clone();
{ let __nm_s = v_346;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_387 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_375: Arc<String>;
let mut t_376: u8;
let mut t_377: Tstrata_types_Value;
v_375 = __f0;
t_376 = k_std_str_starts_with_27c40306_u(v_368, v_375);
t_377 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_376)) };
r_387 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_377)) };
}
_ => {
let mut t_370: Arc<String>;
let mut t_371: Tstrata_types_EvalError;
t_370 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kfa81db29();
t_371 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_370, v_344);
r_387 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_371)) };
}
}
}
r_397 = r_387;
}
_ => {
let mut t_363: Arc<String>;
let mut t_364: Tstrata_types_EvalError;
t_363 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kfa81db29();
t_364 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_363, v_344);
r_397 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_364)) };
}
}
}
r_398 = r_397;
}
r_400 = r_398;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_399: Tstrata_types_EvalError;
v_399 = __f0;
r_400 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_399)) };
}
_ => {
__nm_trap();
}
}
}
r_402 = r_400;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_401: Tstrata_types_EvalError;
v_401 = __f0;
r_402 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_401)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_402;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o8(mut v_403: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_404: Tstrata_types_Result_862bda5f;
let mut r_426: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_404 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_403, a1);
{ let __nm_s = t_404;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_405: Tstrata_types_Value;
let mut r_424: Tstrata_types_Result_862bda5f;
v_405 = __f0;
{ let __nm_s = v_405.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_424 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_412: Arc<String>;
let mut t_413: u8;
let mut t_414: Tstrata_types_Value;
v_412 = __f0.clone();
t_413 = k_strata_kernel_model_core_tenant_rule_lan_138d018c(v_412);
t_414 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_413)) };
r_424 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_414)) };
}
_ => {
let mut t_407: Arc<String>;
let mut t_408: Tstrata_types_EvalError;
t_407 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kea5a115c();
t_408 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_407, v_405);
r_424 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_408)) };
}
}
}
r_426 = r_424;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_425: Tstrata_types_EvalError;
v_425 = __f0;
r_426 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_425)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_426;
return r_1260;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o9(mut v_427: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_428: Tstrata_types_Result_862bda5f;
let mut r_450: Tstrata_types_Result_862bda5f;
let mut r_1260: Tstrata_types_Result_862bda5f;
t_428 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_427, a1);
{ let __nm_s = t_428;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_429: Tstrata_types_Value;
let mut r_448: Tstrata_types_Result_862bda5f;
v_429 = __f0;
{ let __nm_s = v_429.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_448 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_436: Arc<String>;
let mut t_437: i64;
let mut t_438: Tstrata_types_Value;
v_436 = __f0.clone();
t_437 = k_strata_kernel_model_core_tenant_rule_lan_f87ea597(v_436);
t_438 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_437)) };
r_448 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_438)) };
}
_ => {
let mut t_431: Arc<String>;
let mut t_432: Tstrata_types_EvalError;
t_431 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_ka5932062();
t_432 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_431, v_429);
r_448 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_432)) };
}
}
}
r_450 = r_448;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_449: Tstrata_types_EvalError;
v_449 = __f0;
r_450 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_449)) };
}
_ => {
__nm_trap();
}
}
}
r_1260 = r_450;
return r_1260;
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_8d466fb3_kb661ee3f() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(11955579890530389516u64, "k_strata_kernel_model_core_tenant_rule_lan_8d466fb3_kb661ee3f", k_strata_kernel_model_core_tenant_rule_lan_8d466fb3_kb661ee3f__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_97668a25;
let mut r_676: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b(a0);
{ let __nm_s = t_0.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
let mut t_1: Arc<String>;
let mut t_2: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_types_Result_51e0da99;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k95bf7620();
t_2 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_3 = k_strata_kernel_debug_option_ebf99868_u(t_2, t_0.f_0);
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_4)) };
r_676 = Tstd_Tuple2_47d36745 { f_0: t_5, f_1: t_0.f_1 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_6: Tstrata_kernel_model_core_tenant_rule_language_Token;
v_6 = __f0.clone();
r_676 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o0(v_6, t_0);
}
_ => {
__nm_trap();
}
}
}
return r_676;
}

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0__nm_init() -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Value;
let mut t_1: Tstrata_types_Expr;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(0u8)) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_1)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0() -> Tstrata_types_Result_51e0da99 { __nm_konst(6346667656724848271u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k03ae181c__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k03ae181c() -> Arc<String> { __nm_konst(10830843153693566935u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k03ae181c", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k03ae181c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440__nm_init() -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Value;
let mut t_1: Tstrata_types_Expr;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_1)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440() -> Tstrata_types_Result_51e0da99 { __nm_konst(5076437449146327544u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k1eaf092a__nm_init() -> Arc<String> {
return Arc::new(String::from("days"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k1eaf092a() -> Arc<String> { __nm_konst(11307829675823287144u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k1eaf092a", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k1eaf092a__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k2e2e8ec2__nm_init() -> Tstrata_types_DurationUnit {
return Tstrata_types_DurationUnit { v: Arc::new(__nm_Tstrata_types_DurationUnit::C0) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k2e2e8ec2() -> Tstrata_types_DurationUnit { __nm_konst(6978187384483759883u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k2e2e8ec2", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k2e2e8ec2__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k30038147__nm_init() -> Arc<String> {
return Arc::new(String::from("ref"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k30038147() -> Arc<String> { __nm_konst(15345497552031889823u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k30038147", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k30038147__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k30e1ac08__nm_init() -> Arc<String> {
return Arc::new(String::from("has_role"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k30e1ac08() -> Arc<String> { __nm_konst(7956142172289025712u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k30e1ac08", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k30e1ac08__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3865cb5f__nm_init() -> Arc<String> {
return Arc::new(String::from("hours"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3865cb5f() -> Arc<String> { __nm_konst(4568302032522229219u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3865cb5f", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3865cb5f__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620__nm_init() -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Expr;
t_0 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620() -> Tstrata_types_Result_51e0da99 { __nm_konst(5966173062509147848u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3db37e09__nm_init() -> Arc<String> {
return Arc::new(String::from("concat"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3db37e09() -> Arc<String> { __nm_konst(10285770233419989627u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3db37e09", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3db37e09__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k404468bf__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown name "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k404468bf() -> Arc<String> { __nm_konst(7471487969871875003u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k404468bf", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k404468bf__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42__nm_init() -> Arc<String> {
return Arc::new(String::from(","));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42() -> Arc<String> { __nm_konst(8872967896925636887u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k57578c1a__nm_init() -> Arc<String> {
return Arc::new(String::from("minutes"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k57578c1a() -> Arc<String> { __nm_konst(13526657232368515086u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k57578c1a", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k57578c1a__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k5b591ff2__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k5b591ff2() -> Arc<String> { __nm_konst(6708182901854906332u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k5b591ff2", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k5b591ff2__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k5fe675f6__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k5fe675f6() -> Arc<String> { __nm_konst(16972140983922996379u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k5fe675f6", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k5fe675f6__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k62a1a53e__nm_init() -> Arc<String> {
return Arc::new(String::from("contains"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k62a1a53e() -> Arc<String> { __nm_konst(10829901887210892918u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k62a1a53e", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k62a1a53e__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef__nm_init() -> Arc<String> {
return Arc::new(String::from("("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef() -> Arc<String> { __nm_konst(15276020881605314210u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6f083358__nm_init() -> Arc<String> {
return Arc::new(String::from("is_emoji"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6f083358() -> Arc<String> { __nm_konst(7774593783710864623u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6f083358", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6f083358__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb() -> Arc<String> { __nm_konst(5716400944619884268u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k79e27e08__nm_init() -> Tstrata_types_Scope {
return Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k79e27e08() -> Tstrata_types_Scope { __nm_konst(4688041072571077636u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k79e27e08", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k79e27e08__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k7ed58159__nm_init() -> Tstrata_types_Scope {
return Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C2) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k7ed58159() -> Tstrata_types_Scope { __nm_konst(4420655333317376028u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k7ed58159", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k7ed58159__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k8c6c34ff__nm_init() -> Arc<String> {
return Arc::new(String::from("time"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k8c6c34ff() -> Arc<String> { __nm_konst(8033888397141250367u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k8c6c34ff", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k8c6c34ff__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k8f6ad657__nm_init() -> Tstrata_types_DurationUnit {
return Tstrata_types_DurationUnit { v: Arc::new(__nm_Tstrata_types_DurationUnit::C1) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k8f6ad657() -> Tstrata_types_DurationUnit { __nm_konst(10578625164906815898u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k8f6ad657", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k8f6ad657__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k928af437__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k928af437() -> Arc<String> { __nm_konst(14104051777506851023u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k928af437", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k928af437__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k95bf7620__nm_init() -> Arc<String> {
return Arc::new(String::from("unexpected "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k95bf7620() -> Arc<String> { __nm_konst(15279771029304608899u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k95bf7620", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k95bf7620__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1__nm_init() -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Value;
let mut t_1: Tstrata_types_Expr;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_1)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1() -> Tstrata_types_Result_51e0da99 { __nm_konst(5942785543939790791u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1", k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ka2b0ab6d__nm_init() -> Arc<String> {
return Arc::new(String::from("now"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ka2b0ab6d() -> Arc<String> { __nm_konst(10046379060954616339u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_ka2b0ab6d", k_strata_kernel_model_core_tenant_rule_lan_941e3562_ka2b0ab6d__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ka4a6896b__nm_init() -> Arc<String> {
return Arc::new(String::from("ms_between"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ka4a6896b() -> Arc<String> { __nm_konst(1268355151628612004u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_ka4a6896b", k_strata_kernel_model_core_tenant_rule_lan_941e3562_ka4a6896b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kab978e00__nm_init() -> Arc<String> {
return Arc::new(String::from("old"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kab978e00() -> Arc<String> { __nm_konst(15752391686825093945u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kab978e00", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kab978e00__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kb0f2fc49__nm_init() -> Arc<String> {
return Arc::new(String::from("starts_with"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kb0f2fc49() -> Arc<String> { __nm_konst(13117074521586310225u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kb0f2fc49", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kb0f2fc49__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kb257fb80__nm_init() -> Arc<String> {
return Arc::new(String::from("graphemes"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kb257fb80() -> Arc<String> { __nm_konst(2914633268491285708u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kb257fb80", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kb257fb80__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kbbb5bea7__nm_init() -> Tstrata_types_DurationUnit {
return Tstrata_types_DurationUnit { v: Arc::new(__nm_Tstrata_types_DurationUnit::C2) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kbbb5bea7() -> Tstrata_types_DurationUnit { __nm_konst(18000320599879415324u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kbbb5bea7", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kbbb5bea7__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1758a17__nm_init() -> Arc<String> {
return Arc::new(String::from("len"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1758a17() -> Arc<String> { __nm_konst(7152595733968099078u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1758a17", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1758a17__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1c42777__nm_init() -> Arc<String> {
return Arc::new(String::from("param"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1c42777() -> Arc<String> { __nm_konst(7999053574800696087u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1c42777", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1c42777__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1c50165__nm_init() -> Arc<String> {
return Arc::new(String::from("record"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1c50165() -> Arc<String> { __nm_konst(9727414195245772754u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1c50165", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1c50165__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e() -> Arc<String> { __nm_konst(7710657575675060829u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("a record id is not negative")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0() -> Tstrata_types_Result_51e0da99 { __nm_konst(3413875339293570558u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd2fbf848__nm_init() -> Arc<String> {
return Arc::new(String::from("is_slug"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd2fbf848() -> Arc<String> { __nm_konst(12871438191458629137u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd2fbf848", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd2fbf848__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd76d88a6__nm_init() -> Arc<String> {
return Arc::new(String::from("lower"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd76d88a6() -> Arc<String> { __nm_konst(6099406269355971767u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd76d88a6", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd76d88a6__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab__nm_init() -> Arc<Vec<Tstrata_types_Value>> {
return Arc::new(Vec::<Tstrata_types_Value>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab() -> Arc<Vec<Tstrata_types_Value>> { __nm_konst(3857509886010754713u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdfb65211__nm_init() -> Arc<String> {
return Arc::new(String::from("ancestor_of"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdfb65211() -> Arc<String> { __nm_konst(9445167556662732582u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdfb65211", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdfb65211__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke29ae64c__nm_init() -> Arc<String> {
return Arc::new(String::from("true"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke29ae64c() -> Arc<String> { __nm_konst(6131556251572667241u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke29ae64c", k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke29ae64c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke574092f__nm_init() -> Arc<String> {
return Arc::new(String::from("if"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke574092f() -> Arc<String> { __nm_konst(14554049059399390442u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke574092f", k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke574092f__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a__nm_init() -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Expr;
t_0 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C4) };
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a() -> Tstrata_types_Result_51e0da99 { __nm_konst(11496252448377805059u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a", k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ked15bd0c__nm_init() -> Arc<String> {
return Arc::new(String::from("new"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_ked15bd0c() -> Arc<String> { __nm_konst(1711568888570836219u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_ked15bd0c", k_strata_kernel_model_core_tenant_rule_lan_941e3562_ked15bd0c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf4526660__nm_init() -> Arc<String> {
return Arc::new(String::from("is_null"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf4526660() -> Arc<String> { __nm_konst(9855631112790278473u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf4526660", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf4526660__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf77b4c49__nm_init() -> Tstrata_types_Scope {
return Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C1) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf77b4c49() -> Tstrata_types_Scope { __nm_konst(13760549511505840271u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf77b4c49", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf77b4c49__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kfa0b071d__nm_init() -> Arc<String> {
return Arc::new(String::from("false"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_kfa0b071d() -> Arc<String> { __nm_konst(10915193462017729770u64, "k_strata_kernel_model_core_tenant_rule_lan_941e3562_kfa0b071d", k_strata_kernel_model_core_tenant_rule_lan_941e3562_kfa0b071d__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o0(mut v_6: Tstrata_kernel_model_core_tenant_rule_language_Token, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut r_675: Tstd_Tuple2_47d36745;
let mut r_676: Tstd_Tuple2_47d36745;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
let mut v_7: Arc<String>;
v_7 = __f0;
r_675 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o1(v_7, t_0);
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
let mut v_642: i64;
let mut t_643: Tstrata_types_Value;
let mut t_644: Tstrata_types_Expr;
let mut t_645: Tstrata_types_Result_51e0da99;
v_642 = __f0;
t_643 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_642)) };
t_644 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_643)) };
t_645 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_644)) };
r_675 = Tstd_Tuple2_47d36745 { f_0: t_645, f_1: t_0.f_1 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
let mut v_646: Arc<String>;
let mut t_647: Tstrata_types_Value;
let mut t_648: Tstrata_types_Expr;
let mut t_649: Tstrata_types_Result_51e0da99;
v_646 = __f0;
t_647 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_646)) };
t_648 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_647)) };
t_649 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_648)) };
r_675 = Tstd_Tuple2_47d36745 { f_0: t_649, f_1: t_0.f_1 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
let mut v_650: Arc<String>;
v_650 = __f0;
r_675 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o46(v_650, t_0);
}
_ => {
__nm_trap();
}
}
}
r_676 = r_675;
return r_676;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o1(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut r_641: Tstd_Tuple2_47d36745;
let mut r_675: Tstd_Tuple2_47d36745;
t_8 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke29ae64c();
t_9 = __nm_seq(&*{v_7.clone()}, &*{t_8});
if (t_9) != 0 {
let mut t_10: Tstrata_types_Result_51e0da99;
t_10 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440();
r_641 = Tstd_Tuple2_47d36745 { f_0: t_10, f_1: t_0.f_1 };
} else {
r_641 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o2(v_7, t_0);
}
r_675 = r_641;
return r_675;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o10(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_65: Arc<String>;
let mut t_66: u8;
let mut r_634: Tstd_Tuple2_47d36745;
let mut r_635: Tstd_Tuple2_47d36745;
t_65 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1c50165();
t_66 = __nm_seq(&*{v_7.clone()}, &*{t_65});
if (t_66) != 0 {
r_634 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o11(t_0);
} else {
r_634 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o12(v_7, t_0);
}
r_635 = r_634;
return r_635;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o11(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_67: Arc<String>;
let mut t_68: Tstd_Tuple2_39acfd07;
let mut r_91: Tstd_Tuple2_47d36745;
let mut r_634: Tstd_Tuple2_47d36745;
t_67 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_68 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_67);
{ let __nm_s = t_68.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_70: Tstd_Tuple2_9214bf06;
let mut r_88: Tstd_Tuple2_47d36745;
t_70 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_68.f_1);
{ let __nm_s = t_70.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstd_Tuple2_ba8de39a;
let mut r_85: Tstd_Tuple2_47d36745;
v_71 = __f0;
t_72 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_73 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_70.f_1, t_72);
if (t_73.f_0) != 0 {
let mut t_74: Tstd_Tuple2_9214bf06;
let mut r_81: Tstd_Tuple2_47d36745;
t_74 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_73.f_1);
{ let __nm_s = t_74.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_75: Arc<String>;
let mut t_76: Tstrata_types_Scope;
let mut t_77: Tstrata_types_Expr;
let mut t_78: Tstrata_types_Result_51e0da99;
v_75 = __f0;
t_76 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k79e27e08();
t_77 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(t_76, v_71, v_75)) };
t_78 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_77)) };
r_81 = Tstd_Tuple2_47d36745 { f_0: t_78, f_1: t_74.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_79: Arc<String>;
let mut t_80: Tstrata_types_Result_51e0da99;
v_79 = __f0;
t_80 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_79)) };
r_81 = Tstd_Tuple2_47d36745 { f_0: t_80, f_1: t_74.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_81;
} else {
let mut t_82: Tstrata_types_Scope;
let mut t_83: Tstrata_types_Expr;
let mut t_84: Tstrata_types_Result_51e0da99;
t_82 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k79e27e08();
t_83 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_82, v_71)) };
t_84 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_83)) };
r_85 = Tstd_Tuple2_47d36745 { f_0: t_84, f_1: t_73.f_1 };
}
r_88 = r_85;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_86: Arc<String>;
let mut t_87: Tstrata_types_Result_51e0da99;
v_86 = __f0;
t_87 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_86)) };
r_88 = Tstd_Tuple2_47d36745 { f_0: t_87, f_1: t_70.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_88;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_89: Arc<String>;
let mut t_90: Tstrata_types_Result_51e0da99;
v_89 = __f0;
t_90 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_89)) };
r_91 = Tstd_Tuple2_47d36745 { f_0: t_90, f_1: t_68.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_634 = r_91;
return r_634;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o12(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_92: Arc<String>;
let mut t_93: u8;
let mut r_633: Tstd_Tuple2_47d36745;
let mut r_634: Tstd_Tuple2_47d36745;
t_92 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kab978e00();
t_93 = __nm_seq(&*{v_7.clone()}, &*{t_92});
if (t_93) != 0 {
r_633 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o13(t_0);
} else {
r_633 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o14(v_7, t_0);
}
r_634 = r_633;
return r_634;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o13(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_94: Arc<String>;
let mut t_95: Tstd_Tuple2_39acfd07;
let mut r_118: Tstd_Tuple2_47d36745;
let mut r_633: Tstd_Tuple2_47d36745;
t_94 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_95 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_94);
{ let __nm_s = t_95.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_97: Tstd_Tuple2_9214bf06;
let mut r_115: Tstd_Tuple2_47d36745;
t_97 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_95.f_1);
{ let __nm_s = t_97.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Tstd_Tuple2_ba8de39a;
let mut r_112: Tstd_Tuple2_47d36745;
v_98 = __f0;
t_99 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_100 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_97.f_1, t_99);
if (t_100.f_0) != 0 {
let mut t_101: Tstd_Tuple2_9214bf06;
let mut r_108: Tstd_Tuple2_47d36745;
t_101 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_100.f_1);
{ let __nm_s = t_101.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_102: Arc<String>;
let mut t_103: Tstrata_types_Scope;
let mut t_104: Tstrata_types_Expr;
let mut t_105: Tstrata_types_Result_51e0da99;
v_102 = __f0;
t_103 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf77b4c49();
t_104 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(t_103, v_98, v_102)) };
t_105 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_104)) };
r_108 = Tstd_Tuple2_47d36745 { f_0: t_105, f_1: t_101.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_106: Arc<String>;
let mut t_107: Tstrata_types_Result_51e0da99;
v_106 = __f0;
t_107 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_106)) };
r_108 = Tstd_Tuple2_47d36745 { f_0: t_107, f_1: t_101.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_108;
} else {
let mut t_109: Tstrata_types_Scope;
let mut t_110: Tstrata_types_Expr;
let mut t_111: Tstrata_types_Result_51e0da99;
t_109 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf77b4c49();
t_110 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_109, v_98)) };
t_111 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_110)) };
r_112 = Tstd_Tuple2_47d36745 { f_0: t_111, f_1: t_100.f_1 };
}
r_115 = r_112;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_113: Arc<String>;
let mut t_114: Tstrata_types_Result_51e0da99;
v_113 = __f0;
t_114 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_113)) };
r_115 = Tstd_Tuple2_47d36745 { f_0: t_114, f_1: t_97.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_115;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_116: Arc<String>;
let mut t_117: Tstrata_types_Result_51e0da99;
v_116 = __f0;
t_117 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_116)) };
r_118 = Tstd_Tuple2_47d36745 { f_0: t_117, f_1: t_95.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_633 = r_118;
return r_633;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o14(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_119: Arc<String>;
let mut t_120: u8;
let mut r_632: Tstd_Tuple2_47d36745;
let mut r_633: Tstd_Tuple2_47d36745;
t_119 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ked15bd0c();
t_120 = __nm_seq(&*{v_7.clone()}, &*{t_119});
if (t_120) != 0 {
r_632 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o15(t_0);
} else {
r_632 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o16(v_7, t_0);
}
r_633 = r_632;
return r_633;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o15(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_121: Arc<String>;
let mut t_122: Tstd_Tuple2_39acfd07;
let mut r_145: Tstd_Tuple2_47d36745;
let mut r_632: Tstd_Tuple2_47d36745;
t_121 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_122 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_121);
{ let __nm_s = t_122.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_124: Tstd_Tuple2_9214bf06;
let mut r_142: Tstd_Tuple2_47d36745;
t_124 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_122.f_1);
{ let __nm_s = t_124.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Tstd_Tuple2_ba8de39a;
let mut r_139: Tstd_Tuple2_47d36745;
v_125 = __f0;
t_126 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_127 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_124.f_1, t_126);
if (t_127.f_0) != 0 {
let mut t_128: Tstd_Tuple2_9214bf06;
let mut r_135: Tstd_Tuple2_47d36745;
t_128 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_127.f_1);
{ let __nm_s = t_128.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_129: Arc<String>;
let mut t_130: Tstrata_types_Scope;
let mut t_131: Tstrata_types_Expr;
let mut t_132: Tstrata_types_Result_51e0da99;
v_129 = __f0;
t_130 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k7ed58159();
t_131 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(t_130, v_125, v_129)) };
t_132 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_131)) };
r_135 = Tstd_Tuple2_47d36745 { f_0: t_132, f_1: t_128.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_133: Arc<String>;
let mut t_134: Tstrata_types_Result_51e0da99;
v_133 = __f0;
t_134 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_133)) };
r_135 = Tstd_Tuple2_47d36745 { f_0: t_134, f_1: t_128.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_139 = r_135;
} else {
let mut t_136: Tstrata_types_Scope;
let mut t_137: Tstrata_types_Expr;
let mut t_138: Tstrata_types_Result_51e0da99;
t_136 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k7ed58159();
t_137 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_136, v_125)) };
t_138 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_137)) };
r_139 = Tstd_Tuple2_47d36745 { f_0: t_138, f_1: t_127.f_1 };
}
r_142 = r_139;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_140: Arc<String>;
let mut t_141: Tstrata_types_Result_51e0da99;
v_140 = __f0;
t_141 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_140)) };
r_142 = Tstd_Tuple2_47d36745 { f_0: t_141, f_1: t_124.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_142;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_143: Arc<String>;
let mut t_144: Tstrata_types_Result_51e0da99;
v_143 = __f0;
t_144 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_143)) };
r_145 = Tstd_Tuple2_47d36745 { f_0: t_144, f_1: t_122.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_632 = r_145;
return r_632;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o16(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_146: Arc<String>;
let mut t_147: u8;
let mut r_631: Tstd_Tuple2_47d36745;
let mut r_632: Tstd_Tuple2_47d36745;
t_146 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k8c6c34ff();
t_147 = __nm_seq(&*{v_7.clone()}, &*{t_146});
if (t_147) != 0 {
let mut t_148: Tstd_Tuple2_9bdd9158;
let mut r_155: Tstd_Tuple2_47d36745;
t_148 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f(t_0.f_1);
{ let __nm_s = t_148.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
let mut v_149: i64;
let mut t_150: Tstrata_types_Value;
let mut t_151: Tstrata_types_Expr;
let mut t_152: Tstrata_types_Result_51e0da99;
v_149 = __f0;
t_150 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_149)) };
t_151 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_150)) };
t_152 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_151)) };
r_155 = Tstd_Tuple2_47d36745 { f_0: t_152, f_1: t_148.f_1 };
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
let mut v_153: Arc<String>;
let mut t_154: Tstrata_types_Result_51e0da99;
v_153 = __f0;
t_154 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_153)) };
r_155 = Tstd_Tuple2_47d36745 { f_0: t_154, f_1: t_148.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_631 = r_155;
} else {
r_631 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o17(v_7, t_0);
}
r_632 = r_631;
return r_632;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o17(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_156: Arc<String>;
let mut t_157: u8;
let mut r_630: Tstd_Tuple2_47d36745;
let mut r_631: Tstd_Tuple2_47d36745;
t_156 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k30038147();
t_157 = __nm_seq(&*{v_7.clone()}, &*{t_156});
if (t_157) != 0 {
r_630 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o18(t_0);
} else {
r_630 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o19(v_7, t_0);
}
r_631 = r_630;
return r_631;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o18(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_158: Tstd_Tuple2_9bdd9158;
let mut r_171: Tstd_Tuple2_47d36745;
let mut r_630: Tstd_Tuple2_47d36745;
t_158 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f(t_0.f_1);
{ let __nm_s = t_158.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
let mut v_159: i64;
let mut t_160: u8;
let mut r_168: Tstd_Tuple2_47d36745;
v_159 = __f0;
t_160 = (((v_159) >= ((0u64 as i64))) as u8);
if (t_160) != 0 {
let mut t_161: Big;
let mut t_162: u64;
let mut t_163: Tstrata_types_RecordId;
let mut t_164: Tstrata_types_Value;
let mut t_165: Tstrata_types_Expr;
let mut t_166: Tstrata_types_Result_51e0da99;
t_161 = __nm_bofs(((v_159) as i128));
if (((__nm_blt(t_161.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_161.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.primary", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_162 = ((__nm_btos(t_161)) as u64);
t_163 = Tstrata_types_RecordId { f_0: t_162 };
t_164 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_163)) };
t_165 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_164)) };
t_166 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_165)) };
r_168 = Tstd_Tuple2_47d36745 { f_0: t_166, f_1: t_158.f_1 };
} else {
let mut t_167: Tstrata_types_Result_51e0da99;
t_167 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0();
r_168 = Tstd_Tuple2_47d36745 { f_0: t_167, f_1: t_158.f_1 };
}
r_171 = r_168;
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
let mut v_169: Arc<String>;
let mut t_170: Tstrata_types_Result_51e0da99;
v_169 = __f0;
t_170 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_169)) };
r_171 = Tstd_Tuple2_47d36745 { f_0: t_170, f_1: t_158.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_630 = r_171;
return r_630;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o19(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_172: Arc<String>;
let mut t_173: u8;
let mut r_629: Tstd_Tuple2_47d36745;
let mut r_630: Tstd_Tuple2_47d36745;
t_172 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf4526660();
t_173 = __nm_seq(&*{v_7.clone()}, &*{t_172});
if (t_173) != 0 {
r_629 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o20(t_0);
} else {
r_629 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o21(v_7, t_0);
}
r_630 = r_629;
return r_630;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o2(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_640: Tstd_Tuple2_47d36745;
let mut r_641: Tstd_Tuple2_47d36745;
t_11 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kfa0b071d();
t_12 = __nm_seq(&*{v_7.clone()}, &*{t_11});
if (t_12) != 0 {
let mut t_13: Tstrata_types_Result_51e0da99;
t_13 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0();
r_640 = Tstd_Tuple2_47d36745 { f_0: t_13, f_1: t_0.f_1 };
} else {
r_640 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o3(v_7, t_0);
}
r_641 = r_640;
return r_641;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o20(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_174: Arc<String>;
let mut t_175: Tstd_Tuple2_39acfd07;
let mut r_192: Tstd_Tuple2_47d36745;
let mut r_629: Tstd_Tuple2_47d36745;
t_174 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_175 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_174);
{ let __nm_s = t_175.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_177: Tstd_Tuple2_47d36745;
let mut r_189: Tstd_Tuple2_47d36745;
t_177 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_175.f_1);
{ let __nm_s = t_177.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_178: Tstrata_types_Expr;
let mut t_179: Arc<String>;
let mut t_180: Tstd_Tuple2_39acfd07;
let mut r_186: Tstd_Tuple2_47d36745;
v_178 = __f0;
t_179 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_180 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_177.f_1, t_179);
{ let __nm_s = t_180.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_182: Tstrata_types_Expr;
let mut t_183: Tstrata_types_Result_51e0da99;
t_182 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_178)) };
t_183 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_182)) };
r_186 = Tstd_Tuple2_47d36745 { f_0: t_183, f_1: t_180.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_184: Arc<String>;
let mut t_185: Tstrata_types_Result_51e0da99;
v_184 = __f0;
t_185 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_184)) };
r_186 = Tstd_Tuple2_47d36745 { f_0: t_185, f_1: t_180.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_189 = r_186;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_187: Arc<String>;
let mut t_188: Tstrata_types_Result_51e0da99;
v_187 = __f0;
t_188 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_187)) };
r_189 = Tstd_Tuple2_47d36745 { f_0: t_188, f_1: t_177.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_192 = r_189;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_190: Arc<String>;
let mut t_191: Tstrata_types_Result_51e0da99;
v_190 = __f0;
t_191 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_190)) };
r_192 = Tstd_Tuple2_47d36745 { f_0: t_191, f_1: t_175.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_629 = r_192;
return r_629;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o21(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_193: Arc<String>;
let mut t_194: u8;
let mut r_628: Tstd_Tuple2_47d36745;
let mut r_629: Tstd_Tuple2_47d36745;
t_193 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1758a17();
t_194 = __nm_seq(&*{v_7.clone()}, &*{t_193});
if (t_194) != 0 {
r_628 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o22(t_0);
} else {
r_628 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o23(v_7, t_0);
}
r_629 = r_628;
return r_629;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o22(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_195: Arc<String>;
let mut t_196: Tstd_Tuple2_39acfd07;
let mut r_213: Tstd_Tuple2_47d36745;
let mut r_628: Tstd_Tuple2_47d36745;
t_195 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_196 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_195);
{ let __nm_s = t_196.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_198: Tstd_Tuple2_47d36745;
let mut r_210: Tstd_Tuple2_47d36745;
t_198 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_196.f_1);
{ let __nm_s = t_198.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_199: Tstrata_types_Expr;
let mut t_200: Arc<String>;
let mut t_201: Tstd_Tuple2_39acfd07;
let mut r_207: Tstd_Tuple2_47d36745;
v_199 = __f0;
t_200 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_201 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_198.f_1, t_200);
{ let __nm_s = t_201.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_203: Tstrata_types_Expr;
let mut t_204: Tstrata_types_Result_51e0da99;
t_203 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_199)) };
t_204 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_203)) };
r_207 = Tstd_Tuple2_47d36745 { f_0: t_204, f_1: t_201.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_205: Arc<String>;
let mut t_206: Tstrata_types_Result_51e0da99;
v_205 = __f0;
t_206 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_205)) };
r_207 = Tstd_Tuple2_47d36745 { f_0: t_206, f_1: t_201.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_210 = r_207;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_208: Arc<String>;
let mut t_209: Tstrata_types_Result_51e0da99;
v_208 = __f0;
t_209 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_208)) };
r_210 = Tstd_Tuple2_47d36745 { f_0: t_209, f_1: t_198.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_213 = r_210;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_211: Arc<String>;
let mut t_212: Tstrata_types_Result_51e0da99;
v_211 = __f0;
t_212 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_211)) };
r_213 = Tstd_Tuple2_47d36745 { f_0: t_212, f_1: t_196.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_628 = r_213;
return r_628;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o23(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_214: Arc<String>;
let mut t_215: u8;
let mut r_627: Tstd_Tuple2_47d36745;
let mut r_628: Tstd_Tuple2_47d36745;
t_214 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd76d88a6();
t_215 = __nm_seq(&*{v_7.clone()}, &*{t_214});
if (t_215) != 0 {
r_627 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o24(t_0);
} else {
r_627 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o25(v_7, t_0);
}
r_628 = r_627;
return r_628;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o24(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_216: Arc<String>;
let mut t_217: Tstd_Tuple2_39acfd07;
let mut r_234: Tstd_Tuple2_47d36745;
let mut r_627: Tstd_Tuple2_47d36745;
t_216 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_217 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_216);
{ let __nm_s = t_217.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_219: Tstd_Tuple2_47d36745;
let mut r_231: Tstd_Tuple2_47d36745;
t_219 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_217.f_1);
{ let __nm_s = t_219.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_220: Tstrata_types_Expr;
let mut t_221: Arc<String>;
let mut t_222: Tstd_Tuple2_39acfd07;
let mut r_228: Tstd_Tuple2_47d36745;
v_220 = __f0;
t_221 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_222 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_219.f_1, t_221);
{ let __nm_s = t_222.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_224: Tstrata_types_Expr;
let mut t_225: Tstrata_types_Result_51e0da99;
t_224 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_220)) };
t_225 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_224)) };
r_228 = Tstd_Tuple2_47d36745 { f_0: t_225, f_1: t_222.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_226: Arc<String>;
let mut t_227: Tstrata_types_Result_51e0da99;
v_226 = __f0;
t_227 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_226)) };
r_228 = Tstd_Tuple2_47d36745 { f_0: t_227, f_1: t_222.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_231 = r_228;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_229: Arc<String>;
let mut t_230: Tstrata_types_Result_51e0da99;
v_229 = __f0;
t_230 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_229)) };
r_231 = Tstd_Tuple2_47d36745 { f_0: t_230, f_1: t_219.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_234 = r_231;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_232: Arc<String>;
let mut t_233: Tstrata_types_Result_51e0da99;
v_232 = __f0;
t_233 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_232)) };
r_234 = Tstd_Tuple2_47d36745 { f_0: t_233, f_1: t_217.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_627 = r_234;
return r_627;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o25(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_235: Arc<String>;
let mut t_236: u8;
let mut r_626: Tstd_Tuple2_47d36745;
let mut r_627: Tstd_Tuple2_47d36745;
t_235 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k62a1a53e();
t_236 = __nm_seq(&*{v_7.clone()}, &*{t_235});
if (t_236) != 0 {
r_626 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o26(t_0);
} else {
r_626 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o27(v_7, t_0);
}
r_627 = r_626;
return r_627;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o26(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_237: Arc<String>;
let mut t_238: Tstd_Tuple2_39acfd07;
let mut r_266: Tstd_Tuple2_47d36745;
let mut r_626: Tstd_Tuple2_47d36745;
t_237 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_238 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_237);
{ let __nm_s = t_238.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_240: Tstd_Tuple2_47d36745;
let mut r_263: Tstd_Tuple2_47d36745;
t_240 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_238.f_1);
{ let __nm_s = t_240.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_241: Tstrata_types_Expr;
let mut t_242: Arc<String>;
let mut t_243: Tstd_Tuple2_39acfd07;
let mut r_260: Tstd_Tuple2_47d36745;
v_241 = __f0;
t_242 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_243 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_240.f_1, t_242);
{ let __nm_s = t_243.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_245: Tstd_Tuple2_47d36745;
let mut r_257: Tstd_Tuple2_47d36745;
t_245 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_243.f_1);
{ let __nm_s = t_245.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_246: Tstrata_types_Expr;
let mut t_247: Arc<String>;
let mut t_248: Tstd_Tuple2_39acfd07;
let mut r_254: Tstd_Tuple2_47d36745;
v_246 = __f0;
t_247 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_248 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_245.f_1, t_247);
{ let __nm_s = t_248.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_250: Tstrata_types_Expr;
let mut t_251: Tstrata_types_Result_51e0da99;
t_250 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_241, v_246)) };
t_251 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_250)) };
r_254 = Tstd_Tuple2_47d36745 { f_0: t_251, f_1: t_248.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_252: Arc<String>;
let mut t_253: Tstrata_types_Result_51e0da99;
v_252 = __f0;
t_253 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_252)) };
r_254 = Tstd_Tuple2_47d36745 { f_0: t_253, f_1: t_248.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_257 = r_254;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_255: Arc<String>;
let mut t_256: Tstrata_types_Result_51e0da99;
v_255 = __f0;
t_256 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_255)) };
r_257 = Tstd_Tuple2_47d36745 { f_0: t_256, f_1: t_245.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_260 = r_257;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_258: Arc<String>;
let mut t_259: Tstrata_types_Result_51e0da99;
v_258 = __f0;
t_259 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_258)) };
r_260 = Tstd_Tuple2_47d36745 { f_0: t_259, f_1: t_243.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_263 = r_260;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_261: Arc<String>;
let mut t_262: Tstrata_types_Result_51e0da99;
v_261 = __f0;
t_262 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_261)) };
r_263 = Tstd_Tuple2_47d36745 { f_0: t_262, f_1: t_240.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_266 = r_263;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_264: Arc<String>;
let mut t_265: Tstrata_types_Result_51e0da99;
v_264 = __f0;
t_265 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_264)) };
r_266 = Tstd_Tuple2_47d36745 { f_0: t_265, f_1: t_238.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_626 = r_266;
return r_626;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o27(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_267: Arc<String>;
let mut t_268: u8;
let mut r_625: Tstd_Tuple2_47d36745;
let mut r_626: Tstd_Tuple2_47d36745;
t_267 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kb0f2fc49();
t_268 = __nm_seq(&*{v_7.clone()}, &*{t_267});
if (t_268) != 0 {
r_625 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o28(t_0);
} else {
r_625 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o29(v_7, t_0);
}
r_626 = r_625;
return r_626;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o28(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_269: Arc<String>;
let mut t_270: Tstd_Tuple2_39acfd07;
let mut r_298: Tstd_Tuple2_47d36745;
let mut r_625: Tstd_Tuple2_47d36745;
t_269 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_270 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_269);
{ let __nm_s = t_270.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_272: Tstd_Tuple2_47d36745;
let mut r_295: Tstd_Tuple2_47d36745;
t_272 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_270.f_1);
{ let __nm_s = t_272.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_273: Tstrata_types_Expr;
let mut t_274: Arc<String>;
let mut t_275: Tstd_Tuple2_39acfd07;
let mut r_292: Tstd_Tuple2_47d36745;
v_273 = __f0;
t_274 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_275 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_272.f_1, t_274);
{ let __nm_s = t_275.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_277: Tstd_Tuple2_47d36745;
let mut r_289: Tstd_Tuple2_47d36745;
t_277 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_275.f_1);
{ let __nm_s = t_277.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_278: Tstrata_types_Expr;
let mut t_279: Arc<String>;
let mut t_280: Tstd_Tuple2_39acfd07;
let mut r_286: Tstd_Tuple2_47d36745;
v_278 = __f0;
t_279 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_280 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_277.f_1, t_279);
{ let __nm_s = t_280.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_282: Tstrata_types_Expr;
let mut t_283: Tstrata_types_Result_51e0da99;
t_282 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_273, v_278)) };
t_283 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_282)) };
r_286 = Tstd_Tuple2_47d36745 { f_0: t_283, f_1: t_280.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_284: Arc<String>;
let mut t_285: Tstrata_types_Result_51e0da99;
v_284 = __f0;
t_285 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_284)) };
r_286 = Tstd_Tuple2_47d36745 { f_0: t_285, f_1: t_280.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_289 = r_286;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_287: Arc<String>;
let mut t_288: Tstrata_types_Result_51e0da99;
v_287 = __f0;
t_288 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_287)) };
r_289 = Tstd_Tuple2_47d36745 { f_0: t_288, f_1: t_277.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_292 = r_289;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_290: Arc<String>;
let mut t_291: Tstrata_types_Result_51e0da99;
v_290 = __f0;
t_291 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_290)) };
r_292 = Tstd_Tuple2_47d36745 { f_0: t_291, f_1: t_275.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_295 = r_292;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_293: Arc<String>;
let mut t_294: Tstrata_types_Result_51e0da99;
v_293 = __f0;
t_294 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_293)) };
r_295 = Tstd_Tuple2_47d36745 { f_0: t_294, f_1: t_272.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_298 = r_295;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_296: Arc<String>;
let mut t_297: Tstrata_types_Result_51e0da99;
v_296 = __f0;
t_297 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_296)) };
r_298 = Tstd_Tuple2_47d36745 { f_0: t_297, f_1: t_270.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_625 = r_298;
return r_625;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o29(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_299: Arc<String>;
let mut t_300: u8;
let mut r_624: Tstd_Tuple2_47d36745;
let mut r_625: Tstd_Tuple2_47d36745;
t_299 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd2fbf848();
t_300 = __nm_seq(&*{v_7.clone()}, &*{t_299});
if (t_300) != 0 {
r_624 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o30(t_0);
} else {
r_624 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o31(v_7, t_0);
}
r_625 = r_624;
return r_625;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o3(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_14: Arc<String>;
let mut t_15: u8;
let mut r_639: Tstd_Tuple2_47d36745;
let mut r_640: Tstd_Tuple2_47d36745;
t_14 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k928af437();
t_15 = __nm_seq(&*{v_7.clone()}, &*{t_14});
if (t_15) != 0 {
let mut t_16: Tstrata_types_Result_51e0da99;
t_16 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1();
r_639 = Tstd_Tuple2_47d36745 { f_0: t_16, f_1: t_0.f_1 };
} else {
r_639 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o4(v_7, t_0);
}
r_640 = r_639;
return r_640;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o30(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_301: Arc<String>;
let mut t_302: Tstd_Tuple2_39acfd07;
let mut r_319: Tstd_Tuple2_47d36745;
let mut r_624: Tstd_Tuple2_47d36745;
t_301 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_302 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_301);
{ let __nm_s = t_302.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_304: Tstd_Tuple2_47d36745;
let mut r_316: Tstd_Tuple2_47d36745;
t_304 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_302.f_1);
{ let __nm_s = t_304.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_305: Tstrata_types_Expr;
let mut t_306: Arc<String>;
let mut t_307: Tstd_Tuple2_39acfd07;
let mut r_313: Tstd_Tuple2_47d36745;
v_305 = __f0;
t_306 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_307 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_304.f_1, t_306);
{ let __nm_s = t_307.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_309: Tstrata_types_Expr;
let mut t_310: Tstrata_types_Result_51e0da99;
t_309 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_305)) };
t_310 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_309)) };
r_313 = Tstd_Tuple2_47d36745 { f_0: t_310, f_1: t_307.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_311: Arc<String>;
let mut t_312: Tstrata_types_Result_51e0da99;
v_311 = __f0;
t_312 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_311)) };
r_313 = Tstd_Tuple2_47d36745 { f_0: t_312, f_1: t_307.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_316 = r_313;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_314: Arc<String>;
let mut t_315: Tstrata_types_Result_51e0da99;
v_314 = __f0;
t_315 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_314)) };
r_316 = Tstd_Tuple2_47d36745 { f_0: t_315, f_1: t_304.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_319 = r_316;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_317: Arc<String>;
let mut t_318: Tstrata_types_Result_51e0da99;
v_317 = __f0;
t_318 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_317)) };
r_319 = Tstd_Tuple2_47d36745 { f_0: t_318, f_1: t_302.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_624 = r_319;
return r_624;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o31(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_320: Arc<String>;
let mut t_321: u8;
let mut r_623: Tstd_Tuple2_47d36745;
let mut r_624: Tstd_Tuple2_47d36745;
t_320 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kb257fb80();
t_321 = __nm_seq(&*{v_7.clone()}, &*{t_320});
if (t_321) != 0 {
r_623 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o32(t_0);
} else {
r_623 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o33(v_7, t_0);
}
r_624 = r_623;
return r_624;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o32(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_322: Arc<String>;
let mut t_323: Tstd_Tuple2_39acfd07;
let mut r_340: Tstd_Tuple2_47d36745;
let mut r_623: Tstd_Tuple2_47d36745;
t_322 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_323 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_322);
{ let __nm_s = t_323.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_325: Tstd_Tuple2_47d36745;
let mut r_337: Tstd_Tuple2_47d36745;
t_325 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_323.f_1);
{ let __nm_s = t_325.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_326: Tstrata_types_Expr;
let mut t_327: Arc<String>;
let mut t_328: Tstd_Tuple2_39acfd07;
let mut r_334: Tstd_Tuple2_47d36745;
v_326 = __f0;
t_327 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_328 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_325.f_1, t_327);
{ let __nm_s = t_328.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_330: Tstrata_types_Expr;
let mut t_331: Tstrata_types_Result_51e0da99;
t_330 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_326)) };
t_331 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_330)) };
r_334 = Tstd_Tuple2_47d36745 { f_0: t_331, f_1: t_328.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_332: Arc<String>;
let mut t_333: Tstrata_types_Result_51e0da99;
v_332 = __f0;
t_333 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_332)) };
r_334 = Tstd_Tuple2_47d36745 { f_0: t_333, f_1: t_328.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_337 = r_334;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_335: Arc<String>;
let mut t_336: Tstrata_types_Result_51e0da99;
v_335 = __f0;
t_336 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_335)) };
r_337 = Tstd_Tuple2_47d36745 { f_0: t_336, f_1: t_325.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_340 = r_337;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_338: Arc<String>;
let mut t_339: Tstrata_types_Result_51e0da99;
v_338 = __f0;
t_339 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_338)) };
r_340 = Tstd_Tuple2_47d36745 { f_0: t_339, f_1: t_323.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_623 = r_340;
return r_623;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o33(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_341: Arc<String>;
let mut t_342: u8;
let mut r_622: Tstd_Tuple2_47d36745;
let mut r_623: Tstd_Tuple2_47d36745;
t_341 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6f083358();
t_342 = __nm_seq(&*{v_7.clone()}, &*{t_341});
if (t_342) != 0 {
r_622 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o34(t_0);
} else {
r_622 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o35(v_7, t_0);
}
r_623 = r_622;
return r_623;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o34(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_343: Arc<String>;
let mut t_344: Tstd_Tuple2_39acfd07;
let mut r_361: Tstd_Tuple2_47d36745;
let mut r_622: Tstd_Tuple2_47d36745;
t_343 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_344 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_343);
{ let __nm_s = t_344.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_346: Tstd_Tuple2_47d36745;
let mut r_358: Tstd_Tuple2_47d36745;
t_346 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_344.f_1);
{ let __nm_s = t_346.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_347: Tstrata_types_Expr;
let mut t_348: Arc<String>;
let mut t_349: Tstd_Tuple2_39acfd07;
let mut r_355: Tstd_Tuple2_47d36745;
v_347 = __f0;
t_348 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_349 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_346.f_1, t_348);
{ let __nm_s = t_349.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_351: Tstrata_types_Expr;
let mut t_352: Tstrata_types_Result_51e0da99;
t_351 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_347)) };
t_352 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_351)) };
r_355 = Tstd_Tuple2_47d36745 { f_0: t_352, f_1: t_349.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_353: Arc<String>;
let mut t_354: Tstrata_types_Result_51e0da99;
v_353 = __f0;
t_354 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_353)) };
r_355 = Tstd_Tuple2_47d36745 { f_0: t_354, f_1: t_349.f_1 };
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
r_358 = Tstd_Tuple2_47d36745 { f_0: t_357, f_1: t_346.f_1 };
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
r_361 = Tstd_Tuple2_47d36745 { f_0: t_360, f_1: t_344.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_622 = r_361;
return r_622;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o35(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_362: Arc<String>;
let mut t_363: u8;
let mut r_621: Tstd_Tuple2_47d36745;
let mut r_622: Tstd_Tuple2_47d36745;
t_362 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdfb65211();
t_363 = __nm_seq(&*{v_7.clone()}, &*{t_362});
if (t_363) != 0 {
r_621 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o36(t_0);
} else {
r_621 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o37(v_7, t_0);
}
r_622 = r_621;
return r_622;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o36(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_364: Arc<String>;
let mut t_365: Tstd_Tuple2_39acfd07;
let mut r_415: Tstd_Tuple2_47d36745;
let mut r_621: Tstd_Tuple2_47d36745;
t_364 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_365 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_364);
{ let __nm_s = t_365.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_367: Tstd_Tuple2_47d36745;
let mut r_412: Tstd_Tuple2_47d36745;
t_367 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_365.f_1);
{ let __nm_s = t_367.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_368: Tstrata_types_Expr;
let mut t_369: Arc<String>;
let mut t_370: Tstd_Tuple2_39acfd07;
let mut r_409: Tstd_Tuple2_47d36745;
v_368 = __f0;
t_369 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_370 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_367.f_1, t_369);
{ let __nm_s = t_370.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_372: Tstd_Tuple2_47d36745;
let mut r_406: Tstd_Tuple2_47d36745;
t_372 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_370.f_1);
{ let __nm_s = t_372.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_373: Tstrata_types_Expr;
let mut t_374: Arc<String>;
let mut t_375: Tstd_Tuple2_39acfd07;
let mut r_403: Tstd_Tuple2_47d36745;
v_373 = __f0;
t_374 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_375 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_372.f_1, t_374);
{ let __nm_s = t_375.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_377: Tstd_Tuple2_47d36745;
let mut r_400: Tstd_Tuple2_47d36745;
t_377 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_375.f_1);
{ let __nm_s = t_377.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_378: Tstrata_types_Expr;
let mut t_379: Arc<String>;
let mut t_380: Tstd_Tuple2_39acfd07;
let mut r_397: Tstd_Tuple2_47d36745;
v_378 = __f0;
t_379 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_380 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_377.f_1, t_379);
{ let __nm_s = t_380.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_382: Tstd_Tuple2_47d36745;
let mut r_394: Tstd_Tuple2_47d36745;
t_382 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_380.f_1);
{ let __nm_s = t_382.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_383: Tstrata_types_Expr;
let mut t_384: Arc<String>;
let mut t_385: Tstd_Tuple2_39acfd07;
let mut r_391: Tstd_Tuple2_47d36745;
v_383 = __f0;
t_384 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_385 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_382.f_1, t_384);
{ let __nm_s = t_385.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_387: Tstrata_types_Expr;
let mut t_388: Tstrata_types_Result_51e0da99;
t_387 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_368, v_373, v_378, v_383)) };
t_388 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_387)) };
r_391 = Tstd_Tuple2_47d36745 { f_0: t_388, f_1: t_385.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_389: Arc<String>;
let mut t_390: Tstrata_types_Result_51e0da99;
v_389 = __f0;
t_390 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_389)) };
r_391 = Tstd_Tuple2_47d36745 { f_0: t_390, f_1: t_385.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_394 = r_391;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_392: Arc<String>;
let mut t_393: Tstrata_types_Result_51e0da99;
v_392 = __f0;
t_393 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_392)) };
r_394 = Tstd_Tuple2_47d36745 { f_0: t_393, f_1: t_382.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_397 = r_394;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_395: Arc<String>;
let mut t_396: Tstrata_types_Result_51e0da99;
v_395 = __f0;
t_396 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_395)) };
r_397 = Tstd_Tuple2_47d36745 { f_0: t_396, f_1: t_380.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_400 = r_397;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_398: Arc<String>;
let mut t_399: Tstrata_types_Result_51e0da99;
v_398 = __f0;
t_399 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_398)) };
r_400 = Tstd_Tuple2_47d36745 { f_0: t_399, f_1: t_377.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_403 = r_400;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_401: Arc<String>;
let mut t_402: Tstrata_types_Result_51e0da99;
v_401 = __f0;
t_402 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_401)) };
r_403 = Tstd_Tuple2_47d36745 { f_0: t_402, f_1: t_375.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_406 = r_403;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_404: Arc<String>;
let mut t_405: Tstrata_types_Result_51e0da99;
v_404 = __f0;
t_405 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_404)) };
r_406 = Tstd_Tuple2_47d36745 { f_0: t_405, f_1: t_372.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_409 = r_406;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_407: Arc<String>;
let mut t_408: Tstrata_types_Result_51e0da99;
v_407 = __f0;
t_408 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_407)) };
r_409 = Tstd_Tuple2_47d36745 { f_0: t_408, f_1: t_370.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_412 = r_409;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_410: Arc<String>;
let mut t_411: Tstrata_types_Result_51e0da99;
v_410 = __f0;
t_411 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_410)) };
r_412 = Tstd_Tuple2_47d36745 { f_0: t_411, f_1: t_367.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_415 = r_412;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_413: Arc<String>;
let mut t_414: Tstrata_types_Result_51e0da99;
v_413 = __f0;
t_414 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_413)) };
r_415 = Tstd_Tuple2_47d36745 { f_0: t_414, f_1: t_365.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_621 = r_415;
return r_621;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o37(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_416: Arc<String>;
let mut t_417: u8;
let mut r_620: Tstd_Tuple2_47d36745;
let mut r_621: Tstd_Tuple2_47d36745;
t_416 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke574092f();
t_417 = __nm_seq(&*{v_7.clone()}, &*{t_416});
if (t_417) != 0 {
r_620 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o38(t_0);
} else {
r_620 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o39(v_7, t_0);
}
r_621 = r_620;
return r_621;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o38(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_418: Arc<String>;
let mut t_419: Tstd_Tuple2_39acfd07;
let mut r_458: Tstd_Tuple2_47d36745;
let mut r_620: Tstd_Tuple2_47d36745;
t_418 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_419 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_418);
{ let __nm_s = t_419.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_421: Tstd_Tuple2_47d36745;
let mut r_455: Tstd_Tuple2_47d36745;
t_421 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_419.f_1);
{ let __nm_s = t_421.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_422: Tstrata_types_Expr;
let mut t_423: Arc<String>;
let mut t_424: Tstd_Tuple2_39acfd07;
let mut r_452: Tstd_Tuple2_47d36745;
v_422 = __f0;
t_423 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_424 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_421.f_1, t_423);
{ let __nm_s = t_424.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_426: Tstd_Tuple2_47d36745;
let mut r_449: Tstd_Tuple2_47d36745;
t_426 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_424.f_1);
{ let __nm_s = t_426.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_427: Tstrata_types_Expr;
let mut t_428: Arc<String>;
let mut t_429: Tstd_Tuple2_39acfd07;
let mut r_446: Tstd_Tuple2_47d36745;
v_427 = __f0;
t_428 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_429 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_426.f_1, t_428);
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
let mut t_433: Arc<String>;
let mut t_434: Tstd_Tuple2_39acfd07;
let mut r_440: Tstd_Tuple2_47d36745;
v_432 = __f0;
t_433 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_434 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_431.f_1, t_433);
{ let __nm_s = t_434.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_436: Tstrata_types_Expr;
let mut t_437: Tstrata_types_Result_51e0da99;
t_436 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_422, v_427, v_432)) };
t_437 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_436)) };
r_440 = Tstd_Tuple2_47d36745 { f_0: t_437, f_1: t_434.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_438: Arc<String>;
let mut t_439: Tstrata_types_Result_51e0da99;
v_438 = __f0;
t_439 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_438)) };
r_440 = Tstd_Tuple2_47d36745 { f_0: t_439, f_1: t_434.f_1 };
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
r_449 = r_446;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_447: Arc<String>;
let mut t_448: Tstrata_types_Result_51e0da99;
v_447 = __f0;
t_448 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_447)) };
r_449 = Tstd_Tuple2_47d36745 { f_0: t_448, f_1: t_426.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_452 = r_449;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_450: Arc<String>;
let mut t_451: Tstrata_types_Result_51e0da99;
v_450 = __f0;
t_451 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_450)) };
r_452 = Tstd_Tuple2_47d36745 { f_0: t_451, f_1: t_424.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_455 = r_452;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_453: Arc<String>;
let mut t_454: Tstrata_types_Result_51e0da99;
v_453 = __f0;
t_454 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_453)) };
r_455 = Tstd_Tuple2_47d36745 { f_0: t_454, f_1: t_421.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_458 = r_455;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_456: Arc<String>;
let mut t_457: Tstrata_types_Result_51e0da99;
v_456 = __f0;
t_457 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_456)) };
r_458 = Tstd_Tuple2_47d36745 { f_0: t_457, f_1: t_419.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_620 = r_458;
return r_620;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o39(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_459: Arc<String>;
let mut t_460: u8;
let mut r_619: Tstd_Tuple2_47d36745;
let mut r_620: Tstd_Tuple2_47d36745;
t_459 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ka4a6896b();
t_460 = __nm_seq(&*{v_7.clone()}, &*{t_459});
if (t_460) != 0 {
r_619 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o40(t_0);
} else {
r_619 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o41(v_7, t_0);
}
r_620 = r_619;
return r_620;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o4(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_17: Arc<String>;
let mut t_18: u8;
let mut r_638: Tstd_Tuple2_47d36745;
let mut r_639: Tstd_Tuple2_47d36745;
t_17 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1c42777();
t_18 = __nm_seq(&*{v_7.clone()}, &*{t_17});
if (t_18) != 0 {
r_638 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o5(t_0);
} else {
r_638 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o6(v_7, t_0);
}
r_639 = r_638;
return r_639;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o40(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_461: Arc<String>;
let mut t_462: Tstd_Tuple2_39acfd07;
let mut r_490: Tstd_Tuple2_47d36745;
let mut r_619: Tstd_Tuple2_47d36745;
t_461 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_462 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_461);
{ let __nm_s = t_462.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_464: Tstd_Tuple2_47d36745;
let mut r_487: Tstd_Tuple2_47d36745;
t_464 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_462.f_1);
{ let __nm_s = t_464.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_465: Tstrata_types_Expr;
let mut t_466: Arc<String>;
let mut t_467: Tstd_Tuple2_39acfd07;
let mut r_484: Tstd_Tuple2_47d36745;
v_465 = __f0;
t_466 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_467 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_464.f_1, t_466);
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
let mut t_471: Arc<String>;
let mut t_472: Tstd_Tuple2_39acfd07;
let mut r_478: Tstd_Tuple2_47d36745;
v_470 = __f0;
t_471 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_472 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_469.f_1, t_471);
{ let __nm_s = t_472.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_474: Tstrata_types_Expr;
let mut t_475: Tstrata_types_Result_51e0da99;
t_474 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_465, v_470)) };
t_475 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_474)) };
r_478 = Tstd_Tuple2_47d36745 { f_0: t_475, f_1: t_472.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_476: Arc<String>;
let mut t_477: Tstrata_types_Result_51e0da99;
v_476 = __f0;
t_477 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_476)) };
r_478 = Tstd_Tuple2_47d36745 { f_0: t_477, f_1: t_472.f_1 };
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
r_487 = r_484;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_485: Arc<String>;
let mut t_486: Tstrata_types_Result_51e0da99;
v_485 = __f0;
t_486 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_485)) };
r_487 = Tstd_Tuple2_47d36745 { f_0: t_486, f_1: t_464.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_490 = r_487;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_488: Arc<String>;
let mut t_489: Tstrata_types_Result_51e0da99;
v_488 = __f0;
t_489 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_488)) };
r_490 = Tstd_Tuple2_47d36745 { f_0: t_489, f_1: t_462.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_619 = r_490;
return r_619;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o41(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_491: Arc<String>;
let mut t_492: u8;
let mut r_618: Tstd_Tuple2_47d36745;
let mut r_619: Tstd_Tuple2_47d36745;
t_491 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k1eaf092a();
t_492 = __nm_seq(&*{v_7.clone()}, &*{t_491});
if (t_492) != 0 {
r_618 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o42(t_0);
} else {
r_618 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o43(v_7, t_0);
}
r_619 = r_618;
return r_619;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o42(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_493: Arc<String>;
let mut t_494: Tstd_Tuple2_39acfd07;
let mut r_512: Tstd_Tuple2_47d36745;
let mut r_618: Tstd_Tuple2_47d36745;
t_493 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_494 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_493);
{ let __nm_s = t_494.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_496: Tstd_Tuple2_47d36745;
let mut r_509: Tstd_Tuple2_47d36745;
t_496 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_494.f_1);
{ let __nm_s = t_496.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_497: Tstrata_types_Expr;
let mut t_498: Arc<String>;
let mut t_499: Tstd_Tuple2_39acfd07;
let mut r_506: Tstd_Tuple2_47d36745;
v_497 = __f0;
t_498 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_499 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_496.f_1, t_498);
{ let __nm_s = t_499.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_501: Tstrata_types_DurationUnit;
let mut t_502: Tstrata_types_Expr;
let mut t_503: Tstrata_types_Result_51e0da99;
t_501 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k2e2e8ec2();
t_502 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(t_501, v_497)) };
t_503 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_502)) };
r_506 = Tstd_Tuple2_47d36745 { f_0: t_503, f_1: t_499.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_504: Arc<String>;
let mut t_505: Tstrata_types_Result_51e0da99;
v_504 = __f0;
t_505 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_504)) };
r_506 = Tstd_Tuple2_47d36745 { f_0: t_505, f_1: t_499.f_1 };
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
r_509 = Tstd_Tuple2_47d36745 { f_0: t_508, f_1: t_496.f_1 };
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
r_512 = Tstd_Tuple2_47d36745 { f_0: t_511, f_1: t_494.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_618 = r_512;
return r_618;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o43(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_513: Arc<String>;
let mut t_514: u8;
let mut r_617: Tstd_Tuple2_47d36745;
let mut r_618: Tstd_Tuple2_47d36745;
t_513 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3865cb5f();
t_514 = __nm_seq(&*{v_7.clone()}, &*{t_513});
if (t_514) != 0 {
r_617 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o44(t_0);
} else {
r_617 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o45(v_7, t_0);
}
r_618 = r_617;
return r_618;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o44(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_515: Arc<String>;
let mut t_516: Tstd_Tuple2_39acfd07;
let mut r_534: Tstd_Tuple2_47d36745;
let mut r_617: Tstd_Tuple2_47d36745;
t_515 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_516 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_515);
{ let __nm_s = t_516.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_518: Tstd_Tuple2_47d36745;
let mut r_531: Tstd_Tuple2_47d36745;
t_518 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_516.f_1);
{ let __nm_s = t_518.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_519: Tstrata_types_Expr;
let mut t_520: Arc<String>;
let mut t_521: Tstd_Tuple2_39acfd07;
let mut r_528: Tstd_Tuple2_47d36745;
v_519 = __f0;
t_520 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_521 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_518.f_1, t_520);
{ let __nm_s = t_521.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_523: Tstrata_types_DurationUnit;
let mut t_524: Tstrata_types_Expr;
let mut t_525: Tstrata_types_Result_51e0da99;
t_523 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k8f6ad657();
t_524 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(t_523, v_519)) };
t_525 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_524)) };
r_528 = Tstd_Tuple2_47d36745 { f_0: t_525, f_1: t_521.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_526: Arc<String>;
let mut t_527: Tstrata_types_Result_51e0da99;
v_526 = __f0;
t_527 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_526)) };
r_528 = Tstd_Tuple2_47d36745 { f_0: t_527, f_1: t_521.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_531 = r_528;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_529: Arc<String>;
let mut t_530: Tstrata_types_Result_51e0da99;
v_529 = __f0;
t_530 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_529)) };
r_531 = Tstd_Tuple2_47d36745 { f_0: t_530, f_1: t_518.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_534 = r_531;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_532: Arc<String>;
let mut t_533: Tstrata_types_Result_51e0da99;
v_532 = __f0;
t_533 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_532)) };
r_534 = Tstd_Tuple2_47d36745 { f_0: t_533, f_1: t_516.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_617 = r_534;
return r_617;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o45(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_535: Arc<String>;
let mut t_536: u8;
let mut r_616: Tstd_Tuple2_47d36745;
let mut r_617: Tstd_Tuple2_47d36745;
t_535 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k57578c1a();
t_536 = __nm_seq(&*{v_7.clone()}, &*{t_535});
if (t_536) != 0 {
let mut t_537: Arc<String>;
let mut t_538: Tstd_Tuple2_39acfd07;
let mut r_556: Tstd_Tuple2_47d36745;
t_537 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_538 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_537);
{ let __nm_s = t_538.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_540: Tstd_Tuple2_47d36745;
let mut r_553: Tstd_Tuple2_47d36745;
t_540 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_538.f_1);
{ let __nm_s = t_540.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_541: Tstrata_types_Expr;
let mut t_542: Arc<String>;
let mut t_543: Tstd_Tuple2_39acfd07;
let mut r_550: Tstd_Tuple2_47d36745;
v_541 = __f0;
t_542 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_543 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_540.f_1, t_542);
{ let __nm_s = t_543.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_545: Tstrata_types_DurationUnit;
let mut t_546: Tstrata_types_Expr;
let mut t_547: Tstrata_types_Result_51e0da99;
t_545 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kbbb5bea7();
t_546 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(t_545, v_541)) };
t_547 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_546)) };
r_550 = Tstd_Tuple2_47d36745 { f_0: t_547, f_1: t_543.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_548: Arc<String>;
let mut t_549: Tstrata_types_Result_51e0da99;
v_548 = __f0;
t_549 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_548)) };
r_550 = Tstd_Tuple2_47d36745 { f_0: t_549, f_1: t_543.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_553 = r_550;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_551: Arc<String>;
let mut t_552: Tstrata_types_Result_51e0da99;
v_551 = __f0;
t_552 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_551)) };
r_553 = Tstd_Tuple2_47d36745 { f_0: t_552, f_1: t_540.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_556 = r_553;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_554: Arc<String>;
let mut t_555: Tstrata_types_Result_51e0da99;
v_554 = __f0;
t_555 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_554)) };
r_556 = Tstd_Tuple2_47d36745 { f_0: t_555, f_1: t_538.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_616 = r_556;
} else {
let mut t_557: Arc<String>;
let mut t_558: u8;
let mut r_615: Tstd_Tuple2_47d36745;
t_557 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3db37e09();
t_558 = __nm_seq(&*{v_7.clone()}, &*{t_557});
if (t_558) != 0 {
let mut t_559: Arc<String>;
let mut t_560: Tstd_Tuple2_39acfd07;
let mut r_588: Tstd_Tuple2_47d36745;
t_559 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_560 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_559);
{ let __nm_s = t_560.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_562: Tstd_Tuple2_47d36745;
let mut r_585: Tstd_Tuple2_47d36745;
t_562 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_560.f_1);
{ let __nm_s = t_562.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_563: Tstrata_types_Expr;
let mut t_564: Arc<String>;
let mut t_565: Tstd_Tuple2_39acfd07;
let mut r_582: Tstd_Tuple2_47d36745;
v_563 = __f0;
t_564 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_565 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_562.f_1, t_564);
{ let __nm_s = t_565.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_567: Tstd_Tuple2_47d36745;
let mut r_579: Tstd_Tuple2_47d36745;
t_567 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_565.f_1);
{ let __nm_s = t_567.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_568: Tstrata_types_Expr;
let mut t_569: Arc<String>;
let mut t_570: Tstd_Tuple2_39acfd07;
let mut r_576: Tstd_Tuple2_47d36745;
v_568 = __f0;
t_569 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_570 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_567.f_1, t_569);
{ let __nm_s = t_570.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_572: Tstrata_types_Expr;
let mut t_573: Tstrata_types_Result_51e0da99;
t_572 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_563, v_568)) };
t_573 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_572)) };
r_576 = Tstd_Tuple2_47d36745 { f_0: t_573, f_1: t_570.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_574: Arc<String>;
let mut t_575: Tstrata_types_Result_51e0da99;
v_574 = __f0;
t_575 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_574)) };
r_576 = Tstd_Tuple2_47d36745 { f_0: t_575, f_1: t_570.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_579 = r_576;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_577: Arc<String>;
let mut t_578: Tstrata_types_Result_51e0da99;
v_577 = __f0;
t_578 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_577)) };
r_579 = Tstd_Tuple2_47d36745 { f_0: t_578, f_1: t_567.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_582 = r_579;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_580: Arc<String>;
let mut t_581: Tstrata_types_Result_51e0da99;
v_580 = __f0;
t_581 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_580)) };
r_582 = Tstd_Tuple2_47d36745 { f_0: t_581, f_1: t_565.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_585 = r_582;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_583: Arc<String>;
let mut t_584: Tstrata_types_Result_51e0da99;
v_583 = __f0;
t_584 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_583)) };
r_585 = Tstd_Tuple2_47d36745 { f_0: t_584, f_1: t_562.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_588 = r_585;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_586: Arc<String>;
let mut t_587: Tstrata_types_Result_51e0da99;
v_586 = __f0;
t_587 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_586)) };
r_588 = Tstd_Tuple2_47d36745 { f_0: t_587, f_1: t_560.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_615 = r_588;
} else {
let mut t_589: Arc<String>;
let mut t_590: u8;
let mut r_614: Tstd_Tuple2_47d36745;
t_589 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k5b591ff2();
t_590 = __nm_seq(&*{v_7.clone()}, &*{t_589});
if (t_590) != 0 {
let mut t_591: Arc<String>;
let mut t_592: Tstd_Tuple2_39acfd07;
let mut r_609: Tstd_Tuple2_47d36745;
t_591 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_592 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_591);
{ let __nm_s = t_592.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_594: Tstd_Tuple2_47d36745;
let mut r_606: Tstd_Tuple2_47d36745;
t_594 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_592.f_1);
{ let __nm_s = t_594.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_595: Tstrata_types_Expr;
let mut t_596: Arc<String>;
let mut t_597: Tstd_Tuple2_39acfd07;
let mut r_603: Tstd_Tuple2_47d36745;
v_595 = __f0;
t_596 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_597 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_594.f_1, t_596);
{ let __nm_s = t_597.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_599: Tstrata_types_Expr;
let mut t_600: Tstrata_types_Result_51e0da99;
t_599 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C26(v_595)) };
t_600 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_599)) };
r_603 = Tstd_Tuple2_47d36745 { f_0: t_600, f_1: t_597.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_601: Arc<String>;
let mut t_602: Tstrata_types_Result_51e0da99;
v_601 = __f0;
t_602 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_601)) };
r_603 = Tstd_Tuple2_47d36745 { f_0: t_602, f_1: t_597.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_606 = r_603;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_604: Arc<String>;
let mut t_605: Tstrata_types_Result_51e0da99;
v_604 = __f0;
t_605 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_604)) };
r_606 = Tstd_Tuple2_47d36745 { f_0: t_605, f_1: t_594.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_609 = r_606;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_607: Arc<String>;
let mut t_608: Tstrata_types_Result_51e0da99;
v_607 = __f0;
t_608 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_607)) };
r_609 = Tstd_Tuple2_47d36745 { f_0: t_608, f_1: t_592.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_614 = r_609;
} else {
let mut t_610: Arc<String>;
let mut t_611: Arc<String>;
let mut t_612: Arc<String>;
let mut t_613: Tstrata_types_Result_51e0da99;
t_610 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k404468bf();
t_611 = k_strata_kernel_debug_str_366768f8(v_7);
t_612 = __nm_cat(t_610, &*{t_611});
t_613 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_612)) };
r_614 = Tstd_Tuple2_47d36745 { f_0: t_613, f_1: t_0.f_1 };
}
r_615 = r_614;
}
r_616 = r_615;
}
r_617 = r_616;
return r_617;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o46(mut v_650: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_651: Arc<String>;
let mut t_652: u8;
let mut r_674: Tstd_Tuple2_47d36745;
let mut r_675: Tstd_Tuple2_47d36745;
t_651 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_652 = __nm_seq(&*{v_650.clone()}, &*{t_651});
if (t_652) != 0 {
let mut t_653: Tstd_Tuple2_47d36745;
let mut r_664: Tstd_Tuple2_47d36745;
t_653 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_0.f_1);
{ let __nm_s = t_653.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_654: Tstrata_types_Expr;
let mut t_655: Arc<String>;
let mut t_656: Tstd_Tuple2_39acfd07;
let mut r_661: Tstd_Tuple2_47d36745;
v_654 = __f0;
t_655 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_656 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_653.f_1, t_655);
{ let __nm_s = t_656.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_658: Tstrata_types_Result_51e0da99;
t_658 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_654)) };
r_661 = Tstd_Tuple2_47d36745 { f_0: t_658, f_1: t_656.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_659: Arc<String>;
let mut t_660: Tstrata_types_Result_51e0da99;
v_659 = __f0;
t_660 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_659)) };
r_661 = Tstd_Tuple2_47d36745 { f_0: t_660, f_1: t_656.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_664 = r_661;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_662: Arc<String>;
let mut t_663: Tstrata_types_Result_51e0da99;
v_662 = __f0;
t_663 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_662)) };
r_664 = Tstd_Tuple2_47d36745 { f_0: t_663, f_1: t_653.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_674 = r_664;
} else {
let mut t_665: Arc<String>;
let mut t_666: u8;
let mut r_673: Tstd_Tuple2_47d36745;
t_665 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k03ae181c();
t_666 = __nm_seq(&*{v_650}, &*{t_665});
if (t_666) != 0 {
let mut t_667: Arc<Vec<Tstrata_types_Value>>;
t_667 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab();
r_673 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u(t_667, t_0.f_1);
} else {
let mut t_668: Arc<String>;
let mut t_669: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_670: Arc<String>;
let mut t_671: Arc<String>;
let mut t_672: Tstrata_types_Result_51e0da99;
t_668 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k95bf7620();
t_669 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_670 = k_strata_kernel_debug_option_ebf99868_u(t_669, t_0.f_0);
t_671 = __nm_cat(t_668, &*{t_670});
t_672 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_671)) };
r_673 = Tstd_Tuple2_47d36745 { f_0: t_672, f_1: t_0.f_1 };
}
r_674 = r_673;
}
r_675 = r_674;
return r_675;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o5(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_19: Arc<String>;
let mut t_20: Tstd_Tuple2_39acfd07;
let mut r_31: Tstd_Tuple2_47d36745;
let mut r_638: Tstd_Tuple2_47d36745;
t_19 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_20 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_19);
{ let __nm_s = t_20.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_22: Tstd_Tuple2_9214bf06;
let mut r_28: Tstd_Tuple2_47d36745;
t_22 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_20.f_1);
{ let __nm_s = t_22.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_23: Arc<String>;
let mut t_24: Tstrata_types_Expr;
let mut t_25: Tstrata_types_Result_51e0da99;
v_23 = __f0;
t_24 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(v_23)) };
t_25 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_24)) };
r_28 = Tstd_Tuple2_47d36745 { f_0: t_25, f_1: t_22.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_26: Arc<String>;
let mut t_27: Tstrata_types_Result_51e0da99;
v_26 = __f0;
t_27 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_26)) };
r_28 = Tstd_Tuple2_47d36745 { f_0: t_27, f_1: t_22.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_28;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_29: Arc<String>;
let mut t_30: Tstrata_types_Result_51e0da99;
v_29 = __f0;
t_30 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_29)) };
r_31 = Tstd_Tuple2_47d36745 { f_0: t_30, f_1: t_20.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_638 = r_31;
return r_638;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o6(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_32: Arc<String>;
let mut t_33: u8;
let mut r_637: Tstd_Tuple2_47d36745;
let mut r_638: Tstd_Tuple2_47d36745;
t_32 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ka2b0ab6d();
t_33 = __nm_seq(&*{v_7.clone()}, &*{t_32});
if (t_33) != 0 {
let mut t_34: Tstrata_types_Result_51e0da99;
t_34 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a();
r_637 = Tstd_Tuple2_47d36745 { f_0: t_34, f_1: t_0.f_1 };
} else {
r_637 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o7(v_7, t_0);
}
r_638 = r_637;
return r_638;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o7(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_35: Arc<String>;
let mut t_36: u8;
let mut r_636: Tstd_Tuple2_47d36745;
let mut r_637: Tstd_Tuple2_47d36745;
t_35 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k5fe675f6();
t_36 = __nm_seq(&*{v_7.clone()}, &*{t_35});
if (t_36) != 0 {
let mut t_37: Tstrata_types_Result_51e0da99;
t_37 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620();
r_636 = Tstd_Tuple2_47d36745 { f_0: t_37, f_1: t_0.f_1 };
} else {
r_636 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o8(v_7, t_0);
}
r_637 = r_636;
return r_637;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o8(mut v_7: Arc<String>, mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_38: Arc<String>;
let mut t_39: u8;
let mut r_635: Tstd_Tuple2_47d36745;
let mut r_636: Tstd_Tuple2_47d36745;
t_38 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k30e1ac08();
t_39 = __nm_seq(&*{v_7.clone()}, &*{t_38});
if (t_39) != 0 {
r_635 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o9(t_0);
} else {
r_635 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_o10(v_7, t_0);
}
r_636 = r_635;
return r_636;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_o9(mut t_0: Tstd_Tuple2_97668a25) -> Tstd_Tuple2_47d36745 {
let mut t_40: Arc<String>;
let mut t_41: Tstd_Tuple2_39acfd07;
let mut r_64: Tstd_Tuple2_47d36745;
let mut r_635: Tstd_Tuple2_47d36745;
t_40 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_41 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_40);
{ let __nm_s = t_41.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_43: Tstd_Tuple2_9214bf06;
let mut r_61: Tstd_Tuple2_47d36745;
t_43 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_41.f_1);
{ let __nm_s = t_43.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_44: Arc<String>;
let mut t_45: Tstrata_types_Result_6609bc17;
let mut r_58: Tstd_Tuple2_47d36745;
v_44 = __f0;
t_45 = k_strata_kernel_model_RoleId_new_e9c8ab63(v_44);
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
let mut v_46: Tstrata_types_RoleId;
let mut t_47: Arc<String>;
let mut t_48: Tstd_Tuple2_39acfd07;
let mut r_54: Tstd_Tuple2_47d36745;
v_46 = __f0;
t_47 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_48 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_43.f_1, t_47);
{ let __nm_s = t_48.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_50: Tstrata_types_Expr;
let mut t_51: Tstrata_types_Result_51e0da99;
t_50 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C6(v_46)) };
t_51 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_50)) };
r_54 = Tstd_Tuple2_47d36745 { f_0: t_51, f_1: t_48.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_52: Arc<String>;
let mut t_53: Tstrata_types_Result_51e0da99;
v_52 = __f0;
t_53 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_52)) };
r_54 = Tstd_Tuple2_47d36745 { f_0: t_53, f_1: t_48.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_54;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
let mut v_55: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_56: Arc<String>;
let mut t_57: Tstrata_types_Result_51e0da99;
v_55 = __f0;
t_56 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_55);
t_57 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_56)) };
r_58 = Tstd_Tuple2_47d36745 { f_0: t_57, f_1: t_43.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_58;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_59: Arc<String>;
let mut t_60: Tstrata_types_Result_51e0da99;
v_59 = __f0;
t_60 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_59)) };
r_61 = Tstd_Tuple2_47d36745 { f_0: t_60, f_1: t_43.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_61;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_62: Arc<String>;
let mut t_63: Tstrata_types_Result_51e0da99;
v_62 = __f0;
t_63 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_62)) };
r_64 = Tstd_Tuple2_47d36745 { f_0: t_63, f_1: t_41.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_635 = r_64;
return r_635;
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
t_0 = Tstrata_types_EvalError { f_0: Arc::new(String::from("integer-overflow")) };
return Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368() -> Tstrata_types_Result_bbb79185 { __nm_konst(14561297873858918517u64, "k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368", k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368__nm_init) }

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
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("ancestor_of takes a string literal here")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9() -> Tstrata_types_Result_bf59562b { __nm_konst(8862660874393256222u64, "k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9", k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u(mut a0: Arc<Vec<Tstrata_types_Value>>, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.primary/loop0");
let mut t_0: Arc<String>;
let mut t_1: Tstd_Tuple2_ba8de39a;
let mut r_323: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k04d61ad3();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a1, t_0);
if (t_1.f_0) != 0 {
let mut t_2: Tstrata_types_Value;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Result_51e0da99;
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(a0)) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_2)) };
t_4 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_3)) };
r_323 = Tstd_Tuple2_47d36745 { f_0: t_4, f_1: t_1.f_1 };
} else {
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: u8;
let mut r_322: Tstd_Tuple2_47d36745;
let mut tcp_a0: Arc<Vec<Tstrata_types_Value>>;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser;
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
t_7 = __nm_blt(t_5, t_6);
if (t_7) != 0 {
let mut t_8: Arc<String>;
let mut t_9: Tstd_Tuple2_39acfd07;
let mut r_167: Tstd_Tuple2_47d36745;
t_8 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k74dfebe9();
t_9 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_1.f_1, t_8);
{ let __nm_s = t_9.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_11: Tstd_Tuple2_47d36745;
let mut r_164: Tstd_Tuple2_47d36745;
t_11 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(t_9.f_1);
{ let __nm_s = t_11.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_12: Tstrata_types_Expr;
let mut r_161: Tstd_Tuple2_47d36745;
v_12 = __f0;
{ let __nm_s = v_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_13: Tstrata_types_Value;
let mut t_14: Arc<Vec<Tstrata_types_Value>>;
v_13 = __f0.clone();
t_14 = { let mut __t = a0; let __v = v_13; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.primary/loop0", &mut __t, __v); __t };
tcp_a0 = t_14;
tcp_a1 = t_11.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Tstrata_types_Result_51e0da99;
t_17 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_18 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_19)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_20, f_1: t_11.f_1 };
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
r_164 = Tstd_Tuple2_47d36745 { f_0: t_163, f_1: t_11.f_1 };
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
r_167 = Tstd_Tuple2_47d36745 { f_0: t_166, f_1: t_9.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_167;
} else {
let mut t_168: Tstd_Tuple2_47d36745;
let mut r_321: Tstd_Tuple2_47d36745;
t_168 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(t_1.f_1);
{ let __nm_s = t_168.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_169: Tstrata_types_Expr;
let mut r_318: Tstd_Tuple2_47d36745;
v_169 = __f0;
{ let __nm_s = v_169.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_170: Tstrata_types_Value;
let mut t_171: Arc<Vec<Tstrata_types_Value>>;
v_170 = __f0.clone();
t_171 = { let mut __t = a0; let __v = v_170; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.primary/loop0", &mut __t, __v); __t };
tcp_a0 = t_171;
tcp_a1 = t_168.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
let mut t_176: Arc<String>;
let mut t_177: Tstrata_types_Result_51e0da99;
t_174 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_175 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_176 = __nm_cat(t_174, &*{t_175});
t_177 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_176)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_177, f_1: t_168.f_1 };
}
}
}
r_321 = r_318;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_319: Arc<String>;
let mut t_320: Tstrata_types_Result_51e0da99;
v_319 = __f0;
t_320 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_319)) };
r_321 = Tstd_Tuple2_47d36745 { f_0: t_320, f_1: t_168.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_321;
}
r_323 = r_322;
}
return r_323;
}
}

fn k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k04d61ad3__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k04d61ad3() -> Arc<String> { __nm_konst(15841269331900304976u64, "k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k04d61ad3", k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k04d61ad3__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28__nm_init() -> Arc<String> {
return Arc::new(String::from("a list holds literals only, found "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28() -> Arc<String> { __nm_konst(3715979948340460536u64, "k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28", k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k74dfebe9__nm_init() -> Arc<String> {
return Arc::new(String::from(","));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k74dfebe9() -> Arc<String> { __nm_konst(14966247926573026598u64, "k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k74dfebe9", k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k74dfebe9__nm_init) }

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

pub fn k_strata_kernel_model_core_tenant_rule_lan_a02415b7_k0ae801b9() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(6276960271305455968u64, "k_strata_kernel_model_core_tenant_rule_lan_a02415b7_k0ae801b9", k_strata_kernel_model_core_tenant_rule_lan_a02415b7_k0ae801b9__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Tuple2_ba8de39a;
let mut r_9: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b_kf27210fa();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(a0, t_0);
if (t_1.f_0) != 0 {
let mut t_2: Tstd_Tuple2_47d36745;
let mut r_8: Tstd_Tuple2_47d36745;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(t_1.f_1);
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Result_51e0da99;
v_3 = __f0;
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_3)) };
t_5 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_4)) };
r_8 = Tstd_Tuple2_47d36745 { f_0: t_5, f_1: t_2.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_6: Arc<String>;
let mut t_7: Tstrata_types_Result_51e0da99;
v_6 = __f0;
t_7 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_6)) };
r_8 = Tstd_Tuple2_47d36745 { f_0: t_7, f_1: t_2.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_9 = r_8;
} else {
r_9 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1(t_1.f_1);
}
return r_9;
}

fn k_strata_kernel_model_core_tenant_rule_lan_a79cb33b_kf27210fa__nm_init() -> Arc<String> {
return Arc::new(String::from("not"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_a79cb33b_kf27210fa() -> Arc<String> { __nm_konst(18327800993349285399u64, "k_strata_kernel_model_core_tenant_rule_lan_a79cb33b_kf27210fa", k_strata_kernel_model_core_tenant_rule_lan_a79cb33b_kf27210fa__nm_init) }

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
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop1", &*{Arc::new(String::from("array: out of bounds"))});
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
let mut t_0: Arc<String>;
let mut t_1: Tstd_Tuple2_ba8de39a;
let mut r_15: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_ab6e16ed_u_kc0c5e274();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(a1, t_0);
if (t_1.f_0) != 0 {
let mut t_2: Tstd_Tuple2_47d36745;
let mut r_7: Tstd_Tuple2_47d36745;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(t_1.f_1);
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_3: Tstrata_types_Expr;
let mut t_4: Arc<Vec<Tstrata_types_Expr>>;
let mut tcp_a0: Arc<Vec<Tstrata_types_Expr>>;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser;
v_3 = __f0;
t_4 = { let mut __t = a0; let __v = v_3; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_1/loop0", &mut __t, __v); __t };
tcp_a0 = t_4;
tcp_a1 = t_2.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Tstrata_types_Result_51e0da99;
v_5 = __f0;
t_6 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_5)) };
r_7 = Tstd_Tuple2_47d36745 { f_0: t_6, f_1: t_2.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_7;
} else {
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_13: Tstrata_types_Expr;
let mut t_14: Tstrata_types_Result_51e0da99;
t_8 = __nm_bofu((((a0.len() as u64)) as u128));
t_9 = Big::S(1i64);
t_10 = __nm_beq(t_8, t_9);
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.level_1/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_13 = {a0}[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
} else {
r_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(a0)) };
}
t_14 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(r_13)) };
r_15 = Tstd_Tuple2_47d36745 { f_0: t_14, f_1: t_1.f_1 };
}
return r_15;
}
}

fn k_strata_kernel_model_core_tenant_rule_lan_ab6e16ed_u_kc0c5e274__nm_init() -> Arc<String> {
return Arc::new(String::from("and"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ab6e16ed_u_kc0c5e274() -> Arc<String> { __nm_konst(14419419345382719351u64, "k_strata_kernel_model_core_tenant_rule_lan_ab6e16ed_u_kc0c5e274", k_strata_kernel_model_core_tenant_rule_lan_ab6e16ed_u_kc0c5e274__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_b643c33d(mut a0: u32) -> u8 {
return k_std_char_is_emoji_modifier_base_30ed1578(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_b8bf4ea6_u(mut a0: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_0/loop0");
let mut t_0: Arc<String>;
let mut t_1: Tstd_Tuple2_ba8de39a;
let mut r_15: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_b8bf4ea6_u_k8f22e059();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(a1, t_0);
if (t_1.f_0) != 0 {
let mut t_2: Tstd_Tuple2_47d36745;
let mut r_7: Tstd_Tuple2_47d36745;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_8d466fb3(t_1.f_1);
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_3: Tstrata_types_Expr;
let mut t_4: Arc<Vec<Tstrata_types_Expr>>;
let mut tcp_a0: Arc<Vec<Tstrata_types_Expr>>;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser;
v_3 = __f0;
t_4 = { let mut __t = a0; let __v = v_3; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_0/loop0", &mut __t, __v); __t };
tcp_a0 = t_4;
tcp_a1 = t_2.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Tstrata_types_Result_51e0da99;
v_5 = __f0;
t_6 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_5)) };
r_7 = Tstd_Tuple2_47d36745 { f_0: t_6, f_1: t_2.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_7;
} else {
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_13: Tstrata_types_Expr;
let mut t_14: Tstrata_types_Result_51e0da99;
t_8 = __nm_bofu((((a0.len() as u64)) as u128));
t_9 = Big::S(1i64);
t_10 = __nm_beq(t_8, t_9);
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.level_0/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_13 = {a0}[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
} else {
r_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(a0)) };
}
t_14 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(r_13)) };
r_15 = Tstd_Tuple2_47d36745 { f_0: t_14, f_1: t_1.f_1 };
}
return r_15;
}
}

fn k_strata_kernel_model_core_tenant_rule_lan_b8bf4ea6_u_k8f22e059__nm_init() -> Arc<String> {
return Arc::new(String::from("or"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_b8bf4ea6_u_k8f22e059() -> Arc<String> { __nm_konst(13734389226781161453u64, "k_strata_kernel_model_core_tenant_rule_lan_b8bf4ea6_u_k8f22e059", k_strata_kernel_model_core_tenant_rule_lan_b8bf4ea6_u_k8f22e059__nm_init) }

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
t_0 = Tstrata_types_EvalError { f_0: Arc::new(String::from("integer-overflow")) };
return Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982() -> Tstrata_types_Result_bbb79185 { __nm_konst(1066320722665375698u64, "k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982", k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_bbe06315(mut a0: Tstrata_types_Scope) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k03ece303();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k53122c94();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k3fdeb639();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k03ece303__nm_init() -> Arc<String> {
return Arc::new(String::from("record"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k03ece303() -> Arc<String> { __nm_konst(18114409553155289224u64, "k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k03ece303", k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k03ece303__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k3fdeb639__nm_init() -> Arc<String> {
return Arc::new(String::from("new"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k3fdeb639() -> Arc<String> { __nm_konst(7244554061755453440u64, "k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k3fdeb639", k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k3fdeb639__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k53122c94__nm_init() -> Arc<String> {
return Arc::new(String::from("old"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k53122c94() -> Arc<String> { __nm_konst(7001312684998451260u64, "k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k53122c94", k_strata_kernel_model_core_tenant_rule_lan_bbe06315_k53122c94__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_4/loop0");
let mut t_0: Arc<String>;
let mut t_1: Tstd_Tuple2_ba8de39a;
let mut r_20: Tstd_Tuple2_47d36745;
let mut tcp_a0: Tstrata_types_Expr;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k31c5e9bf();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a1, t_0);
if (t_1.f_0) != 0 {
let mut t_2: Tstd_Tuple2_47d36745;
let mut r_8: Tstd_Tuple2_47d36745;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_87621417(t_1.f_1);
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_ArithOp;
let mut t_5: Tstrata_types_Expr;
v_3 = __f0;
t_4 = k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_kcc79a630();
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(t_4, a0, v_3)) };
tcp_a0 = t_5;
tcp_a1 = t_2.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_6: Arc<String>;
let mut t_7: Tstrata_types_Result_51e0da99;
v_6 = __f0;
t_7 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_6)) };
r_8 = Tstd_Tuple2_47d36745 { f_0: t_7, f_1: t_2.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_8;
} else {
let mut t_9: Arc<String>;
let mut t_10: Tstd_Tuple2_ba8de39a;
let mut r_19: Tstd_Tuple2_47d36745;
t_9 = k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k4cd89908();
t_10 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_1.f_1, t_9);
if (t_10.f_0) != 0 {
let mut t_11: Tstd_Tuple2_47d36745;
let mut r_17: Tstd_Tuple2_47d36745;
t_11 = k_strata_kernel_model_core_tenant_rule_lan_87621417(t_10.f_1);
{ let __nm_s = t_11.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_12: Tstrata_types_Expr;
let mut t_13: Tstrata_types_ArithOp;
let mut t_14: Tstrata_types_Expr;
v_12 = __f0;
t_13 = k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k27e8b336();
t_14 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(t_13, a0, v_12)) };
tcp_a0 = t_14;
tcp_a1 = t_11.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_15: Arc<String>;
let mut t_16: Tstrata_types_Result_51e0da99;
v_15 = __f0;
t_16 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_15)) };
r_17 = Tstd_Tuple2_47d36745 { f_0: t_16, f_1: t_11.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_19 = r_17;
} else {
let mut t_18: Tstrata_types_Result_51e0da99;
t_18 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a0)) };
r_19 = Tstd_Tuple2_47d36745 { f_0: t_18, f_1: t_10.f_1 };
}
r_20 = r_19;
}
return r_20;
}
}

fn k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k27e8b336__nm_init() -> Tstrata_types_ArithOp {
return Tstrata_types_ArithOp { v: Arc::new(__nm_Tstrata_types_ArithOp::C1) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k27e8b336() -> Tstrata_types_ArithOp { __nm_konst(2874319162146080449u64, "k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k27e8b336", k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k27e8b336__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k31c5e9bf__nm_init() -> Arc<String> {
return Arc::new(String::from("+"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k31c5e9bf() -> Arc<String> { __nm_konst(11953827245773143139u64, "k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k31c5e9bf", k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k31c5e9bf__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k4cd89908__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k4cd89908() -> Arc<String> { __nm_konst(11792791537418970385u64, "k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k4cd89908", k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k4cd89908__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_kcc79a630__nm_init() -> Tstrata_types_ArithOp {
return Tstrata_types_ArithOp { v: Arc::new(__nm_Tstrata_types_ArithOp::C0) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_kcc79a630() -> Tstrata_types_ArithOp { __nm_konst(2831412813941249429u64, "k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_kcc79a630", k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_kcc79a630__nm_init) }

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
__nm_fail("strata.kernel.model_core.tenant_rule_language.Parser.peek", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_3 = {a0.f_0}[__nm_ix(((__nm_btos(a0.f_1)) as u64))].clone();
r_4 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C1(t_3)) };
} else {
r_4 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa_kb9feb00e();
}
return r_4;
}

fn k_strata_kernel_model_core_tenant_rule_lan_c52634fa_kb9feb00e__nm_init() -> Tstd_Option_2ae9e396 {
return Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C0) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c52634fa_kb9feb00e() -> Tstd_Option_2ae9e396 { __nm_konst(1021993370247334878u64, "k_strata_kernel_model_core_tenant_rule_lan_c52634fa_kb9feb00e", k_strata_kernel_model_core_tenant_rule_lan_c52634fa_kb9feb00e__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value) -> Tstrata_types_Result_f9bc265d {
let mut r_6: u8;
let mut r_28: Tstrata_types_Result_f9bc265d;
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
r_28 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474();
} else {
let mut r_13: u8;
let mut r_27: Tstrata_types_Result_f9bc265d;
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
r_27 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474();
} else {
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut t_17: u8;
let mut r_26: Tstrata_types_Result_f9bc265d;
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
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_EvalError;
t_18 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_kbcef969a();
t_19 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a0);
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k0378dfbc();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a1);
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = Tstrata_types_EvalError { f_0: t_24 };
r_26 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_25)) };
} else {
r_26 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551();
}
r_27 = r_26;
}
r_28 = r_27;
}
return r_28;
}

fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k0378dfbc__nm_init() -> Arc<String> {
return Arc::new(String::from(" with a "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k0378dfbc() -> Arc<String> { __nm_konst(4340530515617640547u64, "k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k0378dfbc", k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k0378dfbc__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551__nm_init() -> Tstrata_types_Result_f9bc265d {
return Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(1u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551() -> Tstrata_types_Result_f9bc265d { __nm_konst(1894897369486519534u64, "k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551", k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_kbcef969a__nm_init() -> Arc<String> {
return Arc::new(String::from("cannot compare a "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_kbcef969a() -> Arc<String> { __nm_konst(6127142820043833879u64, "k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_kbcef969a", k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_kbcef969a__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474__nm_init() -> Tstrata_types_Result_f9bc265d {
return Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(0u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474() -> Tstrata_types_Result_f9bc265d { __nm_konst(13840374334473105774u64, "k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474", k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(mut a0: Tstrata_types_Expr) -> Arc<String> {
let mut r_250: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
let mut t_1: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k73ed16f2();
r_250 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(v_0, t_1);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_2: Tstrata_types_Scope;
let mut v_3: Arc<String>;
v_2 = __f0;
v_3 = __f1;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o5(v_2, v_3);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_7: Tstrata_types_Scope;
let mut v_8: Arc<String>;
let mut v_9: Arc<String>;
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o6(v_7, v_8, v_9);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Arc<String>;
v_16 = __f0;
t_17 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kfde07bdc();
r_250 = __nm_cat(t_17, &*{v_16});
}
__nm_Tstrata_types_Expr::C4 => {
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kea11d0bf();
}
__nm_Tstrata_types_Expr::C5 => {
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k303d36c2();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_18: Tstrata_types_RoleId;
v_18 = __f0;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o7(v_18);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_22: Tstrata_types_Expr;
v_22 = __f0;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o8(v_22);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Expr>>;
v_27 = __f0;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o9(v_27);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_31: Arc<Vec<Tstrata_types_Expr>>;
v_31 = __f0;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o10(v_31);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_35: Tstrata_types_CmpOp;
let mut v_36: Tstrata_types_Expr;
let mut v_37: Tstrata_types_Expr;
v_35 = __f0;
v_36 = __f1;
v_37 = __f2;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o0(v_35, v_36, v_37);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_87: Tstrata_types_Expr;
let mut v_88: Tstrata_types_Expr;
v_87 = __f0;
v_88 = __f1;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o11(v_87, v_88);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_97: Tstrata_types_Expr;
v_97 = __f0;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o12(v_97);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_102: Tstrata_types_Expr;
v_102 = __f0;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o13(v_102);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_107: Tstrata_types_Expr;
v_107 = __f0;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o14(v_107);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_112: Tstrata_types_Expr;
let mut v_113: Tstrata_types_Expr;
v_112 = __f0;
v_113 = __f1;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o15(v_112, v_113);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_122: Tstrata_types_Expr;
let mut v_123: Tstrata_types_Expr;
v_122 = __f0;
v_123 = __f1;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o16(v_122, v_123);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_132: Tstrata_types_Expr;
v_132 = __f0;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o17(v_132);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_137: Tstrata_types_Expr;
v_137 = __f0;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o18(v_137);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_142: Tstrata_types_Expr;
v_142 = __f0;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o19(v_142);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_147: Tstrata_types_Expr;
let mut v_148: Tstrata_types_Expr;
let mut v_149: Tstrata_types_Expr;
let mut v_150: Tstrata_types_Expr;
v_147 = __f0;
v_148 = __f1;
v_149 = __f2;
v_150 = __f3;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o1(v_147, v_148, v_149, v_150);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_167: Tstrata_types_Expr;
let mut v_168: Tstrata_types_Expr;
let mut v_169: Tstrata_types_Expr;
v_167 = __f0;
v_168 = __f1;
v_169 = __f2;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o2(v_167, v_168, v_169);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_182: Tstrata_types_ArithOp;
let mut v_183: Tstrata_types_Expr;
let mut v_184: Tstrata_types_Expr;
v_182 = __f0;
v_183 = __f1;
v_184 = __f2;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o3(v_182, v_183, v_184);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_210: Tstrata_types_Expr;
let mut v_211: Tstrata_types_Expr;
v_210 = __f0;
v_211 = __f1;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o20(v_210, v_211);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_220: Tstrata_types_DurationUnit;
let mut v_221: Tstrata_types_Expr;
v_220 = __f0;
v_221 = __f1;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o4(v_220, v_221);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_235: Tstrata_types_Expr;
let mut v_236: Tstrata_types_Expr;
v_235 = __f0;
v_236 = __f1;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o21(v_235, v_236);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_245: Tstrata_types_Expr;
v_245 = __f0;
r_250 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o22(v_245);
}
_ => {
__nm_trap();
}
}
}
return r_250;
}

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k01b56ab0__nm_init() -> Arc<String> {
return Arc::new(String::from("graphemes("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k01b56ab0() -> Arc<String> { __nm_konst(1670212522387596057u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k01b56ab0", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k01b56ab0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k03cfe65e__nm_init() -> Arc<String> {
return Arc::new(String::from("minutes("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k03cfe65e() -> Arc<String> { __nm_konst(3207481120952240984u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k03cfe65e", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k03cfe65e__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0912c087__nm_init() -> Arc<String> {
return Arc::new(String::from("and"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0912c087() -> Arc<String> { __nm_konst(15222539837502448370u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0912c087", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0912c087__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0be5086e__nm_init() -> Arc<String> {
return Arc::new(String::from("days("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0be5086e() -> Arc<String> { __nm_konst(8393078855795379593u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0be5086e", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0be5086e__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0e73507f__nm_init() -> Arc<String> {
return Arc::new(String::from(" - "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0e73507f() -> Arc<String> { __nm_konst(12548077633397983357u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0e73507f", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0e73507f__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k18c1993d__nm_init() -> Arc<String> {
return Arc::new(String::from(" >= "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k18c1993d() -> Arc<String> { __nm_konst(11452479478146664746u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k18c1993d", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k18c1993d__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544() -> Arc<String> { __nm_konst(6202695002072047960u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k298b1a99__nm_init() -> Arc<String> {
return Arc::new(String::from("not("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k298b1a99() -> Arc<String> { __nm_konst(15056120947270595977u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k298b1a99", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k298b1a99__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93__nm_init() -> Arc<String> {
return Arc::new(String::from("("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93() -> Arc<String> { __nm_konst(1523509579838386718u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k303d36c2__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k303d36c2() -> Arc<String> { __nm_konst(10206441871741881897u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k303d36c2", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k303d36c2__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k32a33ce7__nm_init() -> Arc<String> {
return Arc::new(String::from("if("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k32a33ce7() -> Arc<String> { __nm_konst(12421770243452114503u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k32a33ce7", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k32a33ce7__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k3c7f4003__nm_init() -> Arc<String> {
return Arc::new(String::from("concat("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k3c7f4003() -> Arc<String> { __nm_konst(4195812962636268991u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k3c7f4003", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k3c7f4003__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k3fe9df3b__nm_init() -> Arc<String> {
return Arc::new(String::from("contains("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k3fe9df3b() -> Arc<String> { __nm_konst(6083424404009310177u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k3fe9df3b", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k3fe9df3b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k51f8cd3e__nm_init() -> Arc<String> {
return Arc::new(String::from("starts_with("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k51f8cd3e() -> Arc<String> { __nm_konst(13088903818520884792u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k51f8cd3e", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k51f8cd3e__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k571b58d3__nm_init() -> Arc<String> {
return Arc::new(String::from("or"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k571b58d3() -> Arc<String> { __nm_konst(1893732068892391680u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k571b58d3", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k571b58d3__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k6eea4bdb__nm_init() -> Arc<String> {
return Arc::new(String::from("is_slug("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k6eea4bdb() -> Arc<String> { __nm_konst(6430277639409578913u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k6eea4bdb", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k6eea4bdb__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k73ed16f2__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k73ed16f2() -> Arc<String> { __nm_konst(16362209855516049473u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k73ed16f2", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k73ed16f2__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k74d3c7c0__nm_init() -> Arc<String> {
return Arc::new(String::from(" <= "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k74d3c7c0() -> Arc<String> { __nm_konst(10546832003361161182u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k74d3c7c0", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k74d3c7c0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k75e92d10__nm_init() -> Arc<String> {
return Arc::new(String::from("len("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k75e92d10() -> Arc<String> { __nm_konst(7120900684299822581u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k75e92d10", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k75e92d10__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k7b321e49__nm_init() -> Arc<String> {
return Arc::new(String::from(" + "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k7b321e49() -> Arc<String> { __nm_konst(3467123540204525952u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k7b321e49", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k7b321e49__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k87a90964__nm_init() -> Arc<String> {
return Arc::new(String::from(" > "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k87a90964() -> Arc<String> { __nm_konst(3196165551299482583u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k87a90964", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k87a90964__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k8a355b2b__nm_init() -> Arc<String> {
return Arc::new(String::from(" == "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k8a355b2b() -> Arc<String> { __nm_konst(4503907241429219024u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k8a355b2b", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k8a355b2b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k91ab3ad1__nm_init() -> Arc<String> {
return Arc::new(String::from("true"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k91ab3ad1() -> Arc<String> { __nm_konst(15795963882633406790u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k91ab3ad1", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k91ab3ad1__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kaca6d20f__nm_init() -> Arc<String> {
return Arc::new(String::from(" != "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kaca6d20f() -> Arc<String> { __nm_konst(17654005119386921109u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kaca6d20f", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kaca6d20f__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kacbec879__nm_init() -> Arc<String> {
return Arc::new(String::from("has_role("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kacbec879() -> Arc<String> { __nm_konst(3914387297515188253u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kacbec879", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kacbec879__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kadb6b529__nm_init() -> Arc<String> {
return Arc::new(String::from("lower("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kadb6b529() -> Arc<String> { __nm_konst(16830202451778149734u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kadb6b529", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kadb6b529__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kb2e0b4e2__nm_init() -> Arc<String> {
return Arc::new(String::from("ancestor_of("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kb2e0b4e2() -> Arc<String> { __nm_konst(9572436957767813240u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kb2e0b4e2", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kb2e0b4e2__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kbab03501__nm_init() -> Arc<String> {
return Arc::new(String::from("is_emoji("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kbab03501() -> Arc<String> { __nm_konst(1298299046775256090u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kbab03501", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kbab03501__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kbfb30d36__nm_init() -> Arc<String> {
return Arc::new(String::from("text("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kbfb30d36() -> Arc<String> { __nm_konst(15593561497588929683u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kbfb30d36", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kbfb30d36__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kc2f5ee82__nm_init() -> Arc<String> {
return Arc::new(String::from("hours("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kc2f5ee82() -> Arc<String> { __nm_konst(6455838384710274267u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kc2f5ee82", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kc2f5ee82__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kc81de2e9__nm_init() -> Arc<String> {
return Arc::new(String::from(" in "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kc81de2e9() -> Arc<String> { __nm_konst(4237974943623534380u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kc81de2e9", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kc81de2e9__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd4384c71__nm_init() -> Arc<String> {
return Arc::new(String::from(" * "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd4384c71() -> Arc<String> { __nm_konst(15100021520690360894u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd4384c71", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd4384c71__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd44c2d3e__nm_init() -> Arc<String> {
return Arc::new(String::from("false"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd44c2d3e() -> Arc<String> { __nm_konst(17746152847500933868u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd44c2d3e", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd44c2d3e__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd8df29c0__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd8df29c0() -> Arc<String> { __nm_konst(535325832563452059u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd8df29c0", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd8df29c0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_ke2a49781__nm_init() -> Arc<String> {
return Arc::new(String::from("is_null("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_ke2a49781() -> Arc<String> { __nm_konst(1357605432459804096u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_ke2a49781", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_ke2a49781__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kea11d0bf__nm_init() -> Arc<String> {
return Arc::new(String::from("now"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kea11d0bf() -> Arc<String> { __nm_konst(18428855631571514958u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kea11d0bf", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kea11d0bf__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kedd92507__nm_init() -> Arc<String> {
return Arc::new(String::from("ms_between("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kedd92507() -> Arc<String> { __nm_konst(18354371157578784330u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kedd92507", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kedd92507__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e() -> Arc<String> { __nm_konst(17229073247684273661u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf514c7ef__nm_init() -> Arc<String> {
return Arc::new(String::from(" < "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf514c7ef() -> Arc<String> { __nm_konst(2120798064544897335u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf514c7ef", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf514c7ef__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kfde07bdc__nm_init() -> Arc<String> {
return Arc::new(String::from("param."));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kfde07bdc() -> Arc<String> { __nm_konst(5535439760605195337u64, "k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kfde07bdc", k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kfde07bdc__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o0(mut v_35: Tstrata_types_CmpOp, mut v_36: Tstrata_types_Expr, mut v_37: Tstrata_types_Expr) -> Arc<String> {
let mut r_86: Arc<String>;
let mut r_250: Arc<String>;
{ let __nm_s = v_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
t_38 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93();
t_39 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_36);
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k8a355b2b();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_37);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_86 = __nm_cat(t_44, &*{t_45});
}
__nm_Tstrata_types_CmpOp::C1 => {
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
t_46 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93();
t_47 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_36);
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kaca6d20f();
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_37);
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_86 = __nm_cat(t_52, &*{t_53});
}
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_54 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93();
t_55 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_36);
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf514c7ef();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_37);
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_86 = __nm_cat(t_60, &*{t_61});
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
t_62 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93();
t_63 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_36);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k74d3c7c0();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_37);
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_86 = __nm_cat(t_68, &*{t_69});
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
t_70 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93();
t_71 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_36);
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k87a90964();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_37);
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_86 = __nm_cat(t_76, &*{t_77});
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
t_78 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93();
t_79 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_36);
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k18c1993d();
t_82 = __nm_cat(t_80, &*{t_81});
t_83 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_37);
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_86 = __nm_cat(t_84, &*{t_85});
}
_ => {
__nm_trap();
}
}
}
r_250 = r_86;
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o1(mut v_147: Tstrata_types_Expr, mut v_148: Tstrata_types_Expr, mut v_149: Tstrata_types_Expr, mut v_150: Tstrata_types_Expr) -> Arc<String> {
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut r_250: Arc<String>;
t_151 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kb2e0b4e2();
t_152 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_147);
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_155 = __nm_cat(t_153, &*{t_154});
t_156 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_148);
t_157 = __nm_cat(t_155, &*{t_156});
t_158 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_159 = __nm_cat(t_157, &*{t_158});
t_160 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_149);
t_161 = __nm_cat(t_159, &*{t_160});
t_162 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_163 = __nm_cat(t_161, &*{t_162});
t_164 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_150);
t_165 = __nm_cat(t_163, &*{t_164});
t_166 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_165, &*{t_166});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o10(mut v_31: Arc<Vec<Tstrata_types_Expr>>) -> Arc<String> {
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut r_250: Arc<String>;
t_32 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k571b58d3();
t_33 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd44c2d3e();
t_34 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k73ed16f2();
r_250 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(v_31, t_32, t_33, t_34);
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o11(mut v_87: Tstrata_types_Expr, mut v_88: Tstrata_types_Expr) -> Arc<String> {
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut r_250: Arc<String>;
t_89 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93();
t_90 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_87);
t_91 = __nm_cat(t_89, &*{t_90});
t_92 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kc81de2e9();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_88);
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_95, &*{t_96});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o12(mut v_97: Tstrata_types_Expr) -> Arc<String> {
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut r_250: Arc<String>;
t_98 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_ke2a49781();
t_99 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_97);
t_100 = __nm_cat(t_98, &*{t_99});
t_101 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_100, &*{t_101});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o13(mut v_102: Tstrata_types_Expr) -> Arc<String> {
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut r_250: Arc<String>;
t_103 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k75e92d10();
t_104 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_102);
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_105, &*{t_106});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o14(mut v_107: Tstrata_types_Expr) -> Arc<String> {
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut r_250: Arc<String>;
t_108 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kadb6b529();
t_109 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_107);
t_110 = __nm_cat(t_108, &*{t_109});
t_111 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_110, &*{t_111});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o15(mut v_112: Tstrata_types_Expr, mut v_113: Tstrata_types_Expr) -> Arc<String> {
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut r_250: Arc<String>;
t_114 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k3fe9df3b();
t_115 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_112);
t_116 = __nm_cat(t_114, &*{t_115});
t_117 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_118 = __nm_cat(t_116, &*{t_117});
t_119 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_113);
t_120 = __nm_cat(t_118, &*{t_119});
t_121 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_120, &*{t_121});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o16(mut v_122: Tstrata_types_Expr, mut v_123: Tstrata_types_Expr) -> Arc<String> {
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut r_250: Arc<String>;
t_124 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k51f8cd3e();
t_125 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_122);
t_126 = __nm_cat(t_124, &*{t_125});
t_127 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_128 = __nm_cat(t_126, &*{t_127});
t_129 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_123);
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_130, &*{t_131});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o17(mut v_132: Tstrata_types_Expr) -> Arc<String> {
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut r_250: Arc<String>;
t_133 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k6eea4bdb();
t_134 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_132);
t_135 = __nm_cat(t_133, &*{t_134});
t_136 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_135, &*{t_136});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o18(mut v_137: Tstrata_types_Expr) -> Arc<String> {
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut r_250: Arc<String>;
t_138 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k01b56ab0();
t_139 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_137);
t_140 = __nm_cat(t_138, &*{t_139});
t_141 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_140, &*{t_141});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o19(mut v_142: Tstrata_types_Expr) -> Arc<String> {
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut r_250: Arc<String>;
t_143 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kbab03501();
t_144 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_142);
t_145 = __nm_cat(t_143, &*{t_144});
t_146 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_145, &*{t_146});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o2(mut v_167: Tstrata_types_Expr, mut v_168: Tstrata_types_Expr, mut v_169: Tstrata_types_Expr) -> Arc<String> {
let mut t_170: Arc<String>;
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Arc<String>;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Arc<String>;
let mut r_250: Arc<String>;
t_170 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k32a33ce7();
t_171 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_167);
t_172 = __nm_cat(t_170, &*{t_171});
t_173 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_174 = __nm_cat(t_172, &*{t_173});
t_175 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_168);
t_176 = __nm_cat(t_174, &*{t_175});
t_177 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_178 = __nm_cat(t_176, &*{t_177});
t_179 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_180 = __nm_cat(t_178, &*{t_179});
t_181 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_180, &*{t_181});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o20(mut v_210: Tstrata_types_Expr, mut v_211: Tstrata_types_Expr) -> Arc<String> {
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
let mut t_215: Arc<String>;
let mut t_216: Arc<String>;
let mut t_217: Arc<String>;
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut r_250: Arc<String>;
t_212 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kedd92507();
t_213 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_210);
t_214 = __nm_cat(t_212, &*{t_213});
t_215 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_216 = __nm_cat(t_214, &*{t_215});
t_217 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_211);
t_218 = __nm_cat(t_216, &*{t_217});
t_219 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_218, &*{t_219});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o21(mut v_235: Tstrata_types_Expr, mut v_236: Tstrata_types_Expr) -> Arc<String> {
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
let mut t_240: Arc<String>;
let mut t_241: Arc<String>;
let mut t_242: Arc<String>;
let mut t_243: Arc<String>;
let mut t_244: Arc<String>;
let mut r_250: Arc<String>;
t_237 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k3c7f4003();
t_238 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_235);
t_239 = __nm_cat(t_237, &*{t_238});
t_240 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_241 = __nm_cat(t_239, &*{t_240});
t_242 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_236);
t_243 = __nm_cat(t_241, &*{t_242});
t_244 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_243, &*{t_244});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o22(mut v_245: Tstrata_types_Expr) -> Arc<String> {
let mut t_246: Arc<String>;
let mut t_247: Arc<String>;
let mut t_248: Arc<String>;
let mut t_249: Arc<String>;
let mut r_250: Arc<String>;
t_246 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kbfb30d36();
t_247 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_245);
t_248 = __nm_cat(t_246, &*{t_247});
t_249 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_248, &*{t_249});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o3(mut v_182: Tstrata_types_ArithOp, mut v_183: Tstrata_types_Expr, mut v_184: Tstrata_types_Expr) -> Arc<String> {
let mut r_209: Arc<String>;
let mut r_250: Arc<String>;
{ let __nm_s = v_182;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
let mut t_185: Arc<String>;
let mut t_186: Arc<String>;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Arc<String>;
let mut t_190: Arc<String>;
let mut t_191: Arc<String>;
let mut t_192: Arc<String>;
t_185 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93();
t_186 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_183);
t_187 = __nm_cat(t_185, &*{t_186});
t_188 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k7b321e49();
t_189 = __nm_cat(t_187, &*{t_188});
t_190 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_184);
t_191 = __nm_cat(t_189, &*{t_190});
t_192 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_209 = __nm_cat(t_191, &*{t_192});
}
__nm_Tstrata_types_ArithOp::C1 => {
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
let mut t_196: Arc<String>;
let mut t_197: Arc<String>;
let mut t_198: Arc<String>;
let mut t_199: Arc<String>;
let mut t_200: Arc<String>;
t_193 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93();
t_194 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_183);
t_195 = __nm_cat(t_193, &*{t_194});
t_196 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0e73507f();
t_197 = __nm_cat(t_195, &*{t_196});
t_198 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_184);
t_199 = __nm_cat(t_197, &*{t_198});
t_200 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_209 = __nm_cat(t_199, &*{t_200});
}
__nm_Tstrata_types_ArithOp::C2 => {
let mut t_201: Arc<String>;
let mut t_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Arc<String>;
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
t_201 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93();
t_202 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_183);
t_203 = __nm_cat(t_201, &*{t_202});
t_204 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd4384c71();
t_205 = __nm_cat(t_203, &*{t_204});
t_206 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_184);
t_207 = __nm_cat(t_205, &*{t_206});
t_208 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_209 = __nm_cat(t_207, &*{t_208});
}
_ => {
__nm_trap();
}
}
}
r_250 = r_209;
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o4(mut v_220: Tstrata_types_DurationUnit, mut v_221: Tstrata_types_Expr) -> Arc<String> {
let mut r_234: Arc<String>;
let mut r_250: Arc<String>;
{ let __nm_s = v_220;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
let mut t_222: Arc<String>;
let mut t_223: Arc<String>;
let mut t_224: Arc<String>;
let mut t_225: Arc<String>;
t_222 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0be5086e();
t_223 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_221);
t_224 = __nm_cat(t_222, &*{t_223});
t_225 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_234 = __nm_cat(t_224, &*{t_225});
}
__nm_Tstrata_types_DurationUnit::C1 => {
let mut t_226: Arc<String>;
let mut t_227: Arc<String>;
let mut t_228: Arc<String>;
let mut t_229: Arc<String>;
t_226 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kc2f5ee82();
t_227 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_221);
t_228 = __nm_cat(t_226, &*{t_227});
t_229 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_234 = __nm_cat(t_228, &*{t_229});
}
__nm_Tstrata_types_DurationUnit::C2 => {
let mut t_230: Arc<String>;
let mut t_231: Arc<String>;
let mut t_232: Arc<String>;
let mut t_233: Arc<String>;
t_230 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k03cfe65e();
t_231 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_221);
t_232 = __nm_cat(t_230, &*{t_231});
t_233 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_234 = __nm_cat(t_232, &*{t_233});
}
_ => {
__nm_trap();
}
}
}
r_250 = r_234;
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o5(mut v_2: Tstrata_types_Scope, mut v_3: Arc<String>) -> Arc<String> {
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut r_250: Arc<String>;
t_4 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315(v_2);
t_5 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd8df29c0();
t_6 = __nm_cat(t_4, &*{t_5});
r_250 = __nm_cat(t_6, &*{v_3});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o6(mut v_7: Tstrata_types_Scope, mut v_8: Arc<String>, mut v_9: Arc<String>) -> Arc<String> {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut r_250: Arc<String>;
t_10 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315(v_7);
t_11 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd8df29c0();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = __nm_cat(t_12, &*{v_8});
t_14 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd8df29c0();
t_15 = __nm_cat(t_13, &*{t_14});
r_250 = __nm_cat(t_15, &*{v_9});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o7(mut v_18: Tstrata_types_RoleId) -> Arc<String> {
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut r_250: Arc<String>;
t_19 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kacbec879();
t_20 = __nm_cat(t_19, &*{v_18.f_0});
t_21 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_20, &*{t_21});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o8(mut v_22: Tstrata_types_Expr) -> Arc<String> {
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut r_250: Arc<String>;
t_23 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k298b1a99();
t_24 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_25, &*{t_26});
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o9(mut v_27: Arc<Vec<Tstrata_types_Expr>>) -> Arc<String> {
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut r_250: Arc<String>;
t_28 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0912c087();
t_29 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k91ab3ad1();
t_30 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k73ed16f2();
r_250 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(v_27, t_28, t_29, t_30);
return r_250;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut r_644: Tstrata_types_Result_5281cd8e;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
let mut t_1: Tstrata_types_Shape;
v_0 = __f0;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_78636de6(v_0);
r_644 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_1)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_2: Tstrata_types_Scope;
let mut v_3: Arc<String>;
let mut t_4: Tstd_Option_ac72a09a;
let mut t_5: Tstrata_types_Result_5281cd8e;
let mut r_8: Tstrata_types_Result_5281cd8e;
v_2 = __f0;
v_3 = __f1;
t_4 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfc61c9e8();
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
r_644 = r_8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_9: Tstrata_types_Scope;
let mut v_10: Arc<String>;
let mut v_11: Arc<String>;
v_9 = __f0;
v_10 = __f1;
v_11 = __f2;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o0(a1, v_10, v_9, v_11);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_21: Arc<String>;
let mut t_22: u8;
let mut t_23: u8;
let mut r_26: Tstrata_types_Result_5281cd8e;
v_21 = __f0;
t_22 = (&*(a1.f_3))(v_21.clone());
t_23 = ((t_22) ^ (1u8));
if (t_23) != 0 {
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
t_24 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k18c25c4c();
t_25 = __nm_cat(t_24, &*{v_21});
r_26 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_25)) };
} else {
r_26 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9();
}
r_644 = r_26;
}
__nm_Tstrata_types_Expr::C4 => {
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920();
}
__nm_Tstrata_types_Expr::C5 => {
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_27: Tstrata_types_RoleId;
let mut t_28: u8;
let mut t_29: u8;
let mut r_32: Tstrata_types_Result_5281cd8e;
v_27 = __f0;
t_28 = (&*(a1.f_4))(v_27.f_0.clone());
t_29 = ((t_28) ^ (1u8));
if (t_29) != 0 {
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
t_30 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k4d538ed2();
t_31 = __nm_cat(t_30, &*{v_27.f_0});
r_32 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_31)) };
} else {
r_32 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
r_644 = r_32;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_33: Tstrata_types_Expr;
v_33 = __f0;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o1(v_33, a1);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_44: Arc<Vec<Tstrata_types_Expr>>;
v_44 = __f0;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o2(v_44, a1);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_63: Arc<Vec<Tstrata_types_Expr>>;
v_63 = __f0;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o3(v_63, a1);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_82: Tstrata_types_CmpOp;
let mut v_83: Tstrata_types_Expr;
let mut v_84: Tstrata_types_Expr;
v_82 = __f0;
v_83 = __f1;
v_84 = __f2;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o4(v_82, v_83, a1, v_84);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_290: Tstrata_types_Expr;
let mut v_291: Tstrata_types_Expr;
v_290 = __f0;
v_291 = __f1;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o5(v_290, a1, v_291);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_306: Tstrata_types_Expr;
let mut t_307: Tstrata_types_Result_5281cd8e;
let mut r_310: Tstrata_types_Result_5281cd8e;
v_306 = __f0;
t_307 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_306, a1);
{ let __nm_s = t_307;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
r_310 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_309: Arc<String>;
v_309 = __f0;
r_310 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_309)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_310;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_311: Tstrata_types_Expr;
v_311 = __f0;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o6(v_311, a1);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_322: Tstrata_types_Expr;
v_322 = __f0;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o7(v_322, a1);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_333: Tstrata_types_Expr;
let mut v_334: Tstrata_types_Expr;
v_333 = __f0;
v_334 = __f1;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o8(v_333, a1, v_334);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_358: Tstrata_types_Expr;
let mut v_359: Tstrata_types_Expr;
v_358 = __f0;
v_359 = __f1;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o9(v_358, a1, v_359);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_380: Tstrata_types_Expr;
v_380 = __f0;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o10(v_380, a1);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_391: Tstrata_types_Expr;
v_391 = __f0;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o11(v_391, a1);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_402: Tstrata_types_Expr;
v_402 = __f0;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o12(v_402, a1);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_413: Tstrata_types_Expr;
let mut v_414: Tstrata_types_Expr;
let mut v_415: Tstrata_types_Expr;
let mut v_416: Tstrata_types_Expr;
v_413 = __f0;
v_414 = __f1;
v_415 = __f2;
v_416 = __f3;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o13(v_413, a1, v_414, v_415, v_416);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_450: Tstrata_types_Expr;
let mut v_451: Tstrata_types_Expr;
let mut v_452: Tstrata_types_Expr;
v_450 = __f0;
v_451 = __f1;
v_452 = __f2;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o14(v_450, a1, v_451, v_452);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_492: Tstrata_types_ArithOp;
let mut v_493: Tstrata_types_Expr;
let mut v_494: Tstrata_types_Expr;
v_492 = __f0;
v_493 = __f1;
v_494 = __f2;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o15(v_492, v_493, a1, v_494);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_556: Tstrata_types_Expr;
let mut v_557: Tstrata_types_Expr;
v_556 = __f0;
v_557 = __f1;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o16(v_556, a1, v_557);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_578: Tstrata_types_DurationUnit;
let mut v_579: Tstrata_types_Expr;
v_578 = __f0;
v_579 = __f1;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o17(v_578, v_579, a1);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_611: Tstrata_types_Expr;
let mut v_612: Tstrata_types_Expr;
v_611 = __f0;
v_612 = __f1;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o18(v_611, a1, v_612);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_633: Tstrata_types_Expr;
v_633 = __f0;
r_644 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o19(v_633, a1);
}
_ => {
__nm_trap();
}
}
}
return r_644;
}

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0417580a__nm_init() -> Arc<String> {
return Arc::new(String::from("minutes"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0417580a() -> Arc<String> { __nm_konst(16836178722856363231u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0417580a", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0417580a__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0d2e7704__nm_init() -> Arc<String> {
return Arc::new(String::from("ancestor_of"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0d2e7704() -> Arc<String> { __nm_konst(4682220209551260182u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0d2e7704", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0d2e7704__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9__nm_init() -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstrata_types_Shape;
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
return Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9() -> Tstrata_types_Result_5281cd8e { __nm_konst(15298404389431823261u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
let mut t_2: Arc<Vec<Tstrata_types_Shape>>;
let mut t_3: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_3 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(14900954366356160676u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k18c25c4c__nm_init() -> Arc<String> {
return Arc::new(String::from("undeclared parameter "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k18c25c4c() -> Arc<String> { __nm_konst(15957528800623225079u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k18c25c4c", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k18c25c4c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k19b2f3d8__nm_init() -> Arc<String> {
return Arc::new(String::from("is_slug"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k19b2f3d8() -> Arc<String> { __nm_konst(14134918570213944898u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k19b2f3d8", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k19b2f3d8__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k273e0330__nm_init() -> Arc<String> {
return Arc::new(String::from("days"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k273e0330() -> Arc<String> { __nm_konst(10790329394402493484u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k273e0330", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k273e0330__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
let mut t_2: Arc<Vec<Tstrata_types_Shape>>;
let mut t_3: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_3 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(17653763509553444970u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920__nm_init() -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstrata_types_Shape;
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
return Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920() -> Tstrata_types_Result_5281cd8e { __nm_konst(3262020801739622487u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3a287bb9__nm_init() -> Arc<String> {
return Arc::new(String::from("is_emoji"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3a287bb9() -> Arc<String> { __nm_konst(16492887713993962427u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3a287bb9", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3a287bb9__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3d19c2f0__nm_init() -> Arc<String> {
return Arc::new(String::from("in"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3d19c2f0() -> Arc<String> { __nm_konst(14287430461368741479u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3d19c2f0", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3d19c2f0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3f18d05a__nm_init() -> Arc<String> {
return Arc::new(String::from("contains"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3f18d05a() -> Arc<String> { __nm_konst(7852917491923096942u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3f18d05a", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3f18d05a__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9__nm_init() -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstrata_types_Shape;
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
return Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9() -> Tstrata_types_Result_5281cd8e { __nm_konst(6854623716948729341u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k4d538ed2__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown role "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k4d538ed2() -> Arc<String> { __nm_konst(13429199449102429901u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k4d538ed2", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k4d538ed2__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6() -> Tstrata_types_Result_6525f067 { __nm_konst(11629269292773972281u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6__nm_init) }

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
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_3 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_5 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_7 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
t_8 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_9 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
return { let mut __t = t_8; let __v = t_9; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k57fdc359() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(16314169010387651900u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k57fdc359", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k57fdc359__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44__nm_init() -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstrata_types_Shape;
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
return Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44() -> Tstrata_types_Result_5281cd8e { __nm_konst(7137017814165576945u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5a195660__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5a195660() -> Arc<String> { __nm_konst(17193576580507700662u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5a195660", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5a195660__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2__nm_init() -> Arc<String> {
return Arc::new(String::from("ordering"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2() -> Arc<String> { __nm_konst(10465664425547504872u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k64085c69__nm_init() -> Arc<String> {
return Arc::new(String::from("starts_with"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k64085c69() -> Arc<String> { __nm_konst(9261360616688473584u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k64085c69", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k64085c69__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k667a18e4__nm_init() -> Arc<String> {
return Arc::new(String::from("and/or"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k667a18e4() -> Arc<String> { __nm_konst(13566278835140305989u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k667a18e4", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k667a18e4__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b() -> Tstrata_types_Shape { __nm_konst(12593920117465622702u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(340664435227121281u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k7268ecdb__nm_init() -> Arc<String> {
return Arc::new(String::from("if branches differ: "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k7268ecdb() -> Arc<String> { __nm_konst(3210789506818377430u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k7268ecdb", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k7268ecdb__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k766a0935__nm_init() -> Arc<String> {
return Arc::new(String::from("lower"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k766a0935() -> Arc<String> { __nm_konst(514545474211011208u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k766a0935", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k766a0935__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k781c8fe7__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k781c8fe7() -> Tstrata_types_Shape { __nm_konst(13380278717584026885u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k781c8fe7", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k781c8fe7__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k7b293040__nm_init() -> Arc<String> {
return Arc::new(String::from("graphemes"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k7b293040() -> Arc<String> { __nm_konst(17195499632652184095u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k7b293040", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k7b293040__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k821909c9__nm_init() -> Arc<String> {
return Arc::new(String::from("hours"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k821909c9() -> Arc<String> { __nm_konst(368705186115438848u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k821909c9", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k821909c9__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k833195d5__nm_init() -> Arc<String> {
return Arc::new(String::from(" and "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k833195d5() -> Arc<String> { __nm_konst(13626082951425218747u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k833195d5", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k833195d5__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k83a6bed3__nm_init() -> Arc<String> {
return Arc::new(String::from("+"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k83a6bed3() -> Arc<String> { __nm_konst(15441214911774125953u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k83a6bed3", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k83a6bed3__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k99290cbc__nm_init() -> Arc<String> {
return Arc::new(String::from("not"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k99290cbc() -> Arc<String> { __nm_konst(15059865322313714774u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k99290cbc", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k99290cbc__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(9245532323956100253u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(11554141065251979536u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd05763c0__nm_init() -> Arc<String> {
return Arc::new(String::from("*"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd05763c0() -> Arc<String> { __nm_konst(8760494331610622013u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd05763c0", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd05763c0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd5653154__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd5653154() -> Arc<String> { __nm_konst(15578468319444193041u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd5653154", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd5653154__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd7319111__nm_init() -> Arc<String> {
return Arc::new(String::from(" with "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd7319111() -> Arc<String> { __nm_konst(9108265702772308730u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd7319111", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd7319111__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd8fcc362__nm_init() -> Arc<String> {
return Arc::new(String::from("ms_between"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd8fcc362() -> Arc<String> { __nm_konst(3145893878860049752u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd8fcc362", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd8fcc362__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd95d4fe8__nm_init() -> Arc<String> {
return Arc::new(String::from("if"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd95d4fe8() -> Arc<String> { __nm_konst(17420373658189654656u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd95d4fe8", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd95d4fe8__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_ke6dc4202__nm_init() -> Arc<String> {
return Arc::new(String::from("len"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_ke6dc4202() -> Arc<String> { __nm_konst(17099867930145235126u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_ke6dc4202", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_ke6dc4202__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
let mut t_2: Arc<Vec<Tstrata_types_Shape>>;
let mut t_3: Tstrata_types_Shape;
let mut t_4: Arc<Vec<Tstrata_types_Shape>>;
let mut t_5: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_3 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_5 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
return { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(14012985607180016989u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2__nm_init() -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstrata_types_Shape;
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
return Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2() -> Tstrata_types_Result_5281cd8e { __nm_konst(7517469444891216355u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(11748487744604986899u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf82d1de0__nm_init() -> Arc<String> {
return Arc::new(String::from("cannot compare "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf82d1de0() -> Arc<String> { __nm_konst(16801399941445061195u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf82d1de0", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf82d1de0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(17588447377478298255u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfc61c9e8__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfc61c9e8() -> Tstd_Option_ac72a09a { __nm_konst(16792035777219606935u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfc61c9e8", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfc61c9e8__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff30182a__nm_init() -> Arc<String> {
return Arc::new(String::from("concat"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff30182a() -> Arc<String> { __nm_konst(4524669068457183748u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff30182a", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff30182a__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>>;
let mut t_1: Tstrata_types_Shape;
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(3672487400799077082u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o0(mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_10: Arc<String>, mut v_9: Tstrata_types_Scope, mut v_11: Arc<String>) -> Tstrata_types_Result_5281cd8e {
let mut t_12: Tstrata_types_Result_6525f067;
let mut r_20: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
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
r_644 = r_20;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o1(mut v_33: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_34: Tstrata_types_Result_5281cd8e;
let mut r_43: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_34 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_33, a1);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_35: Tstrata_types_Shape;
let mut t_36: Arc<Vec<Tstrata_types_Shape>>;
let mut t_37: Arc<String>;
let mut t_38: Tstrata_types_Result_6525f067;
let mut r_41: Tstrata_types_Result_5281cd8e;
v_35 = __f0;
t_36 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f();
t_37 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k99290cbc();
t_38 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_35, t_36, t_37);
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_41 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_40: Arc<String>;
v_40 = __f0;
r_41 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_42: Arc<String>;
v_42 = __f0;
r_43 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_43;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o10(mut v_380: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_381: Tstrata_types_Result_5281cd8e;
let mut r_390: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_381 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_380, a1);
{ let __nm_s = t_381;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_382: Tstrata_types_Shape;
let mut t_383: Arc<Vec<Tstrata_types_Shape>>;
let mut t_384: Arc<String>;
let mut t_385: Tstrata_types_Result_6525f067;
let mut r_388: Tstrata_types_Result_5281cd8e;
v_382 = __f0;
t_383 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_384 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k19b2f3d8();
t_385 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_382, t_383, t_384);
{ let __nm_s = t_385;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_388 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_387: Arc<String>;
v_387 = __f0;
r_388 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_387)) };
}
_ => {
__nm_trap();
}
}
}
r_390 = r_388;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_389: Arc<String>;
v_389 = __f0;
r_390 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_389)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_390;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o11(mut v_391: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_392: Tstrata_types_Result_5281cd8e;
let mut r_401: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_392 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_391, a1);
{ let __nm_s = t_392;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_393: Tstrata_types_Shape;
let mut t_394: Arc<Vec<Tstrata_types_Shape>>;
let mut t_395: Arc<String>;
let mut t_396: Tstrata_types_Result_6525f067;
let mut r_399: Tstrata_types_Result_5281cd8e;
v_393 = __f0;
t_394 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_395 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k7b293040();
t_396 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_393, t_394, t_395);
{ let __nm_s = t_396;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_399 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_398: Arc<String>;
v_398 = __f0;
r_399 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_398)) };
}
_ => {
__nm_trap();
}
}
}
r_401 = r_399;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_400: Arc<String>;
v_400 = __f0;
r_401 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_400)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_401;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o12(mut v_402: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_403: Tstrata_types_Result_5281cd8e;
let mut r_412: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_403 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_402, a1);
{ let __nm_s = t_403;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_404: Tstrata_types_Shape;
let mut t_405: Arc<Vec<Tstrata_types_Shape>>;
let mut t_406: Arc<String>;
let mut t_407: Tstrata_types_Result_6525f067;
let mut r_410: Tstrata_types_Result_5281cd8e;
v_404 = __f0;
t_405 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_406 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3a287bb9();
t_407 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_404, t_405, t_406);
{ let __nm_s = t_407;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_410 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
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
r_644 = r_412;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o13(mut v_413: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_414: Tstrata_types_Expr, mut v_415: Tstrata_types_Expr, mut v_416: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_417: Tstrata_types_Result_5281cd8e;
let mut r_449: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_417 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_413, a1.clone());
{ let __nm_s = t_417;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_418: Tstrata_types_Shape;
let mut t_419: Arc<Vec<Tstrata_types_Shape>>;
let mut t_420: Arc<String>;
let mut t_421: Tstrata_types_Result_6525f067;
let mut r_447: Tstrata_types_Result_5281cd8e;
v_418 = __f0;
t_419 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3();
t_420 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0d2e7704();
t_421 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_418, t_419, t_420);
{ let __nm_s = t_421;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_423: Tstrata_types_Result_5281cd8e;
let mut r_445: Tstrata_types_Result_5281cd8e;
t_423 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_414, a1.clone());
{ let __nm_s = t_423;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_424: Tstrata_types_Shape;
let mut t_425: Arc<Vec<Tstrata_types_Shape>>;
let mut t_426: Arc<String>;
let mut t_427: Tstrata_types_Result_6525f067;
let mut r_443: Tstrata_types_Result_5281cd8e;
v_424 = __f0;
t_425 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3();
t_426 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0d2e7704();
t_427 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_424, t_425, t_426);
{ let __nm_s = t_427;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_429: Tstrata_types_Result_bf59562b;
let mut r_441: Tstrata_types_Result_5281cd8e;
t_429 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_415);
{ let __nm_s = t_429;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_430: Arc<String>;
let mut t_431: Tstrata_types_Result_bf59562b;
let mut r_439: Tstrata_types_Result_5281cd8e;
v_430 = __f0;
t_431 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_416);
{ let __nm_s = t_431;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_432: Arc<String>;
let mut t_433: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>;
let mut t_434: Tstrata_types_Result_6525f067;
let mut r_437: Tstrata_types_Result_5281cd8e;
v_432 = __f0;
t_433 = (&*(a1.f_2))(v_430);
t_434 = (&*(t_433))(v_432);
{ let __nm_s = t_434;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_437 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_436: Arc<String>;
v_436 = __f0;
r_437 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_436)) };
}
_ => {
__nm_trap();
}
}
}
r_439 = r_437;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_438: Arc<String>;
v_438 = __f0;
r_439 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_438)) };
}
_ => {
__nm_trap();
}
}
}
r_441 = r_439;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_440: Arc<String>;
v_440 = __f0;
r_441 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_440)) };
}
_ => {
__nm_trap();
}
}
}
r_443 = r_441;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_442: Arc<String>;
v_442 = __f0;
r_443 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_442)) };
}
_ => {
__nm_trap();
}
}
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
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_448: Arc<String>;
v_448 = __f0;
r_449 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_448)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_449;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o14(mut v_450: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_451: Tstrata_types_Expr, mut v_452: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_453: Tstrata_types_Result_5281cd8e;
let mut r_491: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_453 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_450, a1.clone());
{ let __nm_s = t_453;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_454: Tstrata_types_Shape;
let mut t_455: Arc<Vec<Tstrata_types_Shape>>;
let mut t_456: Arc<String>;
let mut t_457: Tstrata_types_Result_6525f067;
let mut r_489: Tstrata_types_Result_5281cd8e;
v_454 = __f0;
t_455 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f();
t_456 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd95d4fe8();
t_457 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_454, t_455, t_456);
{ let __nm_s = t_457;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_459: Tstrata_types_Result_5281cd8e;
let mut r_487: Tstrata_types_Result_5281cd8e;
t_459 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_451, a1.clone());
{ let __nm_s = t_459;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_460: Tstrata_types_Shape;
let mut t_461: Tstrata_types_Result_5281cd8e;
let mut r_485: Tstrata_types_Result_5281cd8e;
v_460 = __f0;
t_461 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_452, a1);
{ let __nm_s = t_461;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_462: Tstrata_types_Shape;
let mut t_463: Tstrata_types_Shape;
let mut t_464: u8;
let mut t_465: u8;
let mut t_466: Tstrata_types_Shape;
let mut t_467: u8;
let mut t_468: u8;
let mut t_469: u8;
let mut t_470: u8;
let mut t_471: u8;
let mut t_472: u8;
let mut r_483: Tstrata_types_Result_5281cd8e;
v_462 = __f0;
t_463 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_464 = k_strata_types_Shape_eq_003b5d33_u(v_460.clone(), t_463);
t_465 = ((t_464) ^ (1u8));
t_466 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_467 = k_strata_types_Shape_eq_003b5d33_u(v_462.clone(), t_466);
t_468 = ((t_467) ^ (1u8));
t_469 = ((t_465) & (t_468));
t_470 = k_strata_types_Shape_eq_003b5d33_u(v_460.clone(), v_462.clone());
t_471 = ((t_470) ^ (1u8));
t_472 = ((t_469) & (t_471));
if (t_472) != 0 {
let mut t_473: Arc<String>;
let mut t_474: Arc<String>;
let mut t_475: Arc<String>;
let mut t_476: Arc<String>;
let mut t_477: Arc<String>;
let mut t_478: Arc<String>;
let mut t_479: Arc<String>;
t_473 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k7268ecdb();
t_474 = k_strata_kernel_debug_types_Shape_d236c0b5(v_460);
t_475 = __nm_cat(t_473, &*{t_474});
t_476 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k833195d5();
t_477 = __nm_cat(t_475, &*{t_476});
t_478 = k_strata_kernel_debug_types_Shape_d236c0b5(v_462);
t_479 = __nm_cat(t_477, &*{t_478});
r_483 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_479)) };
} else {
let mut t_480: Tstrata_types_Shape;
let mut t_481: u8;
let mut r_482: Tstrata_types_Result_5281cd8e;
t_480 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_481 = k_strata_types_Shape_eq_003b5d33_u(v_460.clone(), t_480);
if (t_481) != 0 {
r_482 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_462)) };
} else {
r_482 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_460)) };
}
r_483 = r_482;
}
r_485 = r_483;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_484: Arc<String>;
v_484 = __f0;
r_485 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_484)) };
}
_ => {
__nm_trap();
}
}
}
r_487 = r_485;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_486: Arc<String>;
v_486 = __f0;
r_487 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_486)) };
}
_ => {
__nm_trap();
}
}
}
r_489 = r_487;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_488: Arc<String>;
v_488 = __f0;
r_489 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_488)) };
}
_ => {
__nm_trap();
}
}
}
r_491 = r_489;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_490: Arc<String>;
v_490 = __f0;
r_491 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_490)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_491;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o15(mut v_492: Tstrata_types_ArithOp, mut v_493: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_494: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut r_555: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
{ let __nm_s = v_492;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
let mut t_495: Tstrata_types_Result_5281cd8e;
let mut r_514: Tstrata_types_Result_5281cd8e;
t_495 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_493, a1.clone());
{ let __nm_s = t_495;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_496: Tstrata_types_Shape;
let mut t_497: Arc<Vec<Tstrata_types_Shape>>;
let mut t_498: Arc<String>;
let mut t_499: Tstrata_types_Result_6525f067;
let mut r_512: Tstrata_types_Result_5281cd8e;
v_496 = __f0;
t_497 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a();
t_498 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k83a6bed3();
t_499 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_496.clone(), t_497, t_498);
{ let __nm_s = t_499;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_501: Tstrata_types_Result_5281cd8e;
let mut r_510: Tstrata_types_Result_5281cd8e;
t_501 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_494, a1);
{ let __nm_s = t_501;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_502: Tstrata_types_Shape;
let mut t_503: Arc<Vec<Tstrata_types_Shape>>;
let mut t_504: Arc<String>;
let mut t_505: Tstrata_types_Result_6525f067;
let mut r_508: Tstrata_types_Result_5281cd8e;
v_502 = __f0;
t_503 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_504 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k83a6bed3();
t_505 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_502, t_503, t_504);
{ let __nm_s = t_505;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_508 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_496)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_507: Arc<String>;
v_507 = __f0;
r_508 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_507)) };
}
_ => {
__nm_trap();
}
}
}
r_510 = r_508;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_509: Arc<String>;
v_509 = __f0;
r_510 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_509)) };
}
_ => {
__nm_trap();
}
}
}
r_512 = r_510;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_511: Arc<String>;
v_511 = __f0;
r_512 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_511)) };
}
_ => {
__nm_trap();
}
}
}
r_514 = r_512;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_513: Arc<String>;
v_513 = __f0;
r_514 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_513)) };
}
_ => {
__nm_trap();
}
}
}
r_555 = r_514;
}
__nm_Tstrata_types_ArithOp::C1 => {
let mut t_515: Tstrata_types_Result_5281cd8e;
let mut r_534: Tstrata_types_Result_5281cd8e;
t_515 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_493, a1.clone());
{ let __nm_s = t_515;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_516: Tstrata_types_Shape;
let mut t_517: Arc<Vec<Tstrata_types_Shape>>;
let mut t_518: Arc<String>;
let mut t_519: Tstrata_types_Result_6525f067;
let mut r_532: Tstrata_types_Result_5281cd8e;
v_516 = __f0;
t_517 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a();
t_518 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5a195660();
t_519 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_516.clone(), t_517, t_518);
{ let __nm_s = t_519;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_521: Tstrata_types_Result_5281cd8e;
let mut r_530: Tstrata_types_Result_5281cd8e;
t_521 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_494, a1);
{ let __nm_s = t_521;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_522: Tstrata_types_Shape;
let mut t_523: Arc<Vec<Tstrata_types_Shape>>;
let mut t_524: Arc<String>;
let mut t_525: Tstrata_types_Result_6525f067;
let mut r_528: Tstrata_types_Result_5281cd8e;
v_522 = __f0;
t_523 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_524 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5a195660();
t_525 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_522, t_523, t_524);
{ let __nm_s = t_525;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_528 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_516)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_527: Arc<String>;
v_527 = __f0;
r_528 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_527)) };
}
_ => {
__nm_trap();
}
}
}
r_530 = r_528;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_529: Arc<String>;
v_529 = __f0;
r_530 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_529)) };
}
_ => {
__nm_trap();
}
}
}
r_532 = r_530;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_531: Arc<String>;
v_531 = __f0;
r_532 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_531)) };
}
_ => {
__nm_trap();
}
}
}
r_534 = r_532;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_533: Arc<String>;
v_533 = __f0;
r_534 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_533)) };
}
_ => {
__nm_trap();
}
}
}
r_555 = r_534;
}
__nm_Tstrata_types_ArithOp::C2 => {
let mut t_535: Tstrata_types_Result_5281cd8e;
let mut r_554: Tstrata_types_Result_5281cd8e;
t_535 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_493, a1.clone());
{ let __nm_s = t_535;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_536: Tstrata_types_Shape;
let mut t_537: Arc<Vec<Tstrata_types_Shape>>;
let mut t_538: Arc<String>;
let mut t_539: Tstrata_types_Result_6525f067;
let mut r_552: Tstrata_types_Result_5281cd8e;
v_536 = __f0;
t_537 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_538 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd05763c0();
t_539 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_536, t_537, t_538);
{ let __nm_s = t_539;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_541: Tstrata_types_Result_5281cd8e;
let mut r_550: Tstrata_types_Result_5281cd8e;
t_541 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_494, a1);
{ let __nm_s = t_541;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_542: Tstrata_types_Shape;
let mut t_543: Arc<Vec<Tstrata_types_Shape>>;
let mut t_544: Arc<String>;
let mut t_545: Tstrata_types_Result_6525f067;
let mut r_548: Tstrata_types_Result_5281cd8e;
v_542 = __f0;
t_543 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_544 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd05763c0();
t_545 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_542, t_543, t_544);
{ let __nm_s = t_545;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_548 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_547: Arc<String>;
v_547 = __f0;
r_548 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_547)) };
}
_ => {
__nm_trap();
}
}
}
r_550 = r_548;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_549: Arc<String>;
v_549 = __f0;
r_550 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_549)) };
}
_ => {
__nm_trap();
}
}
}
r_552 = r_550;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_551: Arc<String>;
v_551 = __f0;
r_552 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_551)) };
}
_ => {
__nm_trap();
}
}
}
r_554 = r_552;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_553: Arc<String>;
v_553 = __f0;
r_554 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_553)) };
}
_ => {
__nm_trap();
}
}
}
r_555 = r_554;
}
_ => {
__nm_trap();
}
}
}
r_644 = r_555;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o16(mut v_556: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_557: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_558: Tstrata_types_Result_5281cd8e;
let mut r_577: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_558 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_556, a1.clone());
{ let __nm_s = t_558;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_559: Tstrata_types_Shape;
let mut t_560: Arc<Vec<Tstrata_types_Shape>>;
let mut t_561: Arc<String>;
let mut t_562: Tstrata_types_Result_6525f067;
let mut r_575: Tstrata_types_Result_5281cd8e;
v_559 = __f0;
t_560 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9();
t_561 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd8fcc362();
t_562 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_559, t_560, t_561);
{ let __nm_s = t_562;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_564: Tstrata_types_Result_5281cd8e;
let mut r_573: Tstrata_types_Result_5281cd8e;
t_564 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_557, a1);
{ let __nm_s = t_564;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_565: Tstrata_types_Shape;
let mut t_566: Arc<Vec<Tstrata_types_Shape>>;
let mut t_567: Arc<String>;
let mut t_568: Tstrata_types_Result_6525f067;
let mut r_571: Tstrata_types_Result_5281cd8e;
v_565 = __f0;
t_566 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9();
t_567 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd8fcc362();
t_568 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_565, t_566, t_567);
{ let __nm_s = t_568;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_571 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_570: Arc<String>;
v_570 = __f0;
r_571 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_570)) };
}
_ => {
__nm_trap();
}
}
}
r_573 = r_571;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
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
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_576: Arc<String>;
v_576 = __f0;
r_577 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_576)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_577;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o17(mut v_578: Tstrata_types_DurationUnit, mut v_579: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut r_610: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
{ let __nm_s = v_578;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
let mut t_580: Tstrata_types_Result_5281cd8e;
let mut r_589: Tstrata_types_Result_5281cd8e;
t_580 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_579, a1);
{ let __nm_s = t_580;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_581: Tstrata_types_Shape;
let mut t_582: Arc<Vec<Tstrata_types_Shape>>;
let mut t_583: Arc<String>;
let mut t_584: Tstrata_types_Result_6525f067;
let mut r_587: Tstrata_types_Result_5281cd8e;
v_581 = __f0;
t_582 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_583 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k273e0330();
t_584 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_581, t_582, t_583);
{ let __nm_s = t_584;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_587 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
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
r_610 = r_589;
}
__nm_Tstrata_types_DurationUnit::C1 => {
let mut t_590: Tstrata_types_Result_5281cd8e;
let mut r_599: Tstrata_types_Result_5281cd8e;
t_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_579, a1);
{ let __nm_s = t_590;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_591: Tstrata_types_Shape;
let mut t_592: Arc<Vec<Tstrata_types_Shape>>;
let mut t_593: Arc<String>;
let mut t_594: Tstrata_types_Result_6525f067;
let mut r_597: Tstrata_types_Result_5281cd8e;
v_591 = __f0;
t_592 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_593 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k821909c9();
t_594 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_591, t_592, t_593);
{ let __nm_s = t_594;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_597 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_596: Arc<String>;
v_596 = __f0;
r_597 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_596)) };
}
_ => {
__nm_trap();
}
}
}
r_599 = r_597;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_598: Arc<String>;
v_598 = __f0;
r_599 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_598)) };
}
_ => {
__nm_trap();
}
}
}
r_610 = r_599;
}
__nm_Tstrata_types_DurationUnit::C2 => {
let mut t_600: Tstrata_types_Result_5281cd8e;
let mut r_609: Tstrata_types_Result_5281cd8e;
t_600 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_579, a1);
{ let __nm_s = t_600;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_601: Tstrata_types_Shape;
let mut t_602: Arc<Vec<Tstrata_types_Shape>>;
let mut t_603: Arc<String>;
let mut t_604: Tstrata_types_Result_6525f067;
let mut r_607: Tstrata_types_Result_5281cd8e;
v_601 = __f0;
t_602 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_603 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0417580a();
t_604 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_601, t_602, t_603);
{ let __nm_s = t_604;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_607 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_606: Arc<String>;
v_606 = __f0;
r_607 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_606)) };
}
_ => {
__nm_trap();
}
}
}
r_609 = r_607;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_608: Arc<String>;
v_608 = __f0;
r_609 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_608)) };
}
_ => {
__nm_trap();
}
}
}
r_610 = r_609;
}
_ => {
__nm_trap();
}
}
}
r_644 = r_610;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o18(mut v_611: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_612: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_613: Tstrata_types_Result_5281cd8e;
let mut r_632: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_613 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_611, a1.clone());
{ let __nm_s = t_613;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_614: Tstrata_types_Shape;
let mut t_615: Arc<Vec<Tstrata_types_Shape>>;
let mut t_616: Arc<String>;
let mut t_617: Tstrata_types_Result_6525f067;
let mut r_630: Tstrata_types_Result_5281cd8e;
v_614 = __f0;
t_615 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_616 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff30182a();
t_617 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_614, t_615, t_616);
{ let __nm_s = t_617;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_619: Tstrata_types_Result_5281cd8e;
let mut r_628: Tstrata_types_Result_5281cd8e;
t_619 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_612, a1);
{ let __nm_s = t_619;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_620: Tstrata_types_Shape;
let mut t_621: Arc<Vec<Tstrata_types_Shape>>;
let mut t_622: Arc<String>;
let mut t_623: Tstrata_types_Result_6525f067;
let mut r_626: Tstrata_types_Result_5281cd8e;
v_620 = __f0;
t_621 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_622 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff30182a();
t_623 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_620, t_621, t_622);
{ let __nm_s = t_623;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_626 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_625: Arc<String>;
v_625 = __f0;
r_626 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_625)) };
}
_ => {
__nm_trap();
}
}
}
r_628 = r_626;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_627: Arc<String>;
v_627 = __f0;
r_628 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_627)) };
}
_ => {
__nm_trap();
}
}
}
r_630 = r_628;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_629: Arc<String>;
v_629 = __f0;
r_630 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_629)) };
}
_ => {
__nm_trap();
}
}
}
r_632 = r_630;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_631: Arc<String>;
v_631 = __f0;
r_632 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_631)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_632;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o19(mut v_633: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_634: Tstrata_types_Result_5281cd8e;
let mut r_643: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_634 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_633, a1);
{ let __nm_s = t_634;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_635: Tstrata_types_Shape;
let mut t_636: Arc<Vec<Tstrata_types_Shape>>;
let mut t_637: Arc<String>;
let mut t_638: Tstrata_types_Result_6525f067;
let mut r_641: Tstrata_types_Result_5281cd8e;
v_635 = __f0;
t_636 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k57fdc359();
t_637 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd5653154();
t_638 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_635, t_636, t_637);
{ let __nm_s = t_638;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_641 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_640: Arc<String>;
v_640 = __f0;
r_641 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_640)) };
}
_ => {
__nm_trap();
}
}
}
r_643 = r_641;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_642: Arc<String>;
v_642 = __f0;
r_643 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_642)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_643;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o2(mut v_44: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_45: Tstrata_types_Result_6525f067;
let mut t_46: Tstrata_types_Result_6525f067;
let mut t_48: u64;
let mut t_49: u64;
let mut r_62: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_45 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6();
t_46 = t_45;
t_48 = 0u64;
t_49 = (v_44.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.check");
let mut t_47: Tstrata_types_Expr;
let mut r_59: Tstrata_types_Result_6525f067;
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
t_47 = v_44[__nm_ix(t_48)].clone();
{ let __nm_s = t_46.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_52: Tstrata_types_Result_5281cd8e;
let mut r_57: Tstrata_types_Result_6525f067;
t_52 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_47, a1.clone());
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_53: Tstrata_types_Shape;
let mut t_54: Arc<Vec<Tstrata_types_Shape>>;
let mut t_55: Arc<String>;
v_53 = __f0;
t_54 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f();
t_55 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k667a18e4();
r_57 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_53, t_54, t_55);
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_56: Arc<String>;
v_56 = __f0;
r_57 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_57;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_59 = t_46;
}
_ => {
__nm_trap();
}
}
}
t_46 = r_59;
t_48 = (t_48).wrapping_add(1u64);
}
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_62 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_61: Arc<String>;
v_61 = __f0;
r_62 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_61)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_62;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o3(mut v_63: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_64: Tstrata_types_Result_6525f067;
let mut t_65: Tstrata_types_Result_6525f067;
let mut t_67: u64;
let mut t_68: u64;
let mut r_81: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_64 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6();
t_65 = t_64;
t_67 = 0u64;
t_68 = (v_63.len() as u64);
'l_L_69: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.check");
let mut t_66: Tstrata_types_Expr;
let mut r_78: Tstrata_types_Result_6525f067;
if ((((t_67) >= (t_68)) as u8)) != 0 {
break 'l_L_69;
} else {
}
t_66 = v_63[__nm_ix(t_67)].clone();
{ let __nm_s = t_65.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_71: Tstrata_types_Result_5281cd8e;
let mut r_76: Tstrata_types_Result_6525f067;
t_71 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_66, a1.clone());
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_72: Tstrata_types_Shape;
let mut t_73: Arc<Vec<Tstrata_types_Shape>>;
let mut t_74: Arc<String>;
v_72 = __f0;
t_73 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f();
t_74 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k667a18e4();
r_76 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_72, t_73, t_74);
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_75: Arc<String>;
v_75 = __f0;
r_76 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_76;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_78 = t_65;
}
_ => {
__nm_trap();
}
}
}
t_65 = r_78;
t_67 = (t_67).wrapping_add(1u64);
}
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_81 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_80: Arc<String>;
v_80 = __f0;
r_81 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_80)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_81;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o4(mut v_82: Tstrata_types_CmpOp, mut v_83: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_84: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut r_289: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
{ let __nm_s = v_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
let mut t_85: Tstrata_types_Result_5281cd8e;
let mut r_110: Tstrata_types_Result_5281cd8e;
t_85 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_83, a1.clone());
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_86: Tstrata_types_Shape;
let mut t_87: Tstrata_types_Result_5281cd8e;
let mut r_108: Tstrata_types_Result_5281cd8e;
v_86 = __f0;
t_87 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_84, a1);
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_88: Tstrata_types_Shape;
let mut t_89: Tstrata_types_Shape;
let mut t_90: u8;
let mut t_91: u8;
let mut t_92: Tstrata_types_Shape;
let mut t_93: u8;
let mut t_94: u8;
let mut t_95: u8;
let mut t_96: u8;
let mut t_97: u8;
let mut t_98: u8;
let mut r_106: Tstrata_types_Result_5281cd8e;
v_88 = __f0;
t_89 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_90 = k_strata_types_Shape_eq_003b5d33_u(v_86.clone(), t_89);
t_91 = ((t_90) ^ (1u8));
t_92 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_93 = k_strata_types_Shape_eq_003b5d33_u(v_88.clone(), t_92);
t_94 = ((t_93) ^ (1u8));
t_95 = ((t_91) & (t_94));
t_96 = k_strata_types_Shape_eq_003b5d33_u(v_86.clone(), v_88.clone());
t_97 = ((t_96) ^ (1u8));
t_98 = ((t_95) & (t_97));
if (t_98) != 0 {
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
t_99 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf82d1de0();
t_100 = k_strata_kernel_debug_types_Shape_d236c0b5(v_86);
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd7319111();
t_103 = __nm_cat(t_101, &*{t_102});
t_104 = k_strata_kernel_debug_types_Shape_d236c0b5(v_88);
t_105 = __nm_cat(t_103, &*{t_104});
r_106 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_105)) };
} else {
r_106 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
r_108 = r_106;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_107: Arc<String>;
v_107 = __f0;
r_108 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_107)) };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_109: Arc<String>;
v_109 = __f0;
r_110 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
}
r_289 = r_110;
}
__nm_Tstrata_types_CmpOp::C1 => {
let mut t_111: Tstrata_types_Result_5281cd8e;
let mut r_136: Tstrata_types_Result_5281cd8e;
t_111 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_83, a1.clone());
{ let __nm_s = t_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_112: Tstrata_types_Shape;
let mut t_113: Tstrata_types_Result_5281cd8e;
let mut r_134: Tstrata_types_Result_5281cd8e;
v_112 = __f0;
t_113 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_84, a1);
{ let __nm_s = t_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_114: Tstrata_types_Shape;
let mut t_115: Tstrata_types_Shape;
let mut t_116: u8;
let mut t_117: u8;
let mut t_118: Tstrata_types_Shape;
let mut t_119: u8;
let mut t_120: u8;
let mut t_121: u8;
let mut t_122: u8;
let mut t_123: u8;
let mut t_124: u8;
let mut r_132: Tstrata_types_Result_5281cd8e;
v_114 = __f0;
t_115 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_116 = k_strata_types_Shape_eq_003b5d33_u(v_112.clone(), t_115);
t_117 = ((t_116) ^ (1u8));
t_118 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_119 = k_strata_types_Shape_eq_003b5d33_u(v_114.clone(), t_118);
t_120 = ((t_119) ^ (1u8));
t_121 = ((t_117) & (t_120));
t_122 = k_strata_types_Shape_eq_003b5d33_u(v_112.clone(), v_114.clone());
t_123 = ((t_122) ^ (1u8));
t_124 = ((t_121) & (t_123));
if (t_124) != 0 {
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
t_125 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf82d1de0();
t_126 = k_strata_kernel_debug_types_Shape_d236c0b5(v_112);
t_127 = __nm_cat(t_125, &*{t_126});
t_128 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd7319111();
t_129 = __nm_cat(t_127, &*{t_128});
t_130 = k_strata_kernel_debug_types_Shape_d236c0b5(v_114);
t_131 = __nm_cat(t_129, &*{t_130});
r_132 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_131)) };
} else {
r_132 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
r_134 = r_132;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_133: Arc<String>;
v_133 = __f0;
r_134 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_133)) };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_134;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_135: Arc<String>;
v_135 = __f0;
r_136 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_135)) };
}
_ => {
__nm_trap();
}
}
}
r_289 = r_136;
}
_ => {
let mut t_137: Tstrata_types_Result_5281cd8e;
let mut r_174: Tstrata_types_Result_5281cd8e;
t_137 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_83, a1.clone());
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_138: Tstrata_types_Shape;
let mut t_139: Tstrata_types_Result_5281cd8e;
let mut r_172: Tstrata_types_Result_5281cd8e;
v_138 = __f0;
t_139 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_84, a1);
{ let __nm_s = t_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_140: Tstrata_types_Shape;
let mut t_141: Tstrata_types_Shape;
let mut t_142: u8;
let mut t_143: u8;
let mut t_144: Tstrata_types_Shape;
let mut t_145: u8;
let mut t_146: u8;
let mut t_147: u8;
let mut t_148: u8;
let mut t_149: u8;
let mut t_150: u8;
let mut r_170: Tstrata_types_Result_5281cd8e;
v_140 = __f0;
t_141 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_142 = k_strata_types_Shape_eq_003b5d33_u(v_138.clone(), t_141);
t_143 = ((t_142) ^ (1u8));
t_144 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_145 = k_strata_types_Shape_eq_003b5d33_u(v_140.clone(), t_144);
t_146 = ((t_145) ^ (1u8));
t_147 = ((t_143) & (t_146));
t_148 = k_strata_types_Shape_eq_003b5d33_u(v_138.clone(), v_140.clone());
t_149 = ((t_148) ^ (1u8));
t_150 = ((t_147) & (t_149));
if (t_150) != 0 {
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
t_151 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf82d1de0();
t_152 = k_strata_kernel_debug_types_Shape_d236c0b5(v_138);
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd7319111();
t_155 = __nm_cat(t_153, &*{t_154});
t_156 = k_strata_kernel_debug_types_Shape_d236c0b5(v_140);
t_157 = __nm_cat(t_155, &*{t_156});
r_170 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_157)) };
} else {
let mut t_158: Arc<Vec<Tstrata_types_Shape>>;
let mut t_159: Arc<String>;
let mut t_160: Tstrata_types_Result_6525f067;
let mut r_169: Tstrata_types_Result_5281cd8e;
t_158 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090();
t_159 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2();
t_160 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_138, t_158, t_159);
{ let __nm_s = t_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_162: Arc<Vec<Tstrata_types_Shape>>;
let mut t_163: Arc<String>;
let mut t_164: Tstrata_types_Result_6525f067;
let mut r_167: Tstrata_types_Result_5281cd8e;
t_162 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090();
t_163 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2();
t_164 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_140, t_162, t_163);
{ let __nm_s = t_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_167 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_166: Arc<String>;
v_166 = __f0;
r_167 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_166)) };
}
_ => {
__nm_trap();
}
}
}
r_169 = r_167;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_168: Arc<String>;
v_168 = __f0;
r_169 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_168)) };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_169;
}
r_172 = r_170;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_171: Arc<String>;
v_171 = __f0;
r_172 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_171)) };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_172;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_173: Arc<String>;
v_173 = __f0;
r_174 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_173)) };
}
_ => {
__nm_trap();
}
}
}
r_289 = r_174;
}
}
}
r_644 = r_289;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o5(mut v_290: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_291: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_292: Tstrata_types_Result_5281cd8e;
let mut r_305: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_292 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_290, a1.clone());
{ let __nm_s = t_292;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut t_294: Tstrata_types_Result_5281cd8e;
let mut r_303: Tstrata_types_Result_5281cd8e;
t_294 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_291, a1);
{ let __nm_s = t_294;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_295: Tstrata_types_Shape;
let mut t_296: Arc<Vec<Tstrata_types_Shape>>;
let mut t_297: Arc<String>;
let mut t_298: Tstrata_types_Result_6525f067;
let mut r_301: Tstrata_types_Result_5281cd8e;
v_295 = __f0;
t_296 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794();
t_297 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3d19c2f0();
t_298 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_295, t_296, t_297);
{ let __nm_s = t_298;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_301 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_300: Arc<String>;
v_300 = __f0;
r_301 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_300)) };
}
_ => {
__nm_trap();
}
}
}
r_303 = r_301;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_302: Arc<String>;
v_302 = __f0;
r_303 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_302)) };
}
_ => {
__nm_trap();
}
}
}
r_305 = r_303;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_304: Arc<String>;
v_304 = __f0;
r_305 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_304)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_305;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o6(mut v_311: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_312: Tstrata_types_Result_5281cd8e;
let mut r_321: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_312 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_311, a1);
{ let __nm_s = t_312;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_313: Tstrata_types_Shape;
let mut t_314: Arc<Vec<Tstrata_types_Shape>>;
let mut t_315: Arc<String>;
let mut t_316: Tstrata_types_Result_6525f067;
let mut r_319: Tstrata_types_Result_5281cd8e;
v_313 = __f0;
t_314 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0();
t_315 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_ke6dc4202();
t_316 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_313, t_314, t_315);
{ let __nm_s = t_316;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_319 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_318: Arc<String>;
v_318 = __f0;
r_319 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_318)) };
}
_ => {
__nm_trap();
}
}
}
r_321 = r_319;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_320: Arc<String>;
v_320 = __f0;
r_321 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_320)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_321;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o7(mut v_322: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut t_323: Tstrata_types_Result_5281cd8e;
let mut r_332: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_323 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_322, a1);
{ let __nm_s = t_323;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_324: Tstrata_types_Shape;
let mut t_325: Arc<Vec<Tstrata_types_Shape>>;
let mut t_326: Arc<String>;
let mut t_327: Tstrata_types_Result_6525f067;
let mut r_330: Tstrata_types_Result_5281cd8e;
v_324 = __f0;
t_325 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_326 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k766a0935();
t_327 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_324, t_325, t_326);
{ let __nm_s = t_327;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_330 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_329: Arc<String>;
v_329 = __f0;
r_330 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_329)) };
}
_ => {
__nm_trap();
}
}
}
r_332 = r_330;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_331: Arc<String>;
v_331 = __f0;
r_332 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_331)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_332;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o8(mut v_333: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_334: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_335: Tstrata_types_Result_5281cd8e;
let mut r_357: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_335 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_333, a1.clone());
{ let __nm_s = t_335;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_336: Tstrata_types_Shape;
let mut t_337: Tstrata_types_Result_5281cd8e;
let mut r_355: Tstrata_types_Result_5281cd8e;
v_336 = __f0;
t_337 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_334, a1);
{ let __nm_s = t_337;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_338: Tstrata_types_Shape;
let mut t_339: Arc<Vec<Tstrata_types_Shape>>;
let mut t_340: Arc<String>;
let mut t_341: Tstrata_types_Result_6525f067;
let mut r_353: Tstrata_types_Result_5281cd8e;
v_338 = __f0;
t_339 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0();
t_340 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3f18d05a();
t_341 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_336.clone(), t_339, t_340);
{ let __nm_s = t_341;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_343: Tstrata_types_Shape;
let mut t_344: u8;
let mut r_351: Tstrata_types_Result_5281cd8e;
t_343 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k781c8fe7();
t_344 = k_strata_types_Shape_eq_003b5d33_u(v_336, t_343);
if (t_344) != 0 {
let mut t_345: Arc<Vec<Tstrata_types_Shape>>;
let mut t_346: Arc<String>;
let mut t_347: Tstrata_types_Result_6525f067;
let mut r_350: Tstrata_types_Result_5281cd8e;
t_345 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_346 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3f18d05a();
t_347 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_338, t_345, t_346);
{ let __nm_s = t_347;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_350 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_349: Arc<String>;
v_349 = __f0;
r_350 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_349)) };
}
_ => {
__nm_trap();
}
}
}
r_351 = r_350;
} else {
r_351 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
r_353 = r_351;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_352: Arc<String>;
v_352 = __f0;
r_353 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_352)) };
}
_ => {
__nm_trap();
}
}
}
r_355 = r_353;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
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
r_644 = r_357;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_o9(mut v_358: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv, mut v_359: Tstrata_types_Expr) -> Tstrata_types_Result_5281cd8e {
let mut t_360: Tstrata_types_Result_5281cd8e;
let mut r_379: Tstrata_types_Result_5281cd8e;
let mut r_644: Tstrata_types_Result_5281cd8e;
t_360 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_358, a1.clone());
{ let __nm_s = t_360;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_361: Tstrata_types_Shape;
let mut t_362: Arc<Vec<Tstrata_types_Shape>>;
let mut t_363: Arc<String>;
let mut t_364: Tstrata_types_Result_6525f067;
let mut r_377: Tstrata_types_Result_5281cd8e;
v_361 = __f0;
t_362 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_363 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k64085c69();
t_364 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_361, t_362, t_363);
{ let __nm_s = t_364;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_366: Tstrata_types_Result_5281cd8e;
let mut r_375: Tstrata_types_Result_5281cd8e;
t_366 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_359, a1);
{ let __nm_s = t_366;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_367: Tstrata_types_Shape;
let mut t_368: Arc<Vec<Tstrata_types_Shape>>;
let mut t_369: Arc<String>;
let mut t_370: Tstrata_types_Result_6525f067;
let mut r_373: Tstrata_types_Result_5281cd8e;
v_367 = __f0;
t_368 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_369 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k64085c69();
t_370 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_367, t_368, t_369);
{ let __nm_s = t_370;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_373 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_372: Arc<String>;
v_372 = __f0;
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
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_376: Arc<String>;
v_376 = __f0;
r_377 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_376)) };
}
_ => {
__nm_trap();
}
}
}
r_379 = r_377;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_378: Arc<String>;
v_378 = __f0;
r_379 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_378)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_379;
return r_644;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(mut a0: Tstrata_types_Scope, mut a1: Arc<String>) -> Tstd_Option_4876a7a4 {
let mut r_45: Tstd_Option_4876a7a4;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
_ => {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_14: Tstd_Option_4876a7a4;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k600eee10();
t_1 = __nm_seq(&*{a1.clone()}, &*{t_0});
if (t_1) != 0 {
r_14 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e();
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_13: Tstd_Option_4876a7a4;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2422463b();
t_3 = __nm_seq(&*{a1.clone()}, &*{t_2});
if (t_3) != 0 {
r_13 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece();
} else {
let mut t_4: Arc<String>;
let mut t_5: u8;
let mut r_12: Tstd_Option_4876a7a4;
t_4 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_kbea6c56e();
t_5 = __nm_seq(&*{a1.clone()}, &*{t_4});
if (t_5) != 0 {
r_12 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d();
} else {
let mut t_6: Arc<String>;
let mut t_7: u8;
let mut r_11: Tstd_Option_4876a7a4;
t_6 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k0e919b2a();
t_7 = __nm_seq(&*{a1.clone()}, &*{t_6});
if (t_7) != 0 {
r_11 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504();
} else {
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut r_10: Tstd_Option_4876a7a4;
t_8 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_ke57e9df9();
t_9 = __nm_seq(&*{a1}, &*{t_8});
if (t_9) != 0 {
r_10 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504();
} else {
r_10 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k1b2d307c();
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
}
}
return r_45;
}

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k0e919b2a__nm_init() -> Arc<String> {
return Arc::new(String::from("$created_at"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k0e919b2a() -> Arc<String> { __nm_konst(7231495152273386056u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k0e919b2a", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k0e919b2a__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k1b2d307c__nm_init() -> Tstd_Option_4876a7a4 {
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C0) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k1b2d307c() -> Tstd_Option_4876a7a4 { __nm_konst(176985683067864922u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k1b2d307c", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k1b2d307c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2422463b__nm_init() -> Arc<String> {
return Arc::new(String::from("$version"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2422463b() -> Arc<String> { __nm_konst(17744716608570507067u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2422463b", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2422463b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape;
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e() -> Tstd_Option_4876a7a4 { __nm_konst(14466200821005713869u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape;
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece() -> Tstd_Option_4876a7a4 { __nm_konst(577919069059397198u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k600eee10__nm_init() -> Arc<String> {
return Arc::new(String::from("$id"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k600eee10() -> Arc<String> { __nm_konst(13096644525641969665u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k600eee10", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k600eee10__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape;
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504() -> Tstd_Option_4876a7a4 { __nm_konst(8666276583706093735u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape;
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d() -> Tstd_Option_4876a7a4 { __nm_konst(1779525394721145757u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_kbea6c56e__nm_init() -> Arc<String> {
return Arc::new(String::from("$created_by"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_kbea6c56e() -> Arc<String> { __nm_konst(6615590045073878634u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_kbea6c56e", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_kbea6c56e__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_ke57e9df9__nm_init() -> Arc<String> {
return Arc::new(String::from("$updated_at"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_ke57e9df9() -> Arc<String> { __nm_konst(1412649061652218188u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_ke57e9df9", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_ke57e9df9__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u(mut a0: Arc<Vec<u32>>, mut a1: Big, mut a2: Big, mut a3: Arc<String>) -> Tstrata_types_Result_30827ff8 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2");
let mut t_0: u8;
let mut r_60: Tstrata_types_Result_30827ff8;
t_0 = __nm_blt(a2.clone(), a1.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut x_2: u32;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_59: Tstrata_types_Result_30827ff8;
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_1, a2.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_2 = a0[__nm_ix(((__nm_btos(a2.clone())) as u64))].clone();
t_3 = k_std_char_code_b1b749bb(x_2);
t_4 = Big::S(39i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
let mut t_6: Tstd_Tuple2_95bd9b77;
t_6 = Tstd_Tuple2_95bd9b77 { f_0: a2, f_1: a3 };
r_59 = Tstrata_types_Result_30827ff8 { v: Arc::new(__nm_Tstrata_types_Result_30827ff8::C0(t_6)) };
} else {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_58: Tstrata_types_Result_30827ff8;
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
let mut r_50: Tstrata_types_Result_30827ff8;
t_10 = Big::S(1i64);
t_11 = __nm_badd(a2.clone(), t_10);
t_12 = __nm_ble(a1.clone(), t_11);
if (t_12) != 0 {
r_50 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b();
} else {
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: Big;
let mut x_16: u32;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u8;
let mut r_49: Tstrata_types_Result_30827ff8;
t_13 = Big::S(1i64);
t_14 = __nm_badd(a2.clone(), t_13);
t_15 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (__nm_ble(t_15, t_14.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &*{Arc::new(String::from("array: out of bounds"))});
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
let mut r_48: Tstrata_types_Result_30827ff8;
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
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
t_43 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kec5e5618();
t_44 = k_strata_kernel_debug_char_094ea685(x_16);
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k63ec16b9();
t_47 = __nm_cat(t_45, &*{t_46});
r_48 = Tstrata_types_Result_30827ff8 { v: Arc::new(__nm_Tstrata_types_Result_30827ff8::C1(t_47)) };
}
r_49 = r_48;
}
r_50 = r_49;
}
r_58 = r_50;
} else {
let mut t_51: Big;
let mut t_52: Big;
let mut t_53: Arc<Vec<Big>>;
let mut t_54: Big;
let mut t_55: Arc<Vec<Big>>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
t_51 = Big::S(1i64);
t_52 = __nm_badd(a2, t_51);
t_53 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012();
t_54 = k_std_char_code_b1b749bb(x_2);
t_55 = { let mut __t = t_53; let __v = t_54; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &mut __t, __v); __t };
t_56 = k_std_unicode_encode_7dd1ca56(t_55);
t_57 = __nm_cat(a3, &*{t_56});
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
r_60 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k58d031dd();
}
return r_60;
}
}

fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k58d031dd__nm_init() -> Tstrata_types_Result_30827ff8 {
return Tstrata_types_Result_30827ff8 { v: Arc::new(__nm_Tstrata_types_Result_30827ff8::C1(Arc::new(String::from("unterminated string")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k58d031dd() -> Tstrata_types_Result_30827ff8 { __nm_konst(10504827635039706370u64, "k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k58d031dd", k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k58d031dd__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k63ec16b9__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k63ec16b9() -> Arc<String> { __nm_konst(17558781234477526485u64, "k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k63ec16b9", k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k63ec16b9__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012() -> Arc<Vec<Big>> { __nm_konst(10082975738457643227u64, "k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012", k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k6b61d012__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b__nm_init() -> Tstrata_types_Result_30827ff8 {
return Tstrata_types_Result_30827ff8 { v: Arc::new(__nm_Tstrata_types_Result_30827ff8::C1(Arc::new(String::from("bad escape: None")))) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b() -> Tstrata_types_Result_30827ff8 { __nm_konst(15849419293875601184u64, "k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b", k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kbebb6e9c__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(10i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kbebb6e9c() -> Arc<Vec<Big>> { __nm_konst(10745936111572716158u64, "k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kbebb6e9c", k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kbebb6e9c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kec5e5618__nm_init() -> Arc<String> {
return Arc::new(String::from("bad escape: Some("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kec5e5618() -> Arc<String> { __nm_konst(7626818016396431213u64, "k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kec5e5618", k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_kec5e5618__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut r_6: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k014509c7();
}
__nm_Tstrata_types_Value::C1(__f0) => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k72a363d6();
}
__nm_Tstrata_types_Value::C2(__f0) => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k01b68498();
}
__nm_Tstrata_types_Value::C3(__f0) => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_kcc187679();
}
__nm_Tstrata_types_Value::C4(__f0) => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k19e92528();
}
__nm_Tstrata_types_Value::C5(__f0) => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k38e250d1();
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k4422e1c0();
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k014509c7__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k014509c7() -> Arc<String> { __nm_konst(4843922032023405049u64, "k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k014509c7", k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k014509c7__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k01b68498__nm_init() -> Arc<String> {
return Arc::new(String::from("int"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k01b68498() -> Arc<String> { __nm_konst(12832223438613769091u64, "k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k01b68498", k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k01b68498__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k19e92528__nm_init() -> Arc<String> {
return Arc::new(String::from("timestamp"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k19e92528() -> Arc<String> { __nm_konst(2855149653218738508u64, "k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k19e92528", k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k19e92528__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k38e250d1__nm_init() -> Arc<String> {
return Arc::new(String::from("reference"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k38e250d1() -> Arc<String> { __nm_konst(15782345755219771531u64, "k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k38e250d1", k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k38e250d1__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k4422e1c0__nm_init() -> Arc<String> {
return Arc::new(String::from("list"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k4422e1c0() -> Arc<String> { __nm_konst(1250836799809733323u64, "k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k4422e1c0", k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k4422e1c0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k72a363d6__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k72a363d6() -> Arc<String> { __nm_konst(18174156855922246366u64, "k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k72a363d6", k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k72a363d6__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_kcc187679__nm_init() -> Arc<String> {
return Arc::new(String::from("string"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_kcc187679() -> Arc<String> { __nm_konst(1198359444267650191u64, "k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_kcc187679", k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_kcc187679__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_5/loop0");
let mut t_0: Arc<String>;
let mut t_1: Tstd_Tuple2_ba8de39a;
let mut r_10: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u_k5a028126();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a1, t_0);
if (t_1.f_0) != 0 {
let mut t_2: Tstd_Tuple2_47d36745;
let mut r_8: Tstd_Tuple2_47d36745;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(t_1.f_1);
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_ArithOp;
let mut t_5: Tstrata_types_Expr;
let mut tcp_a0: Tstrata_types_Expr;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser;
v_3 = __f0;
t_4 = k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u_k31763e21();
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(t_4, a0, v_3)) };
tcp_a0 = t_5;
tcp_a1 = t_2.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_6: Arc<String>;
let mut t_7: Tstrata_types_Result_51e0da99;
v_6 = __f0;
t_7 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_6)) };
r_8 = Tstd_Tuple2_47d36745 { f_0: t_7, f_1: t_2.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_10 = r_8;
} else {
let mut t_9: Tstrata_types_Result_51e0da99;
t_9 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a0)) };
r_10 = Tstd_Tuple2_47d36745 { f_0: t_9, f_1: t_1.f_1 };
}
return r_10;
}
}

fn k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u_k31763e21__nm_init() -> Tstrata_types_ArithOp {
return Tstrata_types_ArithOp { v: Arc::new(__nm_Tstrata_types_ArithOp::C2) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u_k31763e21() -> Tstrata_types_ArithOp { __nm_konst(7693169338233531816u64, "k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u_k31763e21", k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u_k31763e21__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u_k5a028126__nm_init() -> Arc<String> {
return Arc::new(String::from("*"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u_k5a028126() -> Arc<String> { __nm_konst(159371096790809522u64, "k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u_k5a028126", k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u_k5a028126__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_47d36745;
let mut r_81: Tstd_Tuple2_47d36745;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(a0);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_1: Tstrata_types_Expr;
let mut t_2: Arc<String>;
let mut t_3: Tstd_Tuple2_ba8de39a;
let mut r_78: Tstd_Tuple2_47d36745;
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k514c69ef();
t_3 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_0.f_1, t_2);
if (t_3.f_0) != 0 {
let mut t_4: Tstd_Tuple2_47d36745;
let mut r_11: Tstd_Tuple2_47d36745;
t_4 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_3.f_1);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_5: Tstrata_types_Expr;
let mut t_6: Tstrata_types_CmpOp;
let mut t_7: Tstrata_types_Expr;
let mut t_8: Tstrata_types_Result_51e0da99;
v_5 = __f0;
t_6 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kba5ebee6();
t_7 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_6, v_1, v_5)) };
t_8 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_7)) };
r_11 = Tstd_Tuple2_47d36745 { f_0: t_8, f_1: t_4.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Tstrata_types_Result_51e0da99;
v_9 = __f0;
t_10 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_9)) };
r_11 = Tstd_Tuple2_47d36745 { f_0: t_10, f_1: t_4.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_11;
} else {
let mut t_12: Arc<String>;
let mut t_13: Tstd_Tuple2_ba8de39a;
let mut r_77: Tstd_Tuple2_47d36745;
t_12 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k826d7825();
t_13 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_3.f_1, t_12);
if (t_13.f_0) != 0 {
let mut t_14: Tstd_Tuple2_47d36745;
let mut r_21: Tstd_Tuple2_47d36745;
t_14 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_13.f_1);
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_15: Tstrata_types_Expr;
let mut t_16: Tstrata_types_CmpOp;
let mut t_17: Tstrata_types_Expr;
let mut t_18: Tstrata_types_Result_51e0da99;
v_15 = __f0;
t_16 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k618fe459();
t_17 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_16, v_1, v_15)) };
t_18 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_17)) };
r_21 = Tstd_Tuple2_47d36745 { f_0: t_18, f_1: t_14.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_19: Arc<String>;
let mut t_20: Tstrata_types_Result_51e0da99;
v_19 = __f0;
t_20 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_19)) };
r_21 = Tstd_Tuple2_47d36745 { f_0: t_20, f_1: t_14.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_21;
} else {
let mut t_22: Arc<String>;
let mut t_23: Tstd_Tuple2_ba8de39a;
let mut r_76: Tstd_Tuple2_47d36745;
t_22 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kf81f71e0();
t_23 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_13.f_1, t_22);
if (t_23.f_0) != 0 {
let mut t_24: Tstd_Tuple2_47d36745;
let mut r_31: Tstd_Tuple2_47d36745;
t_24 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_23.f_1);
{ let __nm_s = t_24.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_25: Tstrata_types_Expr;
let mut t_26: Tstrata_types_CmpOp;
let mut t_27: Tstrata_types_Expr;
let mut t_28: Tstrata_types_Result_51e0da99;
v_25 = __f0;
t_26 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k51483dc1();
t_27 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_26, v_1, v_25)) };
t_28 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_27)) };
r_31 = Tstd_Tuple2_47d36745 { f_0: t_28, f_1: t_24.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_29: Arc<String>;
let mut t_30: Tstrata_types_Result_51e0da99;
v_29 = __f0;
t_30 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_29)) };
r_31 = Tstd_Tuple2_47d36745 { f_0: t_30, f_1: t_24.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_76 = r_31;
} else {
let mut t_32: Arc<String>;
let mut t_33: Tstd_Tuple2_ba8de39a;
let mut r_75: Tstd_Tuple2_47d36745;
t_32 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k1961900e();
t_33 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_23.f_1, t_32);
if (t_33.f_0) != 0 {
let mut t_34: Tstd_Tuple2_47d36745;
let mut r_41: Tstd_Tuple2_47d36745;
t_34 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_33.f_1);
{ let __nm_s = t_34.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_35: Tstrata_types_Expr;
let mut t_36: Tstrata_types_CmpOp;
let mut t_37: Tstrata_types_Expr;
let mut t_38: Tstrata_types_Result_51e0da99;
v_35 = __f0;
t_36 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k27fa976a();
t_37 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_36, v_1, v_35)) };
t_38 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_37)) };
r_41 = Tstd_Tuple2_47d36745 { f_0: t_38, f_1: t_34.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_39: Arc<String>;
let mut t_40: Tstrata_types_Result_51e0da99;
v_39 = __f0;
t_40 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_39)) };
r_41 = Tstd_Tuple2_47d36745 { f_0: t_40, f_1: t_34.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_41;
} else {
let mut t_42: Arc<String>;
let mut t_43: Tstd_Tuple2_ba8de39a;
let mut r_74: Tstd_Tuple2_47d36745;
t_42 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k9d981d82();
t_43 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_33.f_1, t_42);
if (t_43.f_0) != 0 {
let mut t_44: Tstd_Tuple2_47d36745;
let mut r_51: Tstd_Tuple2_47d36745;
t_44 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_43.f_1);
{ let __nm_s = t_44.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_45: Tstrata_types_Expr;
let mut t_46: Tstrata_types_CmpOp;
let mut t_47: Tstrata_types_Expr;
let mut t_48: Tstrata_types_Result_51e0da99;
v_45 = __f0;
t_46 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kb694cbd3();
t_47 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_46, v_1, v_45)) };
t_48 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_47)) };
r_51 = Tstd_Tuple2_47d36745 { f_0: t_48, f_1: t_44.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_49: Arc<String>;
let mut t_50: Tstrata_types_Result_51e0da99;
v_49 = __f0;
t_50 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_49)) };
r_51 = Tstd_Tuple2_47d36745 { f_0: t_50, f_1: t_44.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_51;
} else {
let mut t_52: Arc<String>;
let mut t_53: Tstd_Tuple2_ba8de39a;
let mut r_73: Tstd_Tuple2_47d36745;
t_52 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k14b4c01e();
t_53 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_43.f_1, t_52);
if (t_53.f_0) != 0 {
let mut t_54: Tstd_Tuple2_47d36745;
let mut r_61: Tstd_Tuple2_47d36745;
t_54 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_53.f_1);
{ let __nm_s = t_54.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_55: Tstrata_types_Expr;
let mut t_56: Tstrata_types_CmpOp;
let mut t_57: Tstrata_types_Expr;
let mut t_58: Tstrata_types_Result_51e0da99;
v_55 = __f0;
t_56 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k56b673c5();
t_57 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_56, v_1, v_55)) };
t_58 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_57)) };
r_61 = Tstd_Tuple2_47d36745 { f_0: t_58, f_1: t_54.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_59: Arc<String>;
let mut t_60: Tstrata_types_Result_51e0da99;
v_59 = __f0;
t_60 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_59)) };
r_61 = Tstd_Tuple2_47d36745 { f_0: t_60, f_1: t_54.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_61;
} else {
let mut t_62: Arc<String>;
let mut t_63: Tstd_Tuple2_ba8de39a;
let mut r_72: Tstd_Tuple2_47d36745;
t_62 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k6288bee0();
t_63 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(t_53.f_1, t_62);
if (t_63.f_0) != 0 {
let mut t_64: Tstd_Tuple2_47d36745;
let mut r_70: Tstd_Tuple2_47d36745;
t_64 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_63.f_1);
{ let __nm_s = t_64.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_65: Tstrata_types_Expr;
let mut t_66: Tstrata_types_Expr;
let mut t_67: Tstrata_types_Result_51e0da99;
v_65 = __f0;
t_66 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_1, v_65)) };
t_67 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_66)) };
r_70 = Tstd_Tuple2_47d36745 { f_0: t_67, f_1: t_64.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_68: Arc<String>;
let mut t_69: Tstrata_types_Result_51e0da99;
v_68 = __f0;
t_69 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_68)) };
r_70 = Tstd_Tuple2_47d36745 { f_0: t_69, f_1: t_64.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_70;
} else {
let mut t_71: Tstrata_types_Result_51e0da99;
t_71 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_1)) };
r_72 = Tstd_Tuple2_47d36745 { f_0: t_71, f_1: t_63.f_1 };
}
r_73 = r_72;
}
r_74 = r_73;
}
r_75 = r_74;
}
r_76 = r_75;
}
r_77 = r_76;
}
r_78 = r_77;
}
r_81 = r_78;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_79: Arc<String>;
let mut t_80: Tstrata_types_Result_51e0da99;
v_79 = __f0;
t_80 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_79)) };
r_81 = Tstd_Tuple2_47d36745 { f_0: t_80, f_1: t_0.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_81;
}

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k14b4c01e__nm_init() -> Arc<String> {
return Arc::new(String::from(">="));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k14b4c01e() -> Arc<String> { __nm_konst(16691557555270448907u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k14b4c01e", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k14b4c01e__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k1961900e__nm_init() -> Arc<String> {
return Arc::new(String::from("<="));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k1961900e() -> Arc<String> { __nm_konst(8690552987443772068u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k1961900e", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k1961900e__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k27fa976a__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C3) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k27fa976a() -> Tstrata_types_CmpOp { __nm_konst(4724019961049521438u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k27fa976a", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k27fa976a__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k51483dc1__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C2) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k51483dc1() -> Tstrata_types_CmpOp { __nm_konst(8278318836821088602u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k51483dc1", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k51483dc1__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k514c69ef__nm_init() -> Arc<String> {
return Arc::new(String::from("=="));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k514c69ef() -> Arc<String> { __nm_konst(18414870050088731599u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k514c69ef", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k514c69ef__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k56b673c5__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k56b673c5() -> Tstrata_types_CmpOp { __nm_konst(7129880637216309580u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k56b673c5", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k56b673c5__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k618fe459__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k618fe459() -> Tstrata_types_CmpOp { __nm_konst(5279033973862607264u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k618fe459", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k618fe459__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k6288bee0__nm_init() -> Arc<String> {
return Arc::new(String::from("in"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k6288bee0() -> Arc<String> { __nm_konst(1614217154685971594u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k6288bee0", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k6288bee0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k826d7825__nm_init() -> Arc<String> {
return Arc::new(String::from("!="));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k826d7825() -> Arc<String> { __nm_konst(8977206290358171484u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k826d7825", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k826d7825__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k9d981d82__nm_init() -> Arc<String> {
return Arc::new(String::from(">"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k9d981d82() -> Arc<String> { __nm_konst(13265761687727149887u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k9d981d82", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k9d981d82__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kb694cbd3__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kb694cbd3() -> Tstrata_types_CmpOp { __nm_konst(10464369850016491557u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kb694cbd3", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kb694cbd3__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kba5ebee6__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kba5ebee6() -> Tstrata_types_CmpOp { __nm_konst(2297494134166667621u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kba5ebee6", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kba5ebee6__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kf81f71e0__nm_init() -> Arc<String> {
return Arc::new(String::from("<"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kf81f71e0() -> Arc<String> { __nm_konst(7702831322796675947u64, "k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kf81f71e0", k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kf81f71e0__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value, mut a2: Arc<dyn Fn(Tstd_Ordering) -> u8>) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Result_f9bc265d;
let mut r_94: Tstrata_types_Result_862bda5f;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_1: u8;
let mut r_92: Tstrata_types_Result_862bda5f;
v_1 = __f0;
if (v_1) != 0 {
let mut r_91: Tstrata_types_Result_862bda5f;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_7: i64;
let mut r_32: Tstrata_types_Result_862bda5f;
v_7 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_13: i64;
let mut t_14: u8;
let mut r_17: Tstd_Ordering;
let mut t_18: u8;
let mut t_19: Tstrata_types_Value;
v_13 = __f0;
t_14 = (((v_7) < (v_13)) as u8);
if (t_14) != 0 {
r_17 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k91463efe();
} else {
let mut t_15: u8;
let mut r_16: Tstd_Ordering;
t_15 = (((v_7) == (v_13)) as u8);
if (t_15) != 0 {
r_16 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kef3a71a9();
} else {
r_16 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kdb0d8c50();
}
r_17 = r_16;
}
t_18 = (&*(a2))(r_17);
t_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_18)) };
r_32 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_19)) };
}
_ => {
let mut t_8: Arc<String>;
let mut t_9: Tstrata_types_EvalError;
t_8 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_9 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_8, a0);
r_32 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_9)) };
}
}
}
r_91 = r_32;
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_33: Arc<String>;
let mut r_58: Tstrata_types_Result_862bda5f;
v_33 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_42: Arc<String>;
let mut t_43: u8;
let mut r_46: Tstd_Ordering;
let mut t_47: u8;
let mut t_48: Tstrata_types_Value;
v_42 = __f0;
t_43 = __nm_slt(&*{v_33.clone()}, &*{v_42.clone()});
if (t_43) != 0 {
r_46 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k91463efe();
} else {
let mut t_44: u8;
let mut r_45: Tstd_Ordering;
t_44 = __nm_seq(&*{v_33}, &*{v_42});
if (t_44) != 0 {
r_45 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kef3a71a9();
} else {
r_45 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kdb0d8c50();
}
r_46 = r_45;
}
t_47 = (&*(a2))(r_46);
t_48 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_47)) };
r_58 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_48)) };
}
_ => {
let mut t_34: Arc<String>;
let mut t_35: Tstrata_types_EvalError;
t_34 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_35 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_34, a0);
r_58 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_35)) };
}
}
}
r_91 = r_58;
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_59: i64;
let mut r_84: Tstrata_types_Result_862bda5f;
v_59 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_71: i64;
let mut t_72: u8;
let mut r_75: Tstd_Ordering;
let mut t_76: u8;
let mut t_77: Tstrata_types_Value;
v_71 = __f0;
t_72 = (((v_59) < (v_71)) as u8);
if (t_72) != 0 {
r_75 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k91463efe();
} else {
let mut t_73: u8;
let mut r_74: Tstd_Ordering;
t_73 = (((v_59) == (v_71)) as u8);
if (t_73) != 0 {
r_74 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kef3a71a9();
} else {
r_74 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kdb0d8c50();
}
r_75 = r_74;
}
t_76 = (&*(a2))(r_75);
t_77 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_76)) };
r_84 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_77)) };
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Tstrata_types_EvalError;
t_60 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_61 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_60, a0);
r_84 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_61)) };
}
}
}
r_91 = r_84;
}
_ => {
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_EvalError;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_3 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_2, a0);
r_91 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_3)) };
}
}
}
r_92 = r_91;
} else {
r_92 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7();
}
r_94 = r_92;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_93: Tstrata_types_EvalError;
v_93 = __f0;
r_94 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
return r_94;
}

fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7() -> Tstrata_types_Result_862bda5f { __nm_konst(6065424078763768126u64, "k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7", k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k91463efe__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k91463efe() -> Tstd_Ordering { __nm_konst(18199143923095870806u64, "k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k91463efe", k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k91463efe__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347__nm_init() -> Arc<String> {
return Arc::new(String::from("ordering"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347() -> Arc<String> { __nm_konst(9661645535457743692u64, "k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347", k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kdb0d8c50__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kdb0d8c50() -> Tstd_Ordering { __nm_konst(13922848851084228634u64, "k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kdb0d8c50", k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kdb0d8c50__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kef3a71a9__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kef3a71a9() -> Tstd_Ordering { __nm_konst(17616368281805982112u64, "k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kef3a71a9", k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_kef3a71a9__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc8bafc(mut a0: u8) -> Big {
return Big::S(4096i64);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f44d439f(mut a0: u32) -> u8 {
return k_std_char_is_emoji_modifier_680df2aa(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(mut a0: Tstrata_types_Value, mut a1: Arc<String>) -> Arc<String> {
let mut r_63: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k0e070ce1();
r_63 = __nm_cat(a1, &*{t_0});
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_1: u8;
let mut r_2: Arc<String>;
v_1 = __f0;
if (v_1) != 0 {
r_2 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k8cfb124b();
} else {
r_2 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kd8781062();
}
r_63 = __nm_cat(a1, &*{r_2});
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_3: i64;
let mut t_4: Big;
let mut t_5: Arc<String>;
v_3 = __f0;
t_4 = __nm_bofs(((v_3) as i128));
t_5 = __nm_bdec(t_4);
r_63 = __nm_cat(a1, &*{t_5});
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<Vec<u32>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_13: u64;
let mut t_14: u64;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
v_6 = __f0;
t_7 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kdd0dc0f5();
t_8 = __nm_cat(a1, &*{t_7});
t_9 = k_std_str_chars_34ebed42(v_6);
t_10 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k46085c28();
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.write_value");
let mut t_12: u32;
let mut x_16: Big;
let mut t_17: Big;
let mut t_18: u8;
let mut r_28: Arc<String>;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
x_16 = k_std_char_code_b1b749bb(t_12);
t_17 = Big::S(39i64);
t_18 = __nm_beq(x_16.clone(), t_17);
if (t_18) != 0 {
r_28 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5f9a2f0c();
} else {
let mut t_19: Big;
let mut t_20: u8;
let mut r_27: Arc<String>;
t_19 = Big::S(92i64);
t_20 = __nm_beq(x_16.clone(), t_19);
if (t_20) != 0 {
r_27 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k6748a193();
} else {
let mut t_21: Big;
let mut t_22: u8;
let mut r_26: Arc<String>;
t_21 = Big::S(10i64);
t_22 = __nm_beq(x_16, t_21);
if (t_22) != 0 {
r_26 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k2eab5cb7();
} else {
let mut t_23: Arc<Vec<Big>>;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
t_23 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09();
t_24 = k_std_char_code_b1b749bb(t_12);
t_25 = { let mut __t = t_23; let __v = t_24; __nm_push("strata.kernel.model_core.tenant_rule_language.write_value", &mut __t, __v); __t };
r_26 = k_std_unicode_encode_7dd1ca56(t_25);
}
r_27 = r_26;
}
r_28 = r_27;
}
t_11 = __nm_cat(t_11, &*{r_28});
t_13 = (t_13).wrapping_add(1u64);
}
t_29 = __nm_cat(t_8, &*{t_11});
t_30 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kdd0dc0f5();
r_63 = __nm_cat(t_29, &*{t_30});
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_31: i64;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Big;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
v_31 = __f0;
t_32 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kd5803031();
t_33 = __nm_cat(a1, &*{t_32});
t_34 = __nm_bofs(((v_31) as i128));
t_35 = __nm_bdec(t_34);
t_36 = __nm_cat(t_33, &*{t_35});
t_37 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_ked8d5162();
r_63 = __nm_cat(t_36, &*{t_37});
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_38: Tstrata_types_RecordId;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Big;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
v_38 = __f0;
t_39 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k606444f2();
t_40 = __nm_cat(a1, &*{t_39});
t_41 = __nm_bofu(((v_38.f_0) as u128));
t_42 = __nm_bdec(t_41);
t_43 = __nm_cat(t_40, &*{t_42});
t_44 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_ked8d5162();
r_63 = __nm_cat(t_43, &*{t_44});
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_45: Arc<Vec<Tstrata_types_Value>>;
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Arc<Vec<Big>>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_53: u64;
let mut t_54: u64;
let mut t_62: Arc<String>;
v_45 = __f0;
t_46 = Big::S(0i64);
t_47 = __nm_bofu((((v_45.len() as u64)) as u128));
t_48 = k_std_array_range_b5e8a0dd_u(t_46, t_47);
t_49 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k2f3ac3a7();
t_50 = __nm_cat(a1, &*{t_49});
t_51 = t_50;
t_53 = 0u64;
t_54 = (t_48.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.write_value");
let mut t_52: Big;
let mut t_56: Big;
let mut t_57: Tstrata_types_Value;
let mut t_58: Big;
let mut t_59: u8;
let mut r_60: Arc<String>;
let mut t_61: Arc<String>;
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = t_48[__nm_ix(t_53)].clone();
t_56 = __nm_bofu((((v_45.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (__nm_ble(t_56, t_52.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.write_value", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_57 = v_45[__nm_ix(((__nm_btos(t_52.clone())) as u64))].clone();
t_58 = Big::S(0i64);
t_59 = __nm_beq(t_52, t_58);
if (t_59) != 0 {
r_60 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k46085c28();
} else {
r_60 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5e30669f();
}
t_61 = __nm_cat(t_51, &*{r_60});
t_51 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(t_57, t_61);
t_53 = (t_53).wrapping_add(1u64);
}
t_62 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kaaebd362();
r_63 = __nm_cat(t_51, &*{t_62});
}
_ => {
__nm_trap();
}
}
}
return r_63;
}

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k0e070ce1__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k0e070ce1() -> Arc<String> { __nm_konst(1292614592965457674u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k0e070ce1", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k0e070ce1__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k2eab5cb7__nm_init() -> Arc<String> {
return Arc::new(String::from("\\n"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k2eab5cb7() -> Arc<String> { __nm_konst(4480447087998955242u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k2eab5cb7", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k2eab5cb7__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k2f3ac3a7__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k2f3ac3a7() -> Arc<String> { __nm_konst(5933432684047168307u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k2f3ac3a7", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k2f3ac3a7__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k46085c28__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k46085c28() -> Arc<String> { __nm_konst(4685538806918111035u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k46085c28", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k46085c28__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09() -> Arc<Vec<Big>> { __nm_konst(16847833646828848802u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5e30669f__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5e30669f() -> Arc<String> { __nm_konst(17246153372293860251u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5e30669f", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5e30669f__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5f9a2f0c__nm_init() -> Arc<String> {
return Arc::new(String::from("\\'"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5f9a2f0c() -> Arc<String> { __nm_konst(16262753613242140611u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5f9a2f0c", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5f9a2f0c__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k606444f2__nm_init() -> Arc<String> {
return Arc::new(String::from("ref("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k606444f2() -> Arc<String> { __nm_konst(7735596931026848409u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k606444f2", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k606444f2__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k6748a193__nm_init() -> Arc<String> {
return Arc::new(String::from("\\\\"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k6748a193() -> Arc<String> { __nm_konst(3891968246046812311u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k6748a193", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k6748a193__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k8cfb124b__nm_init() -> Arc<String> {
return Arc::new(String::from("true"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k8cfb124b() -> Arc<String> { __nm_konst(12703220435451029746u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k8cfb124b", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k8cfb124b__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kaaebd362__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kaaebd362() -> Arc<String> { __nm_konst(6394611153181467966u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kaaebd362", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kaaebd362__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kd5803031__nm_init() -> Arc<String> {
return Arc::new(String::from("time("));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kd5803031() -> Arc<String> { __nm_konst(229395244401059558u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kd5803031", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kd5803031__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kd8781062__nm_init() -> Arc<String> {
return Arc::new(String::from("false"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kd8781062() -> Arc<String> { __nm_konst(4183376702456114180u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kd8781062", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kd8781062__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kdd0dc0f5__nm_init() -> Arc<String> {
return Arc::new(String::from("'"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kdd0dc0f5() -> Arc<String> { __nm_konst(16085461864853172879u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kdd0dc0f5", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kdd0dc0f5__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_ked8d5162__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_ked8d5162() -> Arc<String> { __nm_konst(4536606865426846959u64, "k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_ked8d5162", k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_ked8d5162__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_f87ea597(mut a0: Arc<String>) -> i64 {
let mut t_0: Big;
t_0 = k_std_str_grapheme_count_2b5b6d92(a0);
if (((__nm_blt(t_0.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.graphemes", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
return ((__nm_btos(t_0)) as i64);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_fe32428b(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_9214bf06 {
let mut x_0: Tstd_Tuple2_97668a25;
let mut r_28: Tstd_Tuple2_9214bf06;
x_0 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b(a0);
{ let __nm_s = x_0.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
let mut t_1: Arc<String>;
let mut t_2: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_types_Result_bf59562b;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b_kc0230e9c();
t_2 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_3 = k_strata_kernel_debug_option_ebf99868_u(t_2, x_0.f_0);
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_4)) };
r_28 = Tstd_Tuple2_9214bf06 { f_0: t_5, f_1: x_0.f_1 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
let mut v_6: Tstrata_kernel_model_core_tenant_rule_language_Token;
let mut r_27: Tstd_Tuple2_9214bf06;
v_6 = __f0.clone();
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
let mut v_7: Arc<String>;
let mut t_8: Tstrata_types_Result_bf59562b;
v_7 = __f0;
t_8 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_7)) };
r_27 = Tstd_Tuple2_9214bf06 { f_0: t_8, f_1: x_0.f_1 };
}
_ => {
let mut t_10: Arc<String>;
let mut t_11: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_Result_bf59562b;
t_10 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b_kc0230e9c();
t_11 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_12 = k_strata_kernel_debug_option_ebf99868_u(t_11, x_0.f_0);
t_13 = __nm_cat(t_10, &*{t_12});
t_14 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_13)) };
r_27 = Tstd_Tuple2_9214bf06 { f_0: t_14, f_1: x_0.f_1 };
}
}
}
r_28 = r_27;
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

fn k_strata_kernel_model_core_tenant_rule_lan_fe32428b_kc0230e9c__nm_init() -> Arc<String> {
return Arc::new(String::from("expected a name, found "));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_fe32428b_kc0230e9c() -> Arc<String> { __nm_konst(3067413842502446157u64, "k_strata_kernel_model_core_tenant_rule_lan_fe32428b_kc0230e9c", k_strata_kernel_model_core_tenant_rule_lan_fe32428b_kc0230e9c__nm_init) }

