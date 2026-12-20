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

pub fn k_strata_kernel_debug_array_0944478f_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut r_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_array_0944478f_u_k22c70a3f();
t_1 = k_strata_kernel_debug_array_0944478f_u_kd1cf0f53();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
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

pub fn k_strata_kernel_debug_array_ce32e12b_u(mut a0: Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_RenditionDef>>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_RenditionDef = Tstrata_types_RenditionDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut r_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_array_ce32e12b_u_kafe86dad();
t_1 = k_strata_kernel_debug_array_ce32e12b_u_kd1269230();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut r_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_array_daa2c553_u_k2cfc812a();
t_1 = k_strata_kernel_debug_array_daa2c553_u_k7048204c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.debug.array");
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

pub fn k_strata_kernel_debug_bool_a84b00b3(mut a0: u8) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<dyn Fn(Big) -> Arc<String>> = (Arc::new(|_p0: Big| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<String>>);
let mut t_55: Big = Big::default();
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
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
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<dyn Fn(Big) -> Arc<String>> = (Arc::new(|_p0: Big| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<String>>);
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut r_47: Arc<String> = Arc::new(String::new());
let mut r_48: Arc<String> = Arc::new(String::new());
let mut r_49: Arc<String> = Arc::new(String::new());
let mut r_50: Arc<String> = Arc::new(String::new());
let mut r_51: Arc<String> = Arc::new(String::new());
let mut r_52: Arc<String> = Arc::new(String::new());
let mut r_53: Arc<String> = Arc::new(String::new());
t_2 = Big::S(0i64);
t_3 = __nm_beq(a0.clone(), t_2);
if (t_3) != 0 {
r_53 = k_strata_kernel_debug_char_094ea685_kf30a59dc();
} else {
t_4 = Big::S(9i64);
t_5 = __nm_beq(a0.clone(), t_4);
if (t_5) != 0 {
r_52 = k_strata_kernel_debug_char_094ea685_k2453cb14();
} else {
t_6 = Big::S(10i64);
t_7 = __nm_beq(a0.clone(), t_6);
if (t_7) != 0 {
r_51 = k_strata_kernel_debug_char_094ea685_k09d9ba64();
} else {
t_8 = Big::S(13i64);
t_9 = __nm_beq(a0.clone(), t_8);
if (t_9) != 0 {
r_50 = k_strata_kernel_debug_char_094ea685_k83daf37e();
} else {
t_10 = Big::S(92i64);
t_11 = __nm_beq(a0.clone(), t_10);
if (t_11) != 0 {
r_49 = k_strata_kernel_debug_char_094ea685_k7ca07dde();
} else {
t_12 = Big::S(39i64);
t_13 = __nm_beq(a0.clone(), t_12);
if (t_13) != 0 {
t_14 = k_strata_kernel_debug_char_094ea685_k757417c5();
t_15 = k_strata_kernel_debug_char_094ea685_k2e9a0998();
t_16 = { let mut __t = t_15; let __v = a0; __nm_push("strata.kernel.debug.char", &mut __t, __v); __t };
t_17 = k_std_unicode_encode_7dd1ca56(t_16);
r_48 = __nm_cat(t_14, &*{t_17});
} else {
t_18 = Big::S(32i64);
t_19 = __nm_blt(a0.clone(), t_18);
t_20 = Big::S(127i64);
t_21 = __nm_beq(a0.clone(), t_20);
t_22 = ((t_19) | (t_21));
if (t_22) != 0 {
t_23 = k_strata_kernel_debug_char_094ea685_kf97fc024();
t_41 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_char_094ea685_l_24(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_42 = (&*(t_41))(a0);
t_43 = __nm_cat(t_23, &*{t_42});
t_44 = k_strata_kernel_debug_char_094ea685_kcc3cc8a6();
r_47 = __nm_cat(t_43, &*{t_44});
} else {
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
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut r_32: Big = Big::default();
let mut t_33: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut r_40: Arc<String> = Arc::new(String::new());
let mut slf: Arc<dyn Fn(Big) -> Arc<String>> = (Arc::new(|_p0: Big| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<String>>);
slf = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_char_094ea685_l_24(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_25 = Big::S(16i64);
t_26 = __nm_blt(a0.clone(), t_25);
if (t_26) != 0 {
t_27 = k_strata_kernel_debug_char_094ea685_k2e9a0998();
t_28 = Big::S(10i64);
t_29 = __nm_blt(a0.clone(), t_28);
if (t_29) != 0 {
t_30 = Big::S(48i64);
r_32 = __nm_badd(a0, t_30);
} else {
t_31 = Big::S(87i64);
r_32 = __nm_badd(a0, t_31);
}
t_33 = { let mut __t = t_27; let __v = r_32; __nm_push("strata.kernel.debug.char", &mut __t, __v); __t };
r_40 = k_std_unicode_encode_7dd1ca56(t_33);
} else {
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
let mut t_0: Big = Big::default();
t_0 = __nm_bofs(((a0) as i128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_map_44232892_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>, mut a1: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a2: Tstd_Map_53439446) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut x_12: Arc<String> = Arc::new(String::new());
let mut v_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut r_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_18: Arc<String> = Arc::new(String::new());
let mut r_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_map_44232892_u_k664255ca();
t_1 = k_std_map_entries_53c3aff2(a2);
t_2 = k_strata_kernel_debug_map_44232892_u_ka178d27a();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.map");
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

pub fn k_strata_kernel_debug_model_core_tenant_ru_eb124835(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String> {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: i64 = 0i64;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut v_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut r_20: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_k56daff56();
t_2 = k_strata_kernel_debug_str_366768f8(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_ka0bb4b8b();
r_20 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_kc2c1a530();
t_7 = k_strata_kernel_debug_i64_83d260ae(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_ka0bb4b8b();
r_20 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_k4d10327b();
t_12 = k_strata_kernel_debug_str_366768f8(v_10);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_model_core_tenant_ru_eb124835_ka0bb4b8b();
r_20 = __nm_cat(t_13, &*{t_14});
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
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
let mut v_0: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_5 = k_strata_kernel_debug_option_0099c69c_u_k1f44ba5f();
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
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

pub fn k_strata_kernel_debug_option_20a64c27_u(mut a0: Arc<dyn Fn(u32) -> Arc<String>>, mut a1: Tstd_Option_e029f5cd) -> Arc<String> {
let mut v_0: u32 = 0u32;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_5 = k_strata_kernel_debug_option_20a64c27_u_kfcdd3aa2();
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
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

pub fn k_strata_kernel_debug_option_c8c442a3_u(mut a0: Arc<dyn Fn(u64) -> Arc<String>>, mut a1: Tstd_Option_dc91a3d8) -> Arc<String> {
let mut v_0: u64 = 0u64;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_5 = k_strata_kernel_debug_option_c8c442a3_u_k3fe14bdb();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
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
let mut v_0: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_5 = k_strata_kernel_debug_option_ebf99868_u_k89ddc595();
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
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

pub fn k_strata_kernel_debug_option_f6a40fe6_u(mut a0: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>, mut a1: Tstd_Option_7793767e) -> Arc<String> {
let mut v_0: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
r_5 = k_strata_kernel_debug_option_f6a40fe6_u_kf6b48862();
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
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

pub fn k_strata_kernel_debug_str_366768f8(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: u32 = 0u32;
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_61: Arc<dyn Fn(Big) -> Arc<String>> = (Arc::new(|_p0: Big| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<String>>);
let mut t_62: Big = Big::default();
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_str_366768f8_kdaedec75();
t_1 = k_std_str_chars_34ebed42(a0);
t_2 = k_strata_kernel_debug_str_366768f8_k4539c4eb();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.str");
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
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut r_39: Big = Big::default();
let mut t_40: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut r_47: Arc<String> = Arc::new(String::new());
let mut slf: Arc<dyn Fn(Big) -> Arc<String>> = (Arc::new(|_p0: Big| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<String>>);
slf = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_31(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_32 = Big::S(16i64);
t_33 = __nm_blt(a0.clone(), t_32);
if (t_33) != 0 {
t_34 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_35 = Big::S(10i64);
t_36 = __nm_blt(a0.clone(), t_35);
if (t_36) != 0 {
t_37 = Big::S(48i64);
r_39 = __nm_badd(a0, t_37);
} else {
t_38 = Big::S(87i64);
r_39 = __nm_badd(a0, t_38);
}
t_40 = { let mut __t = t_34; let __v = r_39; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
r_47 = k_std_unicode_encode_7dd1ca56(t_40);
} else {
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
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<dyn Fn(Big) -> Arc<String>> = (Arc::new(|_p0: Big| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<String>>);
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut r_54: Arc<String> = Arc::new(String::new());
let mut r_55: Arc<String> = Arc::new(String::new());
let mut r_56: Arc<String> = Arc::new(String::new());
let mut r_57: Arc<String> = Arc::new(String::new());
let mut r_58: Arc<String> = Arc::new(String::new());
let mut r_59: Arc<String> = Arc::new(String::new());
let mut r_60: Arc<String> = Arc::new(String::new());
t_9 = Big::S(0i64);
t_10 = __nm_beq(a0.clone(), t_9);
if (t_10) != 0 {
r_60 = k_strata_kernel_debug_str_366768f8_k26562f61();
} else {
t_11 = Big::S(9i64);
t_12 = __nm_beq(a0.clone(), t_11);
if (t_12) != 0 {
r_59 = k_strata_kernel_debug_str_366768f8_k829b49b5();
} else {
t_13 = Big::S(10i64);
t_14 = __nm_beq(a0.clone(), t_13);
if (t_14) != 0 {
r_58 = k_strata_kernel_debug_str_366768f8_k8066939b();
} else {
t_15 = Big::S(13i64);
t_16 = __nm_beq(a0.clone(), t_15);
if (t_16) != 0 {
r_57 = k_strata_kernel_debug_str_366768f8_k4ea43665();
} else {
t_17 = Big::S(92i64);
t_18 = __nm_beq(a0.clone(), t_17);
if (t_18) != 0 {
r_56 = k_strata_kernel_debug_str_366768f8_k31a86d42();
} else {
t_19 = Big::S(34i64);
t_20 = __nm_beq(a0.clone(), t_19);
if (t_20) != 0 {
t_21 = k_strata_kernel_debug_str_366768f8_kaddba49f();
t_22 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_23 = { let mut __t = t_22; let __v = a0; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
t_24 = k_std_unicode_encode_7dd1ca56(t_23);
r_55 = __nm_cat(t_21, &*{t_24});
} else {
t_25 = Big::S(32i64);
t_26 = __nm_blt(a0.clone(), t_25);
t_27 = Big::S(127i64);
t_28 = __nm_beq(a0.clone(), t_27);
t_29 = ((t_26) | (t_28));
if (t_29) != 0 {
t_30 = k_strata_kernel_debug_str_366768f8_k010f6794();
t_48 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_31(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_49 = (&*(t_48))(a0);
t_50 = __nm_cat(t_30, &*{t_49});
t_51 = k_strata_kernel_debug_str_366768f8_k3660e27d();
r_54 = __nm_cat(t_50, &*{t_51});
} else {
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
let mut r_0: Arc<String> = Arc::new(String::new());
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

pub fn k_strata_kernel_debug_types_EntityKind_f389e27d(mut a0: Tstrata_types_EntityKind) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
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
let mut r_0: Arc<String> = Arc::new(String::new());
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

pub fn k_strata_kernel_debug_types_FieldId_bc8f5ef1(mut a0: Tstrata_types_FieldId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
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
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut v_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_16: u64 = 0u64;
let mut v_17: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_RenditionDef| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RenditionDef) -> Arc<String>>);
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut r_32: Arc<String> = Arc::new(String::new());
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
v_10 = __f0;
t_11 = k_strata_kernel_debug_types_FieldType_1c54dfc2_k48112b35();
t_12 = k_strata_kernel_debug_types_FieldType_1c54dfc2(v_10);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_FieldType_1c54dfc2_kf07160d4();
r_32 = __nm_cat(t_13, &*{t_14});
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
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
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_HoldTarget_02a345d1_kcb91a61f();
t_2 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_HoldTarget_02a345d1_k4904679c();
r_15 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_HoldTarget_02a345d1_kc787eaf5();
t_7 = k_strata_kernel_debug_types_RoleId_b47b78db(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_HoldTarget_02a345d1_k4904679c();
r_15 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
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
let mut v_0: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_16: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_17: u32 = 0u32;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<dyn Fn(u64) -> Arc<String>> = (Arc::new(|_p0: u64| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<String>>);
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut v_31: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_32: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_33: Tstrata_types_LedgerOrder = Tstrata_types_LedgerOrder::__nm_zero();
let mut v_34: u32 = 0u32;
let mut v_35: u32 = 0u32;
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut v_56: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut v_61: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut v_66: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_67: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_68: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut v_81: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_82: i64 = 0i64;
let mut v_83: u32 = 0u32;
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut r_96: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e();
t_2 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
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
v_56 = __f0;
t_57 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4();
t_58 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_56);
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_59, &*{t_60});
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
v_61 = __f0;
t_62 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d();
t_63 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_61);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5e92b395();
r_96 = __nm_cat(t_64, &*{t_65});
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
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
let mut r_0: Arc<String> = Arc::new(String::new());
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
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut r_10: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6();
t_2 = k_strata_kernel_debug_types_PrincipalId_14653677(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kb856a0c4();
r_10 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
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

pub fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(mut a0: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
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
let mut r_0: Arc<String> = Arc::new(String::new());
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

pub fn k_strata_kernel_debug_types_PrincipalId_14653677(mut a0: Tstrata_types_PrincipalId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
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

pub fn k_strata_kernel_debug_types_RecordId_9f6053d9(mut a0: Tstrata_types_RecordId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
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

pub fn k_strata_kernel_debug_types_RoleId_b47b78db(mut a0: Tstrata_types_RoleId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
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

pub fn k_strata_kernel_debug_types_SettingId_649eb2b6(mut a0: Tstrata_types_SettingId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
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
let mut r_0: Arc<String> = Arc::new(String::new());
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
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_32: u32 = 0u32;
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>>);
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_54: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>);
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut v_58: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_65: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_66: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_67: u8 = 0u8;
let mut v_68: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_69: u32 = 0u32;
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>);
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_102: Arc<String> = Arc::new(String::new());
let mut v_103: u8 = 0u8;
let mut v_104: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_105: u32 = 0u32;
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>);
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut v_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut r_140: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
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
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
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
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_debug_types_StateNeed_daab0f04_k1c63d79d();
t_27 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_25);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a();
r_140 = __nm_cat(t_28, &*{t_29});
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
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
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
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
v_58 = __f0;
t_59 = k_strata_kernel_debug_types_StateNeed_daab0f04_k34be87c2();
t_60 = k_strata_kernel_debug_types_LedgerNeed_f4404449(v_58);
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = k_strata_kernel_debug_types_StateNeed_daab0f04_k637bc81a();
r_140 = __nm_cat(t_61, &*{t_62});
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_63 = __f0;
v_64 = __f1;
v_65 = __f2;
v_66 = __f3;
v_67 = __f4;
v_68 = __f5;
v_69 = __f6;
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
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_99 = __f0;
v_100 = __f1;
v_101 = __f2;
v_102 = __f3;
v_103 = __f4;
v_104 = __f5;
v_105 = __f6;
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
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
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

pub fn k_strata_kernel_debug_types_TenantOperatio_84b3e754(mut a0: Tstrata_types_TenantOperationId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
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

pub fn k_strata_kernel_debug_types_UiDisplayType_3bb9891a(mut a0: Tstrata_types_UiDisplayType) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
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
let mut v_0: u8 = 0u8;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: i64 = 0i64;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut v_15: i64 = 0i64;
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut v_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>);
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut r_31: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_31 = k_strata_kernel_debug_types_Value_e585e563_kc2c2def6();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_Value_e585e563_kb5d94da3();
t_2 = k_strata_kernel_debug_bool_a84b00b3(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_Value_e585e563_k05d55120();
t_7 = k_strata_kernel_debug_i64_83d260ae(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_debug_types_Value_e585e563_ke9752282();
t_12 = k_strata_kernel_debug_str_366768f8(v_10);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_13, &*{t_14});
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_debug_types_Value_e585e563_k7861fda8();
t_17 = k_strata_kernel_debug_i64_83d260ae(v_15);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_18, &*{t_19});
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_debug_types_Value_e585e563_kafb2c3b0();
t_22 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_20);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_Value_e585e563_k8191c9e1();
r_31 = __nm_cat(t_23, &*{t_24});
}
__nm_Tstrata_types_Value::C6(__f0) => {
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

pub fn k_strata_kernel_debug_u32_b59a57a5(mut a0: u32) -> Arc<String> {
let mut t_0: Big = Big::default();
t_0 = __nm_bofu(((a0) as u128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_u64_e56c4624(mut a0: u64) -> Arc<String> {
let mut t_0: Big = Big::default();
t_0 = __nm_bofu(((a0) as u128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(mut a0: Arc<Vec<Tstrata_types_Expr>>, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Arc<String>) -> Arc<String> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut r_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Big = Big::default();
let mut t_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut r_24: Arc<String> = Arc::new(String::new());
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_24 = __nm_cat(a3, &*{a2});
} else {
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
let mut t_0: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Result_5281cd8e { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>);
let mut v_2: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_3: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(a2, a3.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4876a7a4::C0 => {
t_1 = (&*(a0.f_0))(a1);
r_3 = (&*(t_1))(a3);
}
__nm_Tstd_Option_4876a7a4::C1(__f0) => {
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
let mut t_0: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_4: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_87621417(a0);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_1 = __f0;
r_4 = k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u(v_1, t_0.f_1);
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
let mut r_5: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_6: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_7: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_1 = __f0;
if (v_1) != 0 {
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
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2() -> Tstrata_types_Result_862bda5f { __nm_konst(15304146257517717985u64, "k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2", k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_26aca3c2(mut a0: Arc<String>) -> u8 {
let mut x_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut r_7: u8 = 0u8;
x_0 = k_std_str_graphemes_7bbe3377(a0);
t_1 = __nm_bofu((((x_0.len() as u64)) as u128));
t_2 = Big::S(1i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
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
let mut x_0: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut v_1: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_7: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut v_8: i64 = 0i64;
let mut v_9: Arc<String> = Arc::new(String::new());
let mut v_10: Arc<String> = Arc::new(String::new());
let mut r_11: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut r_12: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
x_0 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(a0.clone());
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_12 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_2 = __f0;
t_3 = __nm_seq(&*{v_2}, &*{a1});
if (t_3) != 0 {
t_4 = Big::S(1i64);
t_5 = __nm_badd(a0.f_1, t_4);
t_6 = Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: a0.f_0, f_1: t_5 };
r_7 = Tstd_Tuple2_ba8de39a { f_0: 1u8, f_1: t_6 };
} else {
r_7 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
r_11 = r_7;
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_8 = __f0;
r_11 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_9 = __f0;
r_11 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_10 = __f0;
r_11 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_3338f249_u(mut a0: Arc<Vec<Tstrata_types_Result_862bda5f>>, mut a1: u8, mut a2: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_3: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_4: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_13: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_14: i64 = 0i64;
let mut t_15: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_18: i64 = 0i64;
let mut t_19: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_21: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_22: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_24: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_25: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_26: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut v_29: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_33: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_34: i64 = 0i64;
let mut t_35: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_38: i64 = 0i64;
let mut t_39: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_40: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_41: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_43: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_44: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_45: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_46: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_47: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_48: i64 = 0i64;
let mut v_49: Arc<String> = Arc::new(String::new());
let mut v_50: i64 = 0i64;
let mut v_51: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_52: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_53: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_54: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_55: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_9 = __f0;
{ let __nm_s = v_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_24 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_10 = __f0.clone();
t_11 = (((v_10) == (a1)) as u8);
if (t_11) != 0 {
t_12 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(a1)) };
r_13 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_12)) };
} else {
r_13 = t_3;
}
r_24 = r_13;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_14 = __f0.clone();
t_15 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_9);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_15)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_16 = __f0.clone();
t_17 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_9);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_17)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_18 = __f0.clone();
t_19 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_9);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_19)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_9);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_21)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_22 = __f0.clone();
t_23 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_9);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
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
v_27 = __f0;
t_28 = (((v_27) == (a1)) as u8);
if (t_28) != 0 {
r_47 = t_3;
} else {
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_29 = __f0;
{ let __nm_s = v_29.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_44 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_30 = __f0.clone();
t_31 = (((v_30) == (a1)) as u8);
if (t_31) != 0 {
t_32 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(a1)) };
r_33 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_32)) };
} else {
r_33 = t_3;
}
r_44 = r_33;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_29);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_35)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_36 = __f0.clone();
t_37 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_29);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_37)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_38 = __f0.clone();
t_39 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_29);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_39)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_40 = __f0.clone();
t_41 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_29);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_41)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_42 = __f0.clone();
t_43 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_29);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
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
__nm_Tstrata_types_Value::C2(__f0) => {
v_48 = __f0;
r_53 = t_3;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_49 = __f0;
r_53 = t_3;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_50 = __f0;
r_53 = t_3;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_51 = __f0;
r_53 = t_3;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_52 = __f0;
r_53 = t_3;
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_54 = __f0.clone();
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
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595() -> Tstrata_types_Result_862bda5f { __nm_konst(13024701108705582506u64, "k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595", k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_34350459(mut a0: Tstd_Option_2ae9e396) -> u8 {
let mut v_0: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut v_9: i64 = 0i64;
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: u8 = 0u8;
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_17 = 0u8;
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_34350459_k0f9d5bf4();
t_3 = 0u8;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.ends_operand");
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
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_9 = __f0;
r_16 = 1u8;
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_10 = __f0;
r_16 = 1u8;
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_11 = __f0;
t_12 = k_strata_kernel_model_core_tenant_rule_lan_34350459_kb3c6bb6a();
t_13 = __nm_seq(&*{v_11.clone()}, &*{t_12});
t_14 = k_strata_kernel_model_core_tenant_rule_lan_34350459_k154f1385();
t_15 = __nm_seq(&*{v_11}, &*{t_14});
r_16 = ((t_13) | (t_15));
}
_ => {
__nm_trap();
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
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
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
let mut t_128: Tstd_Tuple2_ae8f356c = Tstd_Tuple2_ae8f356c::__nm_zero();
let mut t_129: Tstd_Tuple2_ae8f356c = Tstd_Tuple2_ae8f356c::__nm_zero();
let mut t_130: u32 = 0u32;
let mut t_131: u64 = 0u64;
let mut t_132: u64 = 0u64;
let mut t_134: Big = Big::default();
let mut t_135: Big = Big::default();
let mut t_136: u8 = 0u8;
let mut t_137: Arc<Vec<Arc<Vec<u32>>>> = Arc::new(Vec::new());
let mut t_138: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_139: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut r_140: Tstd_Tuple2_ae8f356c = Tstd_Tuple2_ae8f356c::__nm_zero();
let mut x_141: Tstd_Tuple2_ae8f356c = Tstd_Tuple2_ae8f356c::__nm_zero();
let mut x_142: Arc<Vec<Arc<Vec<u32>>>> = Arc::new(Vec::new());
let mut t_215: Arc<dyn Fn(Arc<Vec<u32>>) -> u8> = (Arc::new(|_p0: Arc<Vec<u32>>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<u32>>) -> u8>);
let mut r_216: u8 = 0u8;
let mut r_217: u8 = 0u8;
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
r_217 = 1u8;
} else {
t_101 = Big::S(3i64);
t_102 = __nm_ble(t_101, x_1.clone());
if (t_102) != 0 {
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
t_128 = k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d();
t_129 = t_128;
t_131 = 0u64;
t_132 = (x_0.len() as u64);
'l_L_133: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme");
if ((((t_131) >= (t_132)) as u8)) != 0 {
break 'l_L_133;
} else {
}
t_130 = x_0[__nm_ix(t_131)].clone();
t_134 = k_std_char_code_b1b749bb(t_130);
t_135 = Big::S(8205i64);
t_136 = __nm_beq(t_134, t_135);
if (t_136) != 0 {
t_137 = { let mut __t = t_129.f_0; let __v = t_129.f_1; __nm_push("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &mut __t, __v); __t };
t_138 = k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983();
r_140 = Tstd_Tuple2_ae8f356c { f_0: t_137, f_1: t_138 };
} else {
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
}
return r_217;
}

fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983__nm_init() -> Arc<Vec<u32>> {
return Arc::new(Vec::<u32>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983() -> Arc<Vec<u32>> { __nm_konst(8829087171209369275u64, "k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983", k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d__nm_init() -> Tstd_Tuple2_ae8f356c {
let mut t_0: Arc<Vec<Arc<Vec<u32>>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u32>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<Vec<u32>>>::new());
t_1 = Arc::new(Vec::<u32>::new());
return Tstd_Tuple2_ae8f356c { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d() -> Tstd_Tuple2_ae8f356c { __nm_konst(17430654928750364829u64, "k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d", k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d__nm_init) }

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

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_143(mut a0: Arc<Vec<u32>>) -> u8 {
let mut x_144: Big = Big::default();
let mut t_145: Big = Big::default();
let mut t_146: u8 = 0u8;
let mut t_147: Big = Big::default();
let mut t_148: Big = Big::default();
let mut x_149: u32 = 0u32;
let mut t_150: Big = Big::default();
let mut x_151: Big = Big::default();
let mut t_152: Big = Big::default();
let mut t_153: Big = Big::default();
let mut x_154: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_155: u8 = 0u8;
let mut t_156: Big = Big::default();
let mut t_157: Big = Big::default();
let mut t_158: u8 = 0u8;
let mut t_159: Big = Big::default();
let mut t_160: Big = Big::default();
let mut t_161: u8 = 0u8;
let mut t_162: u8 = 0u8;
let mut t_163: u8 = 0u8;
let mut t_164: u8 = 0u8;
let mut t_165: Big = Big::default();
let mut t_166: Big = Big::default();
let mut t_167: u8 = 0u8;
let mut t_168: Big = Big::default();
let mut t_169: Big = Big::default();
let mut t_170: u8 = 0u8;
let mut t_171: u8 = 0u8;
let mut t_172: Big = Big::default();
let mut t_173: Big = Big::default();
let mut t_174: u8 = 0u8;
let mut t_175: u8 = 0u8;
let mut t_176: Big = Big::default();
let mut t_177: Big = Big::default();
let mut t_178: u8 = 0u8;
let mut t_179: u8 = 0u8;
let mut t_180: u8 = 0u8;
let mut t_181: u8 = 0u8;
let mut t_182: Big = Big::default();
let mut t_183: u8 = 0u8;
let mut t_184: Big = Big::default();
let mut t_185: Big = Big::default();
let mut t_186: u32 = 0u32;
let mut t_187: u8 = 0u8;
let mut t_188: u8 = 0u8;
let mut r_189: u8 = 0u8;
let mut x_190: u8 = 0u8;
let mut t_191: Big = Big::default();
let mut t_192: Big = Big::default();
let mut t_193: Big = Big::default();
let mut t_194: Big = Big::default();
let mut r_195: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut x_196: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut x_197: Big = Big::default();
let mut t_198: Big = Big::default();
let mut t_199: u8 = 0u8;
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: u32 = 0u32;
let mut t_203: Big = Big::default();
let mut t_204: Big = Big::default();
let mut r_205: u8 = 0u8;
let mut x_206: u8 = 0u8;
let mut t_207: Big = Big::default();
let mut t_208: u8 = 0u8;
let mut t_209: u8 = 0u8;
let mut t_210: u8 = 0u8;
let mut t_211: u8 = 0u8;
let mut t_212: u8 = 0u8;
let mut r_213: u8 = 0u8;
let mut r_214: u8 = 0u8;
x_144 = __nm_bofu((((a0.len() as u64)) as u128));
t_145 = Big::S(0i64);
t_146 = __nm_beq(x_144.clone(), t_145);
if (t_146) != 0 {
r_214 = 0u8;
} else {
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
t_182 = Big::S(0i64);
t_183 = __nm_blt(t_182, x_151.clone());
if (t_183) != 0 {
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_3dcb459a(mut a0: Arc<String>) -> Tstrata_types_Result_fe8fc072 {
let mut x_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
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
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut r_4: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
t_0 = __nm_bofu((((a0.f_0.len() as u64)) as u128));
t_1 = __nm_blt(a0.f_1.clone(), t_0);
if (t_1) != 0 {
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
let mut t_0: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut t_4: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut v_7: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut r_21: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_22: Arc<String> = Arc::new(String::new());
let mut r_23: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_3dcb459a(a0.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fe8fc072::C0(__f0) => {
v_1 = __f0;
t_2 = Big::S(0i64);
t_3 = Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: v_1, f_1: t_2 };
t_4 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_3);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(t_4.f_1);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_15 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_5)) };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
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
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k2fcbe96c();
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
r_15 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u_k93f45a60();
} else {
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
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Big = Big::default();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_25: Big = Big::default();
let mut t_26: u32 = 0u32;
let mut t_27: Big = Big::default();
let mut t_28: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u32 = 0u32;
let mut r_42: u8 = 0u8;
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut r_51: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut x_59: Big = Big::default();
let mut t_60: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Big = Big::default();
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_67: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_68: Big = Big::default();
let mut t_69: u32 = 0u32;
let mut t_70: Big = Big::default();
let mut t_71: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut x_73: Arc<String> = Arc::new(String::new());
let mut t_74: Big = Big::default();
let mut t_75: u8 = 0u8;
let mut t_76: Big = Big::default();
let mut r_77: Big = Big::default();
let mut t_78: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: u64 = 0u64;
let mut t_83: u64 = 0u64;
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: Big = Big::default();
let mut t_88: u32 = 0u32;
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut x_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: u8 = 0u8;
let mut r_95: Big = Big::default();
let mut x_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: u8 = 0u8;
let mut t_99: Big = Big::default();
let mut t_100: u8 = 0u8;
let mut t_101: u8 = 0u8;
let mut t_102: i64 = 0i64;
let mut t_103: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_104: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut r_107: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut t_108: Big = Big::default();
let mut t_109: u8 = 0u8;
let mut t_110: Big = Big::default();
let mut t_111: Big = Big::default();
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut v_114: Tstd_Tuple2_95bd9b77 = Tstd_Tuple2_95bd9b77::__nm_zero();
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_118: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut v_119: Arc<String> = Arc::new(String::new());
let mut r_120: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut t_121: Big = Big::default();
let mut t_122: Big = Big::default();
let mut t_123: u8 = 0u8;
let mut t_124: Big = Big::default();
let mut r_125: Big = Big::default();
let mut t_126: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Big = Big::default();
let mut t_130: u64 = 0u64;
let mut t_131: u64 = 0u64;
let mut t_133: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_134: Big = Big::default();
let mut t_135: u32 = 0u32;
let mut t_136: Big = Big::default();
let mut t_137: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut x_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: u8 = 0u8;
let mut t_142: Big = Big::default();
let mut t_143: Big = Big::default();
let mut t_144: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_145: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: u8 = 0u8;
let mut t_148: Big = Big::default();
let mut t_149: Big = Big::default();
let mut t_150: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_151: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: u8 = 0u8;
let mut t_154: Big = Big::default();
let mut t_155: Big = Big::default();
let mut t_156: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_157: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: u8 = 0u8;
let mut t_160: Big = Big::default();
let mut t_161: Big = Big::default();
let mut t_162: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_163: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: u8 = 0u8;
let mut t_166: Big = Big::default();
let mut t_167: Big = Big::default();
let mut t_168: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_169: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: u8 = 0u8;
let mut t_172: Big = Big::default();
let mut t_173: Big = Big::default();
let mut t_174: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_175: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: u8 = 0u8;
let mut t_178: Big = Big::default();
let mut t_179: Big = Big::default();
let mut t_180: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_181: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: u8 = 0u8;
let mut t_184: Big = Big::default();
let mut t_185: Big = Big::default();
let mut t_186: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_187: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: u8 = 0u8;
let mut t_190: Big = Big::default();
let mut t_191: Big = Big::default();
let mut t_192: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_193: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: u8 = 0u8;
let mut t_196: Big = Big::default();
let mut t_197: Big = Big::default();
let mut t_198: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_199: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut t_201: u8 = 0u8;
let mut t_202: Big = Big::default();
let mut t_203: Big = Big::default();
let mut t_204: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_205: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: u8 = 0u8;
let mut t_208: Big = Big::default();
let mut t_209: Big = Big::default();
let mut t_210: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_211: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: u8 = 0u8;
let mut t_214: Big = Big::default();
let mut t_215: Big = Big::default();
let mut t_216: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_217: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: u8 = 0u8;
let mut t_220: Big = Big::default();
let mut t_221: Big = Big::default();
let mut t_222: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_223: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: u8 = 0u8;
let mut t_226: Big = Big::default();
let mut t_227: Big = Big::default();
let mut t_228: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut t_229: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>> = Arc::new(Vec::new());
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut r_233: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_234: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_235: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_236: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_237: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_238: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_239: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_240: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_241: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_242: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_243: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_244: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_245: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_246: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_247: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_248: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_249: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_250: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_251: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
let mut r_252: Tstrata_types_Result_fe8fc072 = Tstrata_types_Result_fe8fc072::__nm_zero();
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{Arc::new(String::from("array: out of bounds"))});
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
t_18 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4645aaf1();
t_19 = t_18;
t_21 = 0u64;
t_22 = (t_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0");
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
t_32 = k_std_char_is_ascii_digit_17c11b4a(x_2);
t_33 = Big::S(45i64);
t_34 = __nm_beq(x_3.clone(), t_33);
t_35 = Big::S(1i64);
t_36 = __nm_badd(a2.clone(), t_35);
t_37 = __nm_blt(t_36, a0.clone());
if (t_37) != 0 {
t_38 = Big::S(1i64);
t_39 = __nm_badd(a2.clone(), t_38);
t_40 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (__nm_ble(t_40, t_39.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_41 = a1[__nm_ix(((__nm_btos(t_39)) as u64))].clone();
r_42 = k_std_char_is_ascii_digit_17c11b4a(t_41);
} else {
r_42 = 0u8;
}
t_43 = Big::S(0i64);
t_44 = __nm_bofu((((a3.len() as u64)) as u128));
t_45 = __nm_blt(t_43, t_44);
if (t_45) != 0 {
t_46 = __nm_bofu((((a3.len() as u64)) as u128));
t_47 = Big::S(1i64);
t_48 = __nm_bsub(t_46, t_47);
t_49 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (__nm_ble(t_49, t_48.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_50 = a3[__nm_ix(((__nm_btos(t_48)) as u64))].clone();
r_51 = Tstd_Option_2ae9e396 { v: Arc::new(__nm_Tstd_Option_2ae9e396::C1(t_50)) };
} else {
r_51 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k0f157b0c();
}
t_52 = k_strata_kernel_model_core_tenant_rule_lan_34350459(r_51);
t_53 = ((t_52) ^ (1u8));
t_54 = ((r_42) & (t_53));
t_55 = ((t_34) & (t_54));
t_56 = ((t_32) | (t_55));
if (t_56) != 0 {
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
t_105 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kff70a8d9();
t_106 = __nm_cat(t_105, &*{x_73});
r_107 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C1(t_106)) };
}
r_249 = r_107;
} else {
t_108 = Big::S(39i64);
t_109 = __nm_beq(x_3, t_108);
if (t_109) != 0 {
t_110 = Big::S(1i64);
t_111 = __nm_badd(a2, t_110);
t_112 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k4645aaf1();
t_113 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u(a1.clone(), a0.clone(), t_111, t_112);
{ let __nm_s = t_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_30827ff8::C0(__f0) => {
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
t_121 = Big::S(2i64);
t_122 = __nm_badd(a2.clone(), t_121);
t_123 = __nm_blt(t_122, a0.clone());
if (t_123) != 0 {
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
t_146 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k1ecf3206();
t_147 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_146);
if (t_147) != 0 {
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
t_152 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kddf01a15();
t_153 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_152);
if (t_153) != 0 {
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
t_158 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k86b35fe3();
t_159 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_158);
if (t_159) != 0 {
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
t_164 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_ke2cede1f();
t_165 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_164);
if (t_165) != 0 {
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
t_170 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k53f8daa1();
t_171 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_170);
if (t_171) != 0 {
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
t_176 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kdba618d5();
t_177 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_176);
if (t_177) != 0 {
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
t_182 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kca2bfc7c();
t_183 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_182);
if (t_183) != 0 {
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
t_188 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k8f5ad05d();
t_189 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_188);
if (t_189) != 0 {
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
t_194 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kb181b0d8();
t_195 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_194);
if (t_195) != 0 {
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
t_200 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_kc454b14b();
t_201 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_200);
if (t_201) != 0 {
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
t_206 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k9797154b();
t_207 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_206);
if (t_207) != 0 {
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
t_212 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k67cc872c();
t_213 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_212);
if (t_213) != 0 {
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
t_218 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k42204bed();
t_219 = k_std_str_starts_with_27c40306_u(x_139.clone(), t_218);
if (t_219) != 0 {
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
t_224 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k7d0521b0();
t_225 = k_std_str_starts_with_27c40306_u(x_139, t_224);
if (t_225) != 0 {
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
t_230 = k_strata_kernel_model_core_tenant_rule_lan_575b4bf0_u_k8d74efc4();
t_231 = k_strata_kernel_debug_char_094ea685(x_2);
t_232 = __nm_cat(t_230, &*{t_231});
r_233 = Tstrata_types_Result_fe8fc072 { v: Arc::new(__nm_Tstrata_types_Result_fe8fc072::C1(t_232)) };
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
let mut t_0: Big = Big::default();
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(mut a0: Tstd_Option_59b01493, mut a1: Tstrata_types_Scope, mut a2: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut v_0: Tstrata_kernel_model_core_tenant_rule_language_Record = Tstrata_kernel_model_core_tenant_rule_language_Record::__nm_zero();
let mut t_1: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut x_2: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_8: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_9: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_11: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_12: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59b01493::C0 => {
r_12 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae();
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(a1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4876a7a4::C0 => {
x_2 = (&*(v_0.f_1))(a2.clone());
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_3 = __f0;
r_8 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_3)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_4 = __f0;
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
v_9 = __f0;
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
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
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
let mut x_0: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut v_1: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
let mut r_10: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut r_11: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut r_12: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
x_0 = k_strata_kernel_model_core_tenant_rule_lan_c52634fa(a0.clone());
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ae9e396::C0 => {
r_12 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_2 = __f0;
r_11 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_3 = __f0;
r_11 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_4 = __f0;
r_11 = Tstd_Tuple2_ba8de39a { f_0: 0u8, f_1: a0 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_5 = __f0;
t_6 = __nm_seq(&*{v_5}, &*{a1});
if (t_6) != 0 {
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_9bdd9158 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_2: u8 = 0u8;
let mut x_3: Tstd_Tuple2_97668a25 = Tstd_Tuple2_97668a25::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut v_9: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>);
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut v_16: i64 = 0i64;
let mut t_17: Arc<String> = Arc::new(String::new());
let mut x_18: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_19: u8 = 0u8;
let mut t_20: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut r_23: Tstd_Tuple2_9bdd9158 = Tstd_Tuple2_9bdd9158::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>);
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut v_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>);
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut r_36: Tstd_Tuple2_9bdd9158 = Tstd_Tuple2_9bdd9158::__nm_zero();
let mut r_37: Tstd_Tuple2_9bdd9158 = Tstd_Tuple2_9bdd9158::__nm_zero();
let mut v_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstrata_types_Result_4dad7280 = Tstrata_types_Result_4dad7280::__nm_zero();
let mut r_40: Tstd_Tuple2_9bdd9158 = Tstd_Tuple2_9bdd9158::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k3c333781();
x_1 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(a0, t_0);
{ let __nm_s = x_1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_2 = __f0;
x_3 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b(x_1.f_1);
{ let __nm_s = x_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
t_4 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k72361e55();
t_5 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_ebf99868_u(t_5, x_3.f_0);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(t_7)) };
r_37 = Tstd_Tuple2_9bdd9158 { f_0: t_8, f_1: x_3.f_1 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = v_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k72361e55();
t_12 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_13 = k_strata_kernel_debug_option_ebf99868_u(t_12, x_3.f_0);
t_14 = __nm_cat(t_11, &*{t_13});
t_15 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(t_14)) };
r_36 = Tstd_Tuple2_9bdd9158 { f_0: t_15, f_1: x_3.f_1 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k573813ca();
x_18 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(x_3.f_1, t_17);
{ let __nm_s = x_18.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_19 = __f0;
t_20 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C0(v_16)) };
r_23 = Tstd_Tuple2_9bdd9158 { f_0: t_20, f_1: x_18.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_24 = __f0;
t_25 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k72361e55();
t_26 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_27 = k_strata_kernel_debug_option_ebf99868_u(t_26, x_3.f_0);
t_28 = __nm_cat(t_25, &*{t_27});
t_29 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(t_28)) };
r_36 = Tstd_Tuple2_9bdd9158 { f_0: t_29, f_1: x_3.f_1 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_30 = __f0;
t_31 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f_k72361e55();
t_32 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_33 = k_strata_kernel_debug_option_ebf99868_u(t_32, x_3.f_0);
t_34 = __nm_cat(t_31, &*{t_33});
t_35 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(t_34)) };
r_36 = Tstd_Tuple2_9bdd9158 { f_0: t_35, f_1: x_3.f_1 };
}
_ => {
__nm_trap();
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
let mut x_0: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_1: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>);
let mut t_8: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_12: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
x_0 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a0, a1.clone());
if (x_0.f_0) != 0 {
t_1 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u_kb047171d();
r_12 = Tstd_Tuple2_39acfd07 { f_0: t_1, f_1: x_0.f_1 };
} else {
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
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_k0ee7c747();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_kdc2734c7();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_k00653b17();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_k74e1fbca();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0;
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_k63d1d46f();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0;
r_6 = k_strata_kernel_model_core_tenant_rule_lan_78636de6_k4b18679b();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0;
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

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k048554b7__nm_init() -> Arc<String> {
return Arc::new(String::from("len"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k048554b7() -> Arc<String> { __nm_konst(5655708508314793567u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k048554b7", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k048554b7__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k1ca912af__nm_init() -> Arc<String> {
return Arc::new(String::from("days"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k1ca912af() -> Arc<String> { __nm_konst(17097673877637973407u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k1ca912af", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k1ca912af__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee__nm_init() -> Big {
let mut t_0: Big = Big::default();
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee() -> Big { __nm_konst(1873121700806073455u64, "k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee", k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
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
let mut t_0: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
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
let mut r_120: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_120 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_120 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_120 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_120;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_130(mut a0: Tstd_Ordering) -> u8 {
let mut r_131: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_131 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_131 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_131 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_131;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_141(mut a0: Tstd_Ordering) -> u8 {
let mut r_142: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_142 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_142 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_142 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_142;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_152(mut a0: Tstd_Ordering) -> u8 {
let mut r_153: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_153 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_153 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_153 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_153;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_87621417(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_47d36745 {
let mut t_0: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_4: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(a0);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_1 = __f0;
r_4 = k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u(v_1, t_0.f_1);
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
let mut t_0: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_6: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(a0);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_8d466fb3_kb661ee3f();
t_3 = { let mut __t = t_2; let __v = v_1; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_1", &mut __t, __v); __t };
r_6 = k_strata_kernel_model_core_tenant_rule_lan_ab6e16ed_u(t_3, t_0.f_1);
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
let mut t_0: Tstd_Tuple2_97668a25 = Tstd_Tuple2_97668a25::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>);
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_6: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: u8 = 0u8;
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_21: u8 = 0u8;
let mut t_22: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut v_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_25: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_28: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_31: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: u8 = 0u8;
let mut t_34: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: u8 = 0u8;
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_42: u8 = 0u8;
let mut t_43: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut v_44: Arc<String> = Arc::new(String::new());
let mut t_45: Tstrata_types_Result_6609bc17 = Tstrata_types_Result_6609bc17::__nm_zero();
let mut v_46: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_49: u8 = 0u8;
let mut t_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_51: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_52: Arc<String> = Arc::new(String::new());
let mut t_53: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_54: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_55: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_58: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_59: Arc<String> = Arc::new(String::new());
let mut t_60: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_61: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_62: Arc<String> = Arc::new(String::new());
let mut t_63: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_64: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: u8 = 0u8;
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_69: u8 = 0u8;
let mut t_70: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut v_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_74: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut v_75: Arc<String> = Arc::new(String::new());
let mut t_76: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_78: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_81: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_82: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_84: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_85: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_86: Arc<String> = Arc::new(String::new());
let mut t_87: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_88: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_91: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: u8 = 0u8;
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_96: u8 = 0u8;
let mut t_97: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut v_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_101: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut v_102: Arc<String> = Arc::new(String::new());
let mut t_103: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_105: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_106: Arc<String> = Arc::new(String::new());
let mut t_107: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_108: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_109: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_111: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_112: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_113: Arc<String> = Arc::new(String::new());
let mut t_114: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_115: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_116: Arc<String> = Arc::new(String::new());
let mut t_117: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_118: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: u8 = 0u8;
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_123: u8 = 0u8;
let mut t_124: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut v_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_128: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut v_129: Arc<String> = Arc::new(String::new());
let mut t_130: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_132: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_133: Arc<String> = Arc::new(String::new());
let mut t_134: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_135: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_136: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_138: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_139: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_140: Arc<String> = Arc::new(String::new());
let mut t_141: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_142: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_143: Arc<String> = Arc::new(String::new());
let mut t_144: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_145: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: u8 = 0u8;
let mut t_148: Tstd_Tuple2_9bdd9158 = Tstd_Tuple2_9bdd9158::__nm_zero();
let mut v_149: i64 = 0i64;
let mut t_150: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_151: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_152: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_153: Arc<String> = Arc::new(String::new());
let mut t_154: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_155: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: u8 = 0u8;
let mut t_158: Tstd_Tuple2_9bdd9158 = Tstd_Tuple2_9bdd9158::__nm_zero();
let mut v_159: i64 = 0i64;
let mut t_160: u8 = 0u8;
let mut t_161: Big = Big::default();
let mut t_162: u64 = 0u64;
let mut t_163: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_164: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_165: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_166: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_167: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_168: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_169: Arc<String> = Arc::new(String::new());
let mut t_170: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_171: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: u8 = 0u8;
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_176: u8 = 0u8;
let mut t_177: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_178: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_181: u8 = 0u8;
let mut t_182: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_183: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_184: Arc<String> = Arc::new(String::new());
let mut t_185: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_186: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_187: Arc<String> = Arc::new(String::new());
let mut t_188: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_189: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_190: Arc<String> = Arc::new(String::new());
let mut t_191: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_192: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: u8 = 0u8;
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_197: u8 = 0u8;
let mut t_198: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_199: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_200: Arc<String> = Arc::new(String::new());
let mut t_201: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_202: u8 = 0u8;
let mut t_203: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_204: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_205: Arc<String> = Arc::new(String::new());
let mut t_206: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_207: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_208: Arc<String> = Arc::new(String::new());
let mut t_209: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_210: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_211: Arc<String> = Arc::new(String::new());
let mut t_212: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_213: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: u8 = 0u8;
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_218: u8 = 0u8;
let mut t_219: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_220: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_223: u8 = 0u8;
let mut t_224: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_225: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_226: Arc<String> = Arc::new(String::new());
let mut t_227: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_228: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_229: Arc<String> = Arc::new(String::new());
let mut t_230: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_231: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_232: Arc<String> = Arc::new(String::new());
let mut t_233: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_234: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: u8 = 0u8;
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_239: u8 = 0u8;
let mut t_240: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_241: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_244: u8 = 0u8;
let mut t_245: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_246: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_249: u8 = 0u8;
let mut t_250: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_251: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_252: Arc<String> = Arc::new(String::new());
let mut t_253: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_254: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_255: Arc<String> = Arc::new(String::new());
let mut t_256: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_257: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_258: Arc<String> = Arc::new(String::new());
let mut t_259: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_260: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_261: Arc<String> = Arc::new(String::new());
let mut t_262: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_263: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_264: Arc<String> = Arc::new(String::new());
let mut t_265: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_266: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: u8 = 0u8;
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_271: u8 = 0u8;
let mut t_272: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_273: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_274: Arc<String> = Arc::new(String::new());
let mut t_275: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_276: u8 = 0u8;
let mut t_277: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_278: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_281: u8 = 0u8;
let mut t_282: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_283: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_284: Arc<String> = Arc::new(String::new());
let mut t_285: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_286: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_287: Arc<String> = Arc::new(String::new());
let mut t_288: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_289: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_290: Arc<String> = Arc::new(String::new());
let mut t_291: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_292: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_293: Arc<String> = Arc::new(String::new());
let mut t_294: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_295: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_296: Arc<String> = Arc::new(String::new());
let mut t_297: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_298: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: u8 = 0u8;
let mut t_301: Arc<String> = Arc::new(String::new());
let mut t_302: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_303: u8 = 0u8;
let mut t_304: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_305: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_306: Arc<String> = Arc::new(String::new());
let mut t_307: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_308: u8 = 0u8;
let mut t_309: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_310: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_311: Arc<String> = Arc::new(String::new());
let mut t_312: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_313: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_314: Arc<String> = Arc::new(String::new());
let mut t_315: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_316: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_317: Arc<String> = Arc::new(String::new());
let mut t_318: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_319: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_320: Arc<String> = Arc::new(String::new());
let mut t_321: u8 = 0u8;
let mut t_322: Arc<String> = Arc::new(String::new());
let mut t_323: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_324: u8 = 0u8;
let mut t_325: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_326: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_327: Arc<String> = Arc::new(String::new());
let mut t_328: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_329: u8 = 0u8;
let mut t_330: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_331: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_332: Arc<String> = Arc::new(String::new());
let mut t_333: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_334: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_335: Arc<String> = Arc::new(String::new());
let mut t_336: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_337: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_338: Arc<String> = Arc::new(String::new());
let mut t_339: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_340: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_341: Arc<String> = Arc::new(String::new());
let mut t_342: u8 = 0u8;
let mut t_343: Arc<String> = Arc::new(String::new());
let mut t_344: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_345: u8 = 0u8;
let mut t_346: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_347: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_348: Arc<String> = Arc::new(String::new());
let mut t_349: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_350: u8 = 0u8;
let mut t_351: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_352: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_353: Arc<String> = Arc::new(String::new());
let mut t_354: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_355: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_356: Arc<String> = Arc::new(String::new());
let mut t_357: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_358: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_359: Arc<String> = Arc::new(String::new());
let mut t_360: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_361: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_362: Arc<String> = Arc::new(String::new());
let mut t_363: u8 = 0u8;
let mut t_364: Arc<String> = Arc::new(String::new());
let mut t_365: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_366: u8 = 0u8;
let mut t_367: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_368: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_369: Arc<String> = Arc::new(String::new());
let mut t_370: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_371: u8 = 0u8;
let mut t_372: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_373: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_374: Arc<String> = Arc::new(String::new());
let mut t_375: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_376: u8 = 0u8;
let mut t_377: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_378: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_379: Arc<String> = Arc::new(String::new());
let mut t_380: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_381: u8 = 0u8;
let mut t_382: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_383: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_384: Arc<String> = Arc::new(String::new());
let mut t_385: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_386: u8 = 0u8;
let mut t_387: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_388: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_389: Arc<String> = Arc::new(String::new());
let mut t_390: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_391: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_392: Arc<String> = Arc::new(String::new());
let mut t_393: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_394: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_395: Arc<String> = Arc::new(String::new());
let mut t_396: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_397: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_398: Arc<String> = Arc::new(String::new());
let mut t_399: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_400: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_401: Arc<String> = Arc::new(String::new());
let mut t_402: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_403: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_404: Arc<String> = Arc::new(String::new());
let mut t_405: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_406: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_407: Arc<String> = Arc::new(String::new());
let mut t_408: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_409: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_410: Arc<String> = Arc::new(String::new());
let mut t_411: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_412: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_413: Arc<String> = Arc::new(String::new());
let mut t_414: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_415: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_416: Arc<String> = Arc::new(String::new());
let mut t_417: u8 = 0u8;
let mut t_418: Arc<String> = Arc::new(String::new());
let mut t_419: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_420: u8 = 0u8;
let mut t_421: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_422: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_423: Arc<String> = Arc::new(String::new());
let mut t_424: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_425: u8 = 0u8;
let mut t_426: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_427: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_428: Arc<String> = Arc::new(String::new());
let mut t_429: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_430: u8 = 0u8;
let mut t_431: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_432: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_433: Arc<String> = Arc::new(String::new());
let mut t_434: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_435: u8 = 0u8;
let mut t_436: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_437: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_438: Arc<String> = Arc::new(String::new());
let mut t_439: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_440: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_441: Arc<String> = Arc::new(String::new());
let mut t_442: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_443: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_444: Arc<String> = Arc::new(String::new());
let mut t_445: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_446: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_447: Arc<String> = Arc::new(String::new());
let mut t_448: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_449: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_450: Arc<String> = Arc::new(String::new());
let mut t_451: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_452: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_453: Arc<String> = Arc::new(String::new());
let mut t_454: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_455: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_456: Arc<String> = Arc::new(String::new());
let mut t_457: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_458: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_459: Arc<String> = Arc::new(String::new());
let mut t_460: u8 = 0u8;
let mut t_461: Arc<String> = Arc::new(String::new());
let mut t_462: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_463: u8 = 0u8;
let mut t_464: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_465: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_466: Arc<String> = Arc::new(String::new());
let mut t_467: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_468: u8 = 0u8;
let mut t_469: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_470: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_471: Arc<String> = Arc::new(String::new());
let mut t_472: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_473: u8 = 0u8;
let mut t_474: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_475: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_476: Arc<String> = Arc::new(String::new());
let mut t_477: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_478: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_479: Arc<String> = Arc::new(String::new());
let mut t_480: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_481: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_482: Arc<String> = Arc::new(String::new());
let mut t_483: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_484: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_485: Arc<String> = Arc::new(String::new());
let mut t_486: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_487: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_488: Arc<String> = Arc::new(String::new());
let mut t_489: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_490: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_491: Arc<String> = Arc::new(String::new());
let mut t_492: u8 = 0u8;
let mut t_493: Arc<String> = Arc::new(String::new());
let mut t_494: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_495: u8 = 0u8;
let mut t_496: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_497: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_498: Arc<String> = Arc::new(String::new());
let mut t_499: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_500: u8 = 0u8;
let mut t_501: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut t_502: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_503: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_504: Arc<String> = Arc::new(String::new());
let mut t_505: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_506: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_507: Arc<String> = Arc::new(String::new());
let mut t_508: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_509: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_510: Arc<String> = Arc::new(String::new());
let mut t_511: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_512: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_513: Arc<String> = Arc::new(String::new());
let mut t_514: u8 = 0u8;
let mut t_515: Arc<String> = Arc::new(String::new());
let mut t_516: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_517: u8 = 0u8;
let mut t_518: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_519: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_520: Arc<String> = Arc::new(String::new());
let mut t_521: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_522: u8 = 0u8;
let mut t_523: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut t_524: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_525: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_526: Arc<String> = Arc::new(String::new());
let mut t_527: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_528: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_529: Arc<String> = Arc::new(String::new());
let mut t_530: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_531: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_532: Arc<String> = Arc::new(String::new());
let mut t_533: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_534: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_535: Arc<String> = Arc::new(String::new());
let mut t_536: u8 = 0u8;
let mut t_537: Arc<String> = Arc::new(String::new());
let mut t_538: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_539: u8 = 0u8;
let mut t_540: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_541: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_542: Arc<String> = Arc::new(String::new());
let mut t_543: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_544: u8 = 0u8;
let mut t_545: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut t_546: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_547: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_548: Arc<String> = Arc::new(String::new());
let mut t_549: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_550: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_551: Arc<String> = Arc::new(String::new());
let mut t_552: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_553: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_554: Arc<String> = Arc::new(String::new());
let mut t_555: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_556: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_557: Arc<String> = Arc::new(String::new());
let mut t_558: u8 = 0u8;
let mut t_559: Arc<String> = Arc::new(String::new());
let mut t_560: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_561: u8 = 0u8;
let mut t_562: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_563: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_564: Arc<String> = Arc::new(String::new());
let mut t_565: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_566: u8 = 0u8;
let mut t_567: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_568: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_569: Arc<String> = Arc::new(String::new());
let mut t_570: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_571: u8 = 0u8;
let mut t_572: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_573: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_574: Arc<String> = Arc::new(String::new());
let mut t_575: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_576: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_577: Arc<String> = Arc::new(String::new());
let mut t_578: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_579: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_580: Arc<String> = Arc::new(String::new());
let mut t_581: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_582: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_583: Arc<String> = Arc::new(String::new());
let mut t_584: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_585: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_586: Arc<String> = Arc::new(String::new());
let mut t_587: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_588: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_589: Arc<String> = Arc::new(String::new());
let mut t_590: u8 = 0u8;
let mut t_591: Arc<String> = Arc::new(String::new());
let mut t_592: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_593: u8 = 0u8;
let mut t_594: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_595: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_596: Arc<String> = Arc::new(String::new());
let mut t_597: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_598: u8 = 0u8;
let mut t_599: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_600: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_601: Arc<String> = Arc::new(String::new());
let mut t_602: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_603: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_604: Arc<String> = Arc::new(String::new());
let mut t_605: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_606: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_607: Arc<String> = Arc::new(String::new());
let mut t_608: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_609: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_610: Arc<String> = Arc::new(String::new());
let mut t_611: Arc<String> = Arc::new(String::new());
let mut t_612: Arc<String> = Arc::new(String::new());
let mut t_613: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_614: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_615: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_616: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_617: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_618: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_619: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_620: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_621: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_622: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_623: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_624: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_625: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_626: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_627: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_628: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_629: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_630: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_631: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_632: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_633: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_634: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_635: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_636: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_637: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_638: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_639: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_640: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_641: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_642: i64 = 0i64;
let mut t_643: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_644: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_645: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_646: Arc<String> = Arc::new(String::new());
let mut t_647: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_648: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_649: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_650: Arc<String> = Arc::new(String::new());
let mut t_651: Arc<String> = Arc::new(String::new());
let mut t_652: u8 = 0u8;
let mut t_653: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_654: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_655: Arc<String> = Arc::new(String::new());
let mut t_656: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_657: u8 = 0u8;
let mut t_658: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_659: Arc<String> = Arc::new(String::new());
let mut t_660: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_661: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_662: Arc<String> = Arc::new(String::new());
let mut t_663: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_664: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_665: Arc<String> = Arc::new(String::new());
let mut t_666: u8 = 0u8;
let mut t_667: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_668: Arc<String> = Arc::new(String::new());
let mut t_669: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>);
let mut t_670: Arc<String> = Arc::new(String::new());
let mut t_671: Arc<String> = Arc::new(String::new());
let mut t_672: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_673: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_674: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_675: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_676: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b(a0);
{ let __nm_s = t_0.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
t_1 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k95bf7620();
t_2 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_3 = k_strata_kernel_debug_option_ebf99868_u(t_2, t_0.f_0);
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_4)) };
r_676 = Tstd_Tuple2_47d36745 { f_0: t_5, f_1: t_0.f_1 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_6 = __f0.clone();
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_7 = __f0;
t_8 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke29ae64c();
t_9 = __nm_seq(&*{v_7.clone()}, &*{t_8});
if (t_9) != 0 {
t_10 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k13234440();
r_641 = Tstd_Tuple2_47d36745 { f_0: t_10, f_1: t_0.f_1 };
} else {
t_11 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kfa0b071d();
t_12 = __nm_seq(&*{v_7.clone()}, &*{t_11});
if (t_12) != 0 {
t_13 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0();
r_640 = Tstd_Tuple2_47d36745 { f_0: t_13, f_1: t_0.f_1 };
} else {
t_14 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k928af437();
t_15 = __nm_seq(&*{v_7.clone()}, &*{t_14});
if (t_15) != 0 {
t_16 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k96f8d6b1();
r_639 = Tstd_Tuple2_47d36745 { f_0: t_16, f_1: t_0.f_1 };
} else {
t_17 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1c42777();
t_18 = __nm_seq(&*{v_7.clone()}, &*{t_17});
if (t_18) != 0 {
t_19 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_20 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_19);
{ let __nm_s = t_20.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_21 = __f0;
t_22 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_20.f_1);
{ let __nm_s = t_22.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_23 = __f0;
t_24 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(v_23)) };
t_25 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_24)) };
r_28 = Tstd_Tuple2_47d36745 { f_0: t_25, f_1: t_22.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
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
} else {
t_32 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ka2b0ab6d();
t_33 = __nm_seq(&*{v_7.clone()}, &*{t_32});
if (t_33) != 0 {
t_34 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke934a64a();
r_637 = Tstd_Tuple2_47d36745 { f_0: t_34, f_1: t_0.f_1 };
} else {
t_35 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k5fe675f6();
t_36 = __nm_seq(&*{v_7.clone()}, &*{t_35});
if (t_36) != 0 {
t_37 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3af82620();
r_636 = Tstd_Tuple2_47d36745 { f_0: t_37, f_1: t_0.f_1 };
} else {
t_38 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k30e1ac08();
t_39 = __nm_seq(&*{v_7.clone()}, &*{t_38});
if (t_39) != 0 {
t_40 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_41 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_40);
{ let __nm_s = t_41.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_42 = __f0;
t_43 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_41.f_1);
{ let __nm_s = t_43.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_44 = __f0;
t_45 = k_strata_kernel_model_RoleId_new_e9c8ab63(v_44);
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
v_46 = __f0;
t_47 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_48 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_43.f_1, t_47);
{ let __nm_s = t_48.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_49 = __f0;
t_50 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C6(v_46)) };
t_51 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_50)) };
r_54 = Tstd_Tuple2_47d36745 { f_0: t_51, f_1: t_48.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_65 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1c50165();
t_66 = __nm_seq(&*{v_7.clone()}, &*{t_65});
if (t_66) != 0 {
t_67 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_68 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_67);
{ let __nm_s = t_68.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_69 = __f0;
t_70 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_68.f_1);
{ let __nm_s = t_70.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_71 = __f0;
t_72 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_73 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_70.f_1, t_72);
if (t_73.f_0) != 0 {
t_74 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_73.f_1);
{ let __nm_s = t_74.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_75 = __f0;
t_76 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k79e27e08();
t_77 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(t_76, v_71, v_75)) };
t_78 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_77)) };
r_81 = Tstd_Tuple2_47d36745 { f_0: t_78, f_1: t_74.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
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
t_82 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k79e27e08();
t_83 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_82, v_71)) };
t_84 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_83)) };
r_85 = Tstd_Tuple2_47d36745 { f_0: t_84, f_1: t_73.f_1 };
}
r_88 = r_85;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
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
} else {
t_92 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kab978e00();
t_93 = __nm_seq(&*{v_7.clone()}, &*{t_92});
if (t_93) != 0 {
t_94 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_95 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_94);
{ let __nm_s = t_95.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_96 = __f0;
t_97 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_95.f_1);
{ let __nm_s = t_97.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_98 = __f0;
t_99 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_100 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_97.f_1, t_99);
if (t_100.f_0) != 0 {
t_101 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_100.f_1);
{ let __nm_s = t_101.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_102 = __f0;
t_103 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf77b4c49();
t_104 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(t_103, v_98, v_102)) };
t_105 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_104)) };
r_108 = Tstd_Tuple2_47d36745 { f_0: t_105, f_1: t_101.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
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
t_109 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf77b4c49();
t_110 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_109, v_98)) };
t_111 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_110)) };
r_112 = Tstd_Tuple2_47d36745 { f_0: t_111, f_1: t_100.f_1 };
}
r_115 = r_112;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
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
} else {
t_119 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ked15bd0c();
t_120 = __nm_seq(&*{v_7.clone()}, &*{t_119});
if (t_120) != 0 {
t_121 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_122 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_121);
{ let __nm_s = t_122.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_123 = __f0;
t_124 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_122.f_1);
{ let __nm_s = t_124.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_125 = __f0;
t_126 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc285e26e();
t_127 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_124.f_1, t_126);
if (t_127.f_0) != 0 {
t_128 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b(t_127.f_1);
{ let __nm_s = t_128.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_129 = __f0;
t_130 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k7ed58159();
t_131 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(t_130, v_125, v_129)) };
t_132 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_131)) };
r_135 = Tstd_Tuple2_47d36745 { f_0: t_132, f_1: t_128.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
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
t_136 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k7ed58159();
t_137 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_136, v_125)) };
t_138 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_137)) };
r_139 = Tstd_Tuple2_47d36745 { f_0: t_138, f_1: t_127.f_1 };
}
r_142 = r_139;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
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
} else {
t_146 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k8c6c34ff();
t_147 = __nm_seq(&*{v_7.clone()}, &*{t_146});
if (t_147) != 0 {
t_148 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f(t_0.f_1);
{ let __nm_s = t_148.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
v_149 = __f0;
t_150 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_149)) };
t_151 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_150)) };
t_152 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_151)) };
r_155 = Tstd_Tuple2_47d36745 { f_0: t_152, f_1: t_148.f_1 };
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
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
t_156 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k30038147();
t_157 = __nm_seq(&*{v_7.clone()}, &*{t_156});
if (t_157) != 0 {
t_158 = k_strata_kernel_model_core_tenant_rule_lan_68fb1f7f(t_0.f_1);
{ let __nm_s = t_158.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
v_159 = __f0;
t_160 = (((v_159) >= ((0u64 as i64))) as u8);
if (t_160) != 0 {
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
t_167 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd00c1bd0();
r_168 = Tstd_Tuple2_47d36745 { f_0: t_167, f_1: t_158.f_1 };
}
r_171 = r_168;
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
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
} else {
t_172 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kf4526660();
t_173 = __nm_seq(&*{v_7.clone()}, &*{t_172});
if (t_173) != 0 {
t_174 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_175 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_174);
{ let __nm_s = t_175.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_176 = __f0;
t_177 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_175.f_1);
{ let __nm_s = t_177.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_178 = __f0;
t_179 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_180 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_177.f_1, t_179);
{ let __nm_s = t_180.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_181 = __f0;
t_182 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_178)) };
t_183 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_182)) };
r_186 = Tstd_Tuple2_47d36745 { f_0: t_183, f_1: t_180.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_193 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kc1758a17();
t_194 = __nm_seq(&*{v_7.clone()}, &*{t_193});
if (t_194) != 0 {
t_195 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_196 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_195);
{ let __nm_s = t_196.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_197 = __f0;
t_198 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_196.f_1);
{ let __nm_s = t_198.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_199 = __f0;
t_200 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_201 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_198.f_1, t_200);
{ let __nm_s = t_201.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_202 = __f0;
t_203 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_199)) };
t_204 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_203)) };
r_207 = Tstd_Tuple2_47d36745 { f_0: t_204, f_1: t_201.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_214 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd76d88a6();
t_215 = __nm_seq(&*{v_7.clone()}, &*{t_214});
if (t_215) != 0 {
t_216 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_217 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_216);
{ let __nm_s = t_217.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_218 = __f0;
t_219 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_217.f_1);
{ let __nm_s = t_219.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_220 = __f0;
t_221 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_222 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_219.f_1, t_221);
{ let __nm_s = t_222.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_223 = __f0;
t_224 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_220)) };
t_225 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_224)) };
r_228 = Tstd_Tuple2_47d36745 { f_0: t_225, f_1: t_222.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_235 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k62a1a53e();
t_236 = __nm_seq(&*{v_7.clone()}, &*{t_235});
if (t_236) != 0 {
t_237 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_238 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_237);
{ let __nm_s = t_238.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_239 = __f0;
t_240 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_238.f_1);
{ let __nm_s = t_240.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_241 = __f0;
t_242 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_243 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_240.f_1, t_242);
{ let __nm_s = t_243.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_244 = __f0;
t_245 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_243.f_1);
{ let __nm_s = t_245.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_246 = __f0;
t_247 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_248 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_245.f_1, t_247);
{ let __nm_s = t_248.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_249 = __f0;
t_250 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_241, v_246)) };
t_251 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_250)) };
r_254 = Tstd_Tuple2_47d36745 { f_0: t_251, f_1: t_248.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_267 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kb0f2fc49();
t_268 = __nm_seq(&*{v_7.clone()}, &*{t_267});
if (t_268) != 0 {
t_269 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_270 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_269);
{ let __nm_s = t_270.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_271 = __f0;
t_272 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_270.f_1);
{ let __nm_s = t_272.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_273 = __f0;
t_274 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_275 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_272.f_1, t_274);
{ let __nm_s = t_275.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_276 = __f0;
t_277 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_275.f_1);
{ let __nm_s = t_277.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_278 = __f0;
t_279 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_280 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_277.f_1, t_279);
{ let __nm_s = t_280.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_281 = __f0;
t_282 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_273, v_278)) };
t_283 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_282)) };
r_286 = Tstd_Tuple2_47d36745 { f_0: t_283, f_1: t_280.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_299 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kd2fbf848();
t_300 = __nm_seq(&*{v_7.clone()}, &*{t_299});
if (t_300) != 0 {
t_301 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_302 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_301);
{ let __nm_s = t_302.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_303 = __f0;
t_304 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_302.f_1);
{ let __nm_s = t_304.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_305 = __f0;
t_306 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_307 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_304.f_1, t_306);
{ let __nm_s = t_307.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_308 = __f0;
t_309 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_305)) };
t_310 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_309)) };
r_313 = Tstd_Tuple2_47d36745 { f_0: t_310, f_1: t_307.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_320 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kb257fb80();
t_321 = __nm_seq(&*{v_7.clone()}, &*{t_320});
if (t_321) != 0 {
t_322 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_323 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_322);
{ let __nm_s = t_323.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_324 = __f0;
t_325 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_323.f_1);
{ let __nm_s = t_325.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_326 = __f0;
t_327 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_328 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_325.f_1, t_327);
{ let __nm_s = t_328.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_329 = __f0;
t_330 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_326)) };
t_331 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_330)) };
r_334 = Tstd_Tuple2_47d36745 { f_0: t_331, f_1: t_328.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_341 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6f083358();
t_342 = __nm_seq(&*{v_7.clone()}, &*{t_341});
if (t_342) != 0 {
t_343 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_344 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_343);
{ let __nm_s = t_344.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_345 = __f0;
t_346 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_344.f_1);
{ let __nm_s = t_346.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_347 = __f0;
t_348 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_349 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_346.f_1, t_348);
{ let __nm_s = t_349.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_350 = __f0;
t_351 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_347)) };
t_352 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_351)) };
r_355 = Tstd_Tuple2_47d36745 { f_0: t_352, f_1: t_349.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_362 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdfb65211();
t_363 = __nm_seq(&*{v_7.clone()}, &*{t_362});
if (t_363) != 0 {
t_364 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_365 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_364);
{ let __nm_s = t_365.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_366 = __f0;
t_367 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_365.f_1);
{ let __nm_s = t_367.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_368 = __f0;
t_369 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_370 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_367.f_1, t_369);
{ let __nm_s = t_370.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_371 = __f0;
t_372 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_370.f_1);
{ let __nm_s = t_372.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_373 = __f0;
t_374 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_375 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_372.f_1, t_374);
{ let __nm_s = t_375.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_376 = __f0;
t_377 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_375.f_1);
{ let __nm_s = t_377.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_378 = __f0;
t_379 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_380 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_377.f_1, t_379);
{ let __nm_s = t_380.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_381 = __f0;
t_382 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_380.f_1);
{ let __nm_s = t_382.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_383 = __f0;
t_384 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_385 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_382.f_1, t_384);
{ let __nm_s = t_385.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_386 = __f0;
t_387 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_368, v_373, v_378, v_383)) };
t_388 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_387)) };
r_391 = Tstd_Tuple2_47d36745 { f_0: t_388, f_1: t_385.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_416 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ke574092f();
t_417 = __nm_seq(&*{v_7.clone()}, &*{t_416});
if (t_417) != 0 {
t_418 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_419 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_418);
{ let __nm_s = t_419.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_420 = __f0;
t_421 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_419.f_1);
{ let __nm_s = t_421.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_422 = __f0;
t_423 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_424 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_421.f_1, t_423);
{ let __nm_s = t_424.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_425 = __f0;
t_426 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_424.f_1);
{ let __nm_s = t_426.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_427 = __f0;
t_428 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_429 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_426.f_1, t_428);
{ let __nm_s = t_429.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_430 = __f0;
t_431 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_429.f_1);
{ let __nm_s = t_431.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_432 = __f0;
t_433 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_434 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_431.f_1, t_433);
{ let __nm_s = t_434.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_435 = __f0;
t_436 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_422, v_427, v_432)) };
t_437 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_436)) };
r_440 = Tstd_Tuple2_47d36745 { f_0: t_437, f_1: t_434.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_459 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_ka4a6896b();
t_460 = __nm_seq(&*{v_7.clone()}, &*{t_459});
if (t_460) != 0 {
t_461 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_462 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_461);
{ let __nm_s = t_462.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_463 = __f0;
t_464 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_462.f_1);
{ let __nm_s = t_464.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_465 = __f0;
t_466 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_467 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_464.f_1, t_466);
{ let __nm_s = t_467.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_468 = __f0;
t_469 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_467.f_1);
{ let __nm_s = t_469.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_470 = __f0;
t_471 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_472 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_469.f_1, t_471);
{ let __nm_s = t_472.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_473 = __f0;
t_474 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_465, v_470)) };
t_475 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_474)) };
r_478 = Tstd_Tuple2_47d36745 { f_0: t_475, f_1: t_472.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_491 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k1eaf092a();
t_492 = __nm_seq(&*{v_7.clone()}, &*{t_491});
if (t_492) != 0 {
t_493 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_494 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_493);
{ let __nm_s = t_494.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_495 = __f0;
t_496 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_494.f_1);
{ let __nm_s = t_496.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_497 = __f0;
t_498 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_499 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_496.f_1, t_498);
{ let __nm_s = t_499.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_500 = __f0;
t_501 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k2e2e8ec2();
t_502 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(t_501, v_497)) };
t_503 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_502)) };
r_506 = Tstd_Tuple2_47d36745 { f_0: t_503, f_1: t_499.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_513 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3865cb5f();
t_514 = __nm_seq(&*{v_7.clone()}, &*{t_513});
if (t_514) != 0 {
t_515 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_516 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_515);
{ let __nm_s = t_516.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_517 = __f0;
t_518 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_516.f_1);
{ let __nm_s = t_518.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_519 = __f0;
t_520 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_521 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_518.f_1, t_520);
{ let __nm_s = t_521.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_522 = __f0;
t_523 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k8f6ad657();
t_524 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(t_523, v_519)) };
t_525 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_524)) };
r_528 = Tstd_Tuple2_47d36745 { f_0: t_525, f_1: t_521.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
} else {
t_535 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k57578c1a();
t_536 = __nm_seq(&*{v_7.clone()}, &*{t_535});
if (t_536) != 0 {
t_537 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_538 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_537);
{ let __nm_s = t_538.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_539 = __f0;
t_540 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_538.f_1);
{ let __nm_s = t_540.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_541 = __f0;
t_542 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_543 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_540.f_1, t_542);
{ let __nm_s = t_543.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_544 = __f0;
t_545 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kbbb5bea7();
t_546 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(t_545, v_541)) };
t_547 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_546)) };
r_550 = Tstd_Tuple2_47d36745 { f_0: t_547, f_1: t_543.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
t_557 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k3db37e09();
t_558 = __nm_seq(&*{v_7.clone()}, &*{t_557});
if (t_558) != 0 {
t_559 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_560 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_559);
{ let __nm_s = t_560.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_561 = __f0;
t_562 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_560.f_1);
{ let __nm_s = t_562.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_563 = __f0;
t_564 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k51512f42();
t_565 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_562.f_1, t_564);
{ let __nm_s = t_565.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_566 = __f0;
t_567 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_565.f_1);
{ let __nm_s = t_567.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_568 = __f0;
t_569 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_570 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_567.f_1, t_569);
{ let __nm_s = t_570.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_571 = __f0;
t_572 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_563, v_568)) };
t_573 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_572)) };
r_576 = Tstd_Tuple2_47d36745 { f_0: t_573, f_1: t_570.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
t_589 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k5b591ff2();
t_590 = __nm_seq(&*{v_7.clone()}, &*{t_589});
if (t_590) != 0 {
t_591 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_592 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_0.f_1, t_591);
{ let __nm_s = t_592.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_593 = __f0;
t_594 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_592.f_1);
{ let __nm_s = t_594.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_595 = __f0;
t_596 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_597 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_594.f_1, t_596);
{ let __nm_s = t_597.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_598 = __f0;
t_599 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C26(v_595)) };
t_600 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_599)) };
r_603 = Tstd_Tuple2_47d36745 { f_0: t_600, f_1: t_597.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
}
r_618 = r_617;
}
r_619 = r_618;
}
r_620 = r_619;
}
r_621 = r_620;
}
r_622 = r_621;
}
r_623 = r_622;
}
r_624 = r_623;
}
r_625 = r_624;
}
r_626 = r_625;
}
r_627 = r_626;
}
r_628 = r_627;
}
r_629 = r_628;
}
r_630 = r_629;
}
r_631 = r_630;
}
r_632 = r_631;
}
r_633 = r_632;
}
r_634 = r_633;
}
r_635 = r_634;
}
r_636 = r_635;
}
r_637 = r_636;
}
r_638 = r_637;
}
r_639 = r_638;
}
r_640 = r_639;
}
r_641 = r_640;
}
r_675 = r_641;
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_642 = __f0;
t_643 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_642)) };
t_644 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_643)) };
t_645 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_644)) };
r_675 = Tstd_Tuple2_47d36745 { f_0: t_645, f_1: t_0.f_1 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_646 = __f0;
t_647 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_646)) };
t_648 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_647)) };
t_649 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_648)) };
r_675 = Tstd_Tuple2_47d36745 { f_0: t_649, f_1: t_0.f_1 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_650 = __f0;
t_651 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k6dddd3ef();
t_652 = __nm_seq(&*{v_650.clone()}, &*{t_651});
if (t_652) != 0 {
t_653 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7(t_0.f_1);
{ let __nm_s = t_653.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_654 = __f0;
t_655 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k70f07ccb();
t_656 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_653.f_1, t_655);
{ let __nm_s = t_656.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_657 = __f0;
t_658 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_654)) };
r_661 = Tstd_Tuple2_47d36745 { f_0: t_658, f_1: t_656.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
t_665 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_k03ae181c();
t_666 = __nm_seq(&*{v_650}, &*{t_665});
if (t_666) != 0 {
t_667 = k_strata_kernel_model_core_tenant_rule_lan_941e3562_kdb2195ab();
r_673 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u(t_667, t_0.f_1);
} else {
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
}
_ => {
__nm_trap();
}
}
}
r_676 = r_675;
}
_ => {
__nm_trap();
}
}
}
return r_676;
}

fn k_strata_kernel_model_core_tenant_rule_lan_941e3562_k00ac63e0__nm_init() -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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
let mut t_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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
let mut t_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_99b29a62(mut a0: i64) -> Tstrata_types_Result_bbb79185 {
let mut x_0: Big = Big::default();
let mut t_1: i64 = 0i64;
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut r_7: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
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
let mut t_0: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
t_0 = Tstrata_types_EvalError { f_0: Arc::new(String::from("integer-overflow")) };
return Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368() -> Tstrata_types_Result_bbb79185 { __nm_konst(14561297873858918517u64, "k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368", k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_9b46794f(mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_bf59562b {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: u8 = 0u8;
let mut v_2: i64 = 0i64;
let mut v_3: Arc<String> = Arc::new(String::new());
let mut v_4: i64 = 0i64;
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_7: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_8: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: Arc<String> = Arc::new(String::new());
let mut v_13: Arc<String> = Arc::new(String::new());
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_7 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1 = __f0;
r_7 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_2 = __f0;
r_7 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_3 = __f0;
r_7 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_3)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_4 = __f0;
r_7 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_5 = __f0;
r_7 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_6 = __f0;
r_7 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
_ => {
__nm_trap();
}
}
}
r_50 = r_7;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_13 = __f0;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C4 => {
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C5 => {
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_14 = __f0;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_15 = __f0;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_16 = __f0;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_17 = __f0;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_23 = __f0;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_24 = __f0;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_25 = __f0;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_26 = __f0;
v_27 = __f1;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_30 = __f0;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_31 = __f0;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_32 = __f0;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
v_36 = __f3;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_40 = __f0;
v_41 = __f1;
v_42 = __f2;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_45 = __f0;
v_46 = __f1;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_47 = __f0;
v_48 = __f1;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_49 = __f0;
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
_ => {
__nm_trap();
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstd_Tuple2_39acfd07 = Tstd_Tuple2_39acfd07::__nm_zero();
let mut v_10: u8 = 0u8;
let mut t_11: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_15: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_21: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_22: Arc<String> = Arc::new(String::new());
let mut v_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_41: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_51: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_56: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_61: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_131: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_133: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_138: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_139: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_144: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_145: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_151: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_156: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_161: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_162: Arc<String> = Arc::new(String::new());
let mut t_163: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_164: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_165: Arc<String> = Arc::new(String::new());
let mut t_166: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_167: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_168: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_169: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_170: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_171: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_172: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_178: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_179: Arc<String> = Arc::new(String::new());
let mut v_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_198: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_203: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_208: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut t_212: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_213: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_218: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_219: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_220: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Arc<String> = Arc::new(String::new());
let mut t_223: Arc<String> = Arc::new(String::new());
let mut t_224: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_225: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_226: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_227: Arc<String> = Arc::new(String::new());
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_231: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_236: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_241: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_246: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_247: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut t_251: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_252: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_253: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<String> = Arc::new(String::new());
let mut t_256: Arc<String> = Arc::new(String::new());
let mut t_257: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_258: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_263: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_268: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_273: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_274: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_275: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_276: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_281: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_282: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_283: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_284: Arc<String> = Arc::new(String::new());
let mut t_285: Arc<String> = Arc::new(String::new());
let mut t_286: Arc<String> = Arc::new(String::new());
let mut t_287: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_288: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_289: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_290: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Arc<String> = Arc::new(String::new());
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_295: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_296: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_301: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_302: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: Arc<String> = Arc::new(String::new());
let mut t_305: Arc<String> = Arc::new(String::new());
let mut t_306: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_307: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_308: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Arc<String> = Arc::new(String::new());
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_313: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_314: Arc<String> = Arc::new(String::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_318: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_319: Arc<String> = Arc::new(String::new());
let mut t_320: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_321: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_322: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_323: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.primary/loop0");
t_0 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k04d61ad3();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a1, t_0);
if (t_1.f_0) != 0 {
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(a0)) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_2)) };
t_4 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_3)) };
r_323 = Tstd_Tuple2_47d36745 { f_0: t_4, f_1: t_1.f_1 };
} else {
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
t_7 = __nm_blt(t_5, t_6);
if (t_7) != 0 {
t_8 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k74dfebe9();
t_9 = k_strata_kernel_model_core_tenant_rule_lan_74a1701d_u(t_1.f_1, t_8);
{ let __nm_s = t_9.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(t_9.f_1);
{ let __nm_s = t_11.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_12 = __f0;
{ let __nm_s = v_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_13 = __f0.clone();
t_14 = { let mut __t = a0; let __v = v_13; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.primary/loop0", &mut __t, __v); __t };
tcp_a0 = t_14;
tcp_a1 = t_11.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
t_17 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_18 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_19)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_20, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
v_23 = __f2.clone();
t_24 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_25 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_26)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_27, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_28 = __f0.clone();
t_29 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_30 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_31)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_32, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C4 => {
t_33 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_34 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_35)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_36, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C5 => {
t_37 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_38 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_39)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_40, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_41 = __f0.clone();
t_42 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_43 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_44)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_45, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_46 = __f0.clone();
t_47 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_48 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_49)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_50, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_53 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_54)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_55, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_56 = __f0.clone();
t_57 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_58 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_59)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_60, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
v_63 = __f2.clone();
t_64 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_65 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_66)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_67, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
t_70 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_71 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_72)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_73, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_74 = __f0.clone();
t_75 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_76 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_77 = __nm_cat(t_75, &*{t_76});
t_78 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_77)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_78, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_79 = __f0.clone();
t_80 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_81 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_82 = __nm_cat(t_80, &*{t_81});
t_83 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_82)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_83, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_84 = __f0.clone();
t_85 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_86 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_87)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_88, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
t_91 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_92 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_93)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_94, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
t_97 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_98 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_99)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_100, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_101 = __f0.clone();
t_102 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_103 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_104)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_105, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_106 = __f0.clone();
t_107 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_108 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_109)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_110, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_111 = __f0.clone();
t_112 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_113 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_114)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_115, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_116 = __f0.clone();
v_117 = __f1.clone();
v_118 = __f2.clone();
v_119 = __f3.clone();
t_120 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_121 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_122 = __nm_cat(t_120, &*{t_121});
t_123 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_122)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_123, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_124 = __f0.clone();
v_125 = __f1.clone();
v_126 = __f2.clone();
t_127 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_128 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_129 = __nm_cat(t_127, &*{t_128});
t_130 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_129)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_130, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_131 = __f0.clone();
v_132 = __f1.clone();
v_133 = __f2.clone();
t_134 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_135 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_136 = __nm_cat(t_134, &*{t_135});
t_137 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_136)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_137, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
t_140 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_141 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_142 = __nm_cat(t_140, &*{t_141});
t_143 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_142)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_143, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_144 = __f0.clone();
v_145 = __f1.clone();
t_146 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_147 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_148 = __nm_cat(t_146, &*{t_147});
t_149 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_148)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_149, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_150 = __f0.clone();
v_151 = __f1.clone();
t_152 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_153 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_154 = __nm_cat(t_152, &*{t_153});
t_155 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_154)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_155, f_1: t_11.f_1 };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_156 = __f0.clone();
t_157 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_158 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_12);
t_159 = __nm_cat(t_157, &*{t_158});
t_160 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_159)) };
r_161 = Tstd_Tuple2_47d36745 { f_0: t_160, f_1: t_11.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_164 = r_161;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
t_168 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(t_1.f_1);
{ let __nm_s = t_168.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_169 = __f0;
{ let __nm_s = v_169.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_170 = __f0.clone();
t_171 = { let mut __t = a0; let __v = v_170; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.primary/loop0", &mut __t, __v); __t };
tcp_a0 = t_171;
tcp_a1 = t_168.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_172 = __f0.clone();
v_173 = __f1.clone();
t_174 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_175 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_176 = __nm_cat(t_174, &*{t_175});
t_177 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_176)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_177, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_178 = __f0.clone();
v_179 = __f1.clone();
v_180 = __f2.clone();
t_181 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_182 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_183 = __nm_cat(t_181, &*{t_182});
t_184 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_183)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_184, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_185 = __f0.clone();
t_186 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_187 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_188 = __nm_cat(t_186, &*{t_187});
t_189 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_188)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_189, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C4 => {
t_190 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_191 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_192 = __nm_cat(t_190, &*{t_191});
t_193 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_192)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_193, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C5 => {
t_194 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_195 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_196 = __nm_cat(t_194, &*{t_195});
t_197 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_196)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_197, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_198 = __f0.clone();
t_199 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_200 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_201 = __nm_cat(t_199, &*{t_200});
t_202 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_201)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_202, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_203 = __f0.clone();
t_204 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_205 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_206 = __nm_cat(t_204, &*{t_205});
t_207 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_206)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_207, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_208 = __f0.clone();
t_209 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_210 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_211 = __nm_cat(t_209, &*{t_210});
t_212 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_211)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_212, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_213 = __f0.clone();
t_214 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_215 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_216 = __nm_cat(t_214, &*{t_215});
t_217 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_216)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_217, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_218 = __f0.clone();
v_219 = __f1.clone();
v_220 = __f2.clone();
t_221 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_222 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_223 = __nm_cat(t_221, &*{t_222});
t_224 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_223)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_224, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_225 = __f0.clone();
v_226 = __f1.clone();
t_227 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_228 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_229 = __nm_cat(t_227, &*{t_228});
t_230 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_229)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_230, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_231 = __f0.clone();
t_232 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_233 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_234 = __nm_cat(t_232, &*{t_233});
t_235 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_234)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_235, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_236 = __f0.clone();
t_237 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_238 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_239 = __nm_cat(t_237, &*{t_238});
t_240 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_239)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_240, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_241 = __f0.clone();
t_242 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_243 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_244 = __nm_cat(t_242, &*{t_243});
t_245 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_244)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_245, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_246 = __f0.clone();
v_247 = __f1.clone();
t_248 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_249 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_250 = __nm_cat(t_248, &*{t_249});
t_251 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_250)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_251, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_252 = __f0.clone();
v_253 = __f1.clone();
t_254 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_255 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_256 = __nm_cat(t_254, &*{t_255});
t_257 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_256)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_257, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_258 = __f0.clone();
t_259 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_260 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_261 = __nm_cat(t_259, &*{t_260});
t_262 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_261)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_262, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_263 = __f0.clone();
t_264 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_265 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_266 = __nm_cat(t_264, &*{t_265});
t_267 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_266)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_267, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_268 = __f0.clone();
t_269 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_270 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_271 = __nm_cat(t_269, &*{t_270});
t_272 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_271)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_272, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_273 = __f0.clone();
v_274 = __f1.clone();
v_275 = __f2.clone();
v_276 = __f3.clone();
t_277 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_278 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_279 = __nm_cat(t_277, &*{t_278});
t_280 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_279)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_280, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_281 = __f0.clone();
v_282 = __f1.clone();
v_283 = __f2.clone();
t_284 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_285 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_286 = __nm_cat(t_284, &*{t_285});
t_287 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_286)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_287, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_288 = __f0.clone();
v_289 = __f1.clone();
v_290 = __f2.clone();
t_291 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_292 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_293 = __nm_cat(t_291, &*{t_292});
t_294 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_293)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_294, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_295 = __f0.clone();
v_296 = __f1.clone();
t_297 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_298 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_299 = __nm_cat(t_297, &*{t_298});
t_300 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_299)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_300, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_301 = __f0.clone();
v_302 = __f1.clone();
t_303 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_304 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_305 = __nm_cat(t_303, &*{t_304});
t_306 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_305)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_306, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_307 = __f0.clone();
v_308 = __f1.clone();
t_309 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_310 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_311 = __nm_cat(t_309, &*{t_310});
t_312 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_311)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_312, f_1: t_168.f_1 };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_313 = __f0.clone();
t_314 = k_strata_kernel_model_core_tenant_rule_lan_9e264fe5_u_k1056ef28();
t_315 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_169);
t_316 = __nm_cat(t_314, &*{t_315});
t_317 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_316)) };
r_318 = Tstd_Tuple2_47d36745 { f_0: t_317, f_1: t_168.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_321 = r_318;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
let mut t_0: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_6: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_8d466fb3(a0);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_a02415b7_k0ae801b9();
t_3 = { let mut __t = t_2; let __v = v_1; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_0", &mut __t, __v); __t };
r_6 = k_strata_kernel_model_core_tenant_rule_lan_b8bf4ea6_u(t_3, t_0.f_1);
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_2: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_8: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_9: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b_kf27210fa();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(a0, t_0);
if (t_1.f_0) != 0 {
t_2 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(t_1.f_1);
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_3 = __f0;
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_3)) };
t_5 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_4)) };
r_8 = Tstd_Tuple2_47d36745 { f_0: t_5, f_1: t_2.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
__nm_fail("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop1", &*{Arc::new(String::from("array: out of bounds"))});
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_2: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_7: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_14: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_15: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_1/loop0");
t_0 = k_strata_kernel_model_core_tenant_rule_lan_ab6e16ed_u_kc0c5e274();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(a1, t_0);
if (t_1.f_0) != 0 {
t_2 = k_strata_kernel_model_core_tenant_rule_lan_a79cb33b(t_1.f_1);
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_3 = __f0;
t_4 = { let mut __t = a0; let __v = v_3; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_1/loop0", &mut __t, __v); __t };
tcp_a0 = t_4;
tcp_a1 = t_2.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
t_8 = __nm_bofu((((a0.len() as u64)) as u128));
t_9 = Big::S(1i64);
t_10 = __nm_beq(t_8, t_9);
if (t_10) != 0 {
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_2: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_7: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_14: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_15: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_0/loop0");
t_0 = k_strata_kernel_model_core_tenant_rule_lan_b8bf4ea6_u_k8f22e059();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(a1, t_0);
if (t_1.f_0) != 0 {
t_2 = k_strata_kernel_model_core_tenant_rule_lan_8d466fb3(t_1.f_1);
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_3 = __f0;
t_4 = { let mut __t = a0; let __v = v_3; __nm_push("strata.kernel.model_core.tenant_rule_language.Parser.level_0/loop0", &mut __t, __v); __t };
tcp_a0 = t_4;
tcp_a1 = t_2.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
t_8 = __nm_bofu((((a0.len() as u64)) as u128));
t_9 = Big::S(1i64);
t_10 = __nm_beq(t_8, t_9);
if (t_10) != 0 {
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
let mut v_0: i64 = 0i64;
let mut r_1: Tstrata_types_Result_bbb79185 = Tstrata_types_Result_bbb79185::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_1 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982();
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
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
let mut t_0: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
t_0 = Tstrata_types_EvalError { f_0: Arc::new(String::from("integer-overflow")) };
return Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982() -> Tstrata_types_Result_bbb79185 { __nm_konst(1066320722665375698u64, "k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982", k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_bbe06315(mut a0: Tstrata_types_Scope) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_2: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_8: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_11: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_13: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut t_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_17: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_18: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_19: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_20: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_4/loop0");
t_0 = k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k31c5e9bf();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a1, t_0);
if (t_1.f_0) != 0 {
t_2 = k_strata_kernel_model_core_tenant_rule_lan_87621417(t_1.f_1);
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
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
t_9 = k_strata_kernel_model_core_tenant_rule_lan_c0a4015c_u_k4cd89908();
t_10 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_1.f_1, t_9);
if (t_10.f_0) != 0 {
t_11 = k_strata_kernel_model_core_tenant_rule_lan_87621417(t_10.f_1);
{ let __nm_s = t_11.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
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
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut r_4: Tstd_Option_2ae9e396 = Tstd_Option_2ae9e396::__nm_zero();
t_0 = __nm_bofu((((a0.f_0.len() as u64)) as u128));
t_1 = __nm_blt(a0.f_1.clone(), t_0);
if (t_1) != 0 {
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
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut v_7: u8 = 0u8;
let mut v_8: i64 = 0i64;
let mut v_9: Arc<String> = Arc::new(String::new());
let mut v_10: i64 = 0i64;
let mut v_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_26: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut r_27: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut r_28: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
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
r_28 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474();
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
r_27 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474();
} else {
t_14 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a0.clone());
t_15 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a1.clone());
t_16 = __nm_seq(&*{t_14}, &*{t_15});
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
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
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut v_27: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut v_31: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut v_35: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut r_86: Arc<String> = Arc::new(String::new());
let mut v_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut v_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut v_147: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_148: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_149: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut v_167: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_168: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_169: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut v_182: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_183: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_184: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut r_209: Arc<String> = Arc::new(String::new());
let mut v_210: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_211: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut v_220: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_221: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_222: Arc<String> = Arc::new(String::new());
let mut t_223: Arc<String> = Arc::new(String::new());
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Arc<String> = Arc::new(String::new());
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Arc<String> = Arc::new(String::new());
let mut r_234: Arc<String> = Arc::new(String::new());
let mut v_235: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_236: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<String> = Arc::new(String::new());
let mut v_245: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut r_250: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k73ed16f2();
r_250 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(v_0, t_1);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
t_4 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315(v_2);
t_5 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd8df29c0();
t_6 = __nm_cat(t_4, &*{t_5});
r_250 = __nm_cat(t_6, &*{v_3});
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
t_10 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315(v_7);
t_11 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd8df29c0();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = __nm_cat(t_12, &*{v_8});
t_14 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd8df29c0();
t_15 = __nm_cat(t_13, &*{t_14});
r_250 = __nm_cat(t_15, &*{v_9});
}
__nm_Tstrata_types_Expr::C3(__f0) => {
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
v_18 = __f0;
t_19 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kacbec879();
t_20 = __nm_cat(t_19, &*{v_18.f_0});
t_21 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_20, &*{t_21});
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_22 = __f0;
t_23 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k298b1a99();
t_24 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_25, &*{t_26});
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_27 = __f0;
t_28 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0912c087();
t_29 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k91ab3ad1();
t_30 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k73ed16f2();
r_250 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(v_27, t_28, t_29, t_30);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_31 = __f0;
t_32 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k571b58d3();
t_33 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kd44c2d3e();
t_34 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k73ed16f2();
r_250 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(v_31, t_32, t_33, t_34);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_35 = __f0;
v_36 = __f1;
v_37 = __f2;
{ let __nm_s = v_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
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
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_87 = __f0;
v_88 = __f1;
t_89 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k2c5a8d93();
t_90 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_87);
t_91 = __nm_cat(t_89, &*{t_90});
t_92 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kc81de2e9();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_88);
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_95, &*{t_96});
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_97 = __f0;
t_98 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_ke2a49781();
t_99 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_97);
t_100 = __nm_cat(t_98, &*{t_99});
t_101 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_100, &*{t_101});
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_102 = __f0;
t_103 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k75e92d10();
t_104 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_102);
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_105, &*{t_106});
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_107 = __f0;
t_108 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kadb6b529();
t_109 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_107);
t_110 = __nm_cat(t_108, &*{t_109});
t_111 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_110, &*{t_111});
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_112 = __f0;
v_113 = __f1;
t_114 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k3fe9df3b();
t_115 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_112);
t_116 = __nm_cat(t_114, &*{t_115});
t_117 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_118 = __nm_cat(t_116, &*{t_117});
t_119 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_113);
t_120 = __nm_cat(t_118, &*{t_119});
t_121 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_120, &*{t_121});
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_122 = __f0;
v_123 = __f1;
t_124 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k51f8cd3e();
t_125 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_122);
t_126 = __nm_cat(t_124, &*{t_125});
t_127 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_128 = __nm_cat(t_126, &*{t_127});
t_129 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_123);
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_130, &*{t_131});
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_132 = __f0;
t_133 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k6eea4bdb();
t_134 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_132);
t_135 = __nm_cat(t_133, &*{t_134});
t_136 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_135, &*{t_136});
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_137 = __f0;
t_138 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k01b56ab0();
t_139 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_137);
t_140 = __nm_cat(t_138, &*{t_139});
t_141 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_140, &*{t_141});
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_142 = __f0;
t_143 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kbab03501();
t_144 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_142);
t_145 = __nm_cat(t_143, &*{t_144});
t_146 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_145, &*{t_146});
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_147 = __f0;
v_148 = __f1;
v_149 = __f2;
v_150 = __f3;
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
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_167 = __f0;
v_168 = __f1;
v_169 = __f2;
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
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_182 = __f0;
v_183 = __f1;
v_184 = __f2;
{ let __nm_s = v_182;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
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
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_210 = __f0;
v_211 = __f1;
t_212 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kedd92507();
t_213 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_210);
t_214 = __nm_cat(t_212, &*{t_213});
t_215 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_216 = __nm_cat(t_214, &*{t_215});
t_217 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_211);
t_218 = __nm_cat(t_216, &*{t_217});
t_219 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_218, &*{t_219});
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_220 = __f0;
v_221 = __f1;
{ let __nm_s = v_220;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
t_222 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k0be5086e();
t_223 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_221);
t_224 = __nm_cat(t_222, &*{t_223});
t_225 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_234 = __nm_cat(t_224, &*{t_225});
}
__nm_Tstrata_types_DurationUnit::C1 => {
t_226 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kc2f5ee82();
t_227 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_221);
t_228 = __nm_cat(t_226, &*{t_227});
t_229 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_234 = __nm_cat(t_228, &*{t_229});
}
__nm_Tstrata_types_DurationUnit::C2 => {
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
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_235 = __f0;
v_236 = __f1;
t_237 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k3c7f4003();
t_238 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_235);
t_239 = __nm_cat(t_237, &*{t_238});
t_240 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_k198a9544();
t_241 = __nm_cat(t_239, &*{t_240});
t_242 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_236);
t_243 = __nm_cat(t_241, &*{t_242});
t_244 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_243, &*{t_244});
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_245 = __f0;
t_246 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kbfb30d36();
t_247 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_245);
t_248 = __nm_cat(t_246, &*{t_247});
t_249 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_kf2fc848e();
r_250 = __nm_cat(t_248, &*{t_249});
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

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv) -> Tstrata_types_Result_5281cd8e {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_6: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut r_8: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_9: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_13: u8 = 0u8;
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_15: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_16: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut r_18: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_19: Arc<String> = Arc::new(String::new());
let mut r_20: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut r_26: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_27: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut r_32: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_34: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_35: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_39: u8 = 0u8;
let mut v_40: Arc<String> = Arc::new(String::new());
let mut r_41: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_42: Arc<String> = Arc::new(String::new());
let mut r_43: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_44: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_45: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_46: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut v_51: u8 = 0u8;
let mut t_52: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_53: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_54: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut v_56: Arc<String> = Arc::new(String::new());
let mut r_57: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_58: Arc<String> = Arc::new(String::new());
let mut r_59: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_60: u8 = 0u8;
let mut v_61: Arc<String> = Arc::new(String::new());
let mut r_62: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_63: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_64: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_65: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: u64 = 0u64;
let mut t_68: u64 = 0u64;
let mut v_70: u8 = 0u8;
let mut t_71: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_72: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_73: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut v_75: Arc<String> = Arc::new(String::new());
let mut r_76: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_77: Arc<String> = Arc::new(String::new());
let mut r_78: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_79: u8 = 0u8;
let mut v_80: Arc<String> = Arc::new(String::new());
let mut r_81: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_82: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_85: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_86: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_87: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_88: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_89: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_93: u8 = 0u8;
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: u8 = 0u8;
let mut t_98: u8 = 0u8;
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut r_106: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_107: Arc<String> = Arc::new(String::new());
let mut r_108: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_109: Arc<String> = Arc::new(String::new());
let mut r_110: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_111: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_112: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_113: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_114: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_115: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_116: u8 = 0u8;
let mut t_117: u8 = 0u8;
let mut t_118: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_119: u8 = 0u8;
let mut t_120: u8 = 0u8;
let mut t_121: u8 = 0u8;
let mut t_122: u8 = 0u8;
let mut t_123: u8 = 0u8;
let mut t_124: u8 = 0u8;
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut r_132: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_133: Arc<String> = Arc::new(String::new());
let mut r_134: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_135: Arc<String> = Arc::new(String::new());
let mut r_136: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_137: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_138: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_139: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_140: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_141: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_142: u8 = 0u8;
let mut t_143: u8 = 0u8;
let mut t_144: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_145: u8 = 0u8;
let mut t_146: u8 = 0u8;
let mut t_147: u8 = 0u8;
let mut t_148: u8 = 0u8;
let mut t_149: u8 = 0u8;
let mut t_150: u8 = 0u8;
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_161: u8 = 0u8;
let mut t_162: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_165: u8 = 0u8;
let mut v_166: Arc<String> = Arc::new(String::new());
let mut r_167: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_168: Arc<String> = Arc::new(String::new());
let mut r_169: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_170: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_171: Arc<String> = Arc::new(String::new());
let mut r_172: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_173: Arc<String> = Arc::new(String::new());
let mut r_174: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_175: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_176: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_177: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_178: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_179: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_180: u8 = 0u8;
let mut t_181: u8 = 0u8;
let mut t_182: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_183: u8 = 0u8;
let mut t_184: u8 = 0u8;
let mut t_185: u8 = 0u8;
let mut t_186: u8 = 0u8;
let mut t_187: u8 = 0u8;
let mut t_188: u8 = 0u8;
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_199: u8 = 0u8;
let mut t_200: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_203: u8 = 0u8;
let mut v_204: Arc<String> = Arc::new(String::new());
let mut r_205: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_206: Arc<String> = Arc::new(String::new());
let mut r_207: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_208: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_209: Arc<String> = Arc::new(String::new());
let mut r_210: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_211: Arc<String> = Arc::new(String::new());
let mut r_212: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_213: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_214: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_215: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_216: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_217: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_218: u8 = 0u8;
let mut t_219: u8 = 0u8;
let mut t_220: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_221: u8 = 0u8;
let mut t_222: u8 = 0u8;
let mut t_223: u8 = 0u8;
let mut t_224: u8 = 0u8;
let mut t_225: u8 = 0u8;
let mut t_226: u8 = 0u8;
let mut t_227: Arc<String> = Arc::new(String::new());
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_237: u8 = 0u8;
let mut t_238: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_241: u8 = 0u8;
let mut v_242: Arc<String> = Arc::new(String::new());
let mut r_243: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_244: Arc<String> = Arc::new(String::new());
let mut r_245: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_246: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_247: Arc<String> = Arc::new(String::new());
let mut r_248: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_249: Arc<String> = Arc::new(String::new());
let mut r_250: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_251: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_252: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_253: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_254: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_255: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_256: u8 = 0u8;
let mut t_257: u8 = 0u8;
let mut t_258: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_259: u8 = 0u8;
let mut t_260: u8 = 0u8;
let mut t_261: u8 = 0u8;
let mut t_262: u8 = 0u8;
let mut t_263: u8 = 0u8;
let mut t_264: u8 = 0u8;
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_275: u8 = 0u8;
let mut t_276: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_279: u8 = 0u8;
let mut v_280: Arc<String> = Arc::new(String::new());
let mut r_281: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_282: Arc<String> = Arc::new(String::new());
let mut r_283: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_284: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_285: Arc<String> = Arc::new(String::new());
let mut r_286: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_287: Arc<String> = Arc::new(String::new());
let mut r_288: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_289: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_290: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_291: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_292: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_293: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_294: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_295: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_296: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_299: u8 = 0u8;
let mut v_300: Arc<String> = Arc::new(String::new());
let mut r_301: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_302: Arc<String> = Arc::new(String::new());
let mut r_303: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_304: Arc<String> = Arc::new(String::new());
let mut r_305: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_306: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_307: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_308: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_309: Arc<String> = Arc::new(String::new());
let mut r_310: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_311: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_312: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_313: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_314: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut t_316: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_317: u8 = 0u8;
let mut v_318: Arc<String> = Arc::new(String::new());
let mut r_319: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_320: Arc<String> = Arc::new(String::new());
let mut r_321: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_322: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_323: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_324: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_325: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_326: Arc<String> = Arc::new(String::new());
let mut t_327: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_328: u8 = 0u8;
let mut v_329: Arc<String> = Arc::new(String::new());
let mut r_330: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_331: Arc<String> = Arc::new(String::new());
let mut r_332: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_333: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_334: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_335: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_336: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_337: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_338: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_339: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_340: Arc<String> = Arc::new(String::new());
let mut t_341: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_342: u8 = 0u8;
let mut t_343: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_344: u8 = 0u8;
let mut t_345: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_346: Arc<String> = Arc::new(String::new());
let mut t_347: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_348: u8 = 0u8;
let mut v_349: Arc<String> = Arc::new(String::new());
let mut r_350: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_351: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_352: Arc<String> = Arc::new(String::new());
let mut r_353: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_354: Arc<String> = Arc::new(String::new());
let mut r_355: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_356: Arc<String> = Arc::new(String::new());
let mut r_357: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_358: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_359: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_360: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_361: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_362: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_363: Arc<String> = Arc::new(String::new());
let mut t_364: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_365: u8 = 0u8;
let mut t_366: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_367: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_368: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_369: Arc<String> = Arc::new(String::new());
let mut t_370: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_371: u8 = 0u8;
let mut v_372: Arc<String> = Arc::new(String::new());
let mut r_373: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_374: Arc<String> = Arc::new(String::new());
let mut r_375: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_376: Arc<String> = Arc::new(String::new());
let mut r_377: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_378: Arc<String> = Arc::new(String::new());
let mut r_379: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_380: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_381: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_382: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_383: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_384: Arc<String> = Arc::new(String::new());
let mut t_385: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_386: u8 = 0u8;
let mut v_387: Arc<String> = Arc::new(String::new());
let mut r_388: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_389: Arc<String> = Arc::new(String::new());
let mut r_390: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_391: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_392: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_393: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_394: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_395: Arc<String> = Arc::new(String::new());
let mut t_396: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_397: u8 = 0u8;
let mut v_398: Arc<String> = Arc::new(String::new());
let mut r_399: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_400: Arc<String> = Arc::new(String::new());
let mut r_401: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_402: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_403: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_404: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_405: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_406: Arc<String> = Arc::new(String::new());
let mut t_407: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_408: u8 = 0u8;
let mut v_409: Arc<String> = Arc::new(String::new());
let mut r_410: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_411: Arc<String> = Arc::new(String::new());
let mut r_412: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_413: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_414: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_415: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_416: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_417: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_418: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_419: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_420: Arc<String> = Arc::new(String::new());
let mut t_421: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_422: u8 = 0u8;
let mut t_423: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_424: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_425: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_426: Arc<String> = Arc::new(String::new());
let mut t_427: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_428: u8 = 0u8;
let mut t_429: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_430: Arc<String> = Arc::new(String::new());
let mut t_431: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_432: Arc<String> = Arc::new(String::new());
let mut t_433: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Result_6525f067 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>);
let mut t_434: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_435: u8 = 0u8;
let mut v_436: Arc<String> = Arc::new(String::new());
let mut r_437: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_438: Arc<String> = Arc::new(String::new());
let mut r_439: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_440: Arc<String> = Arc::new(String::new());
let mut r_441: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_442: Arc<String> = Arc::new(String::new());
let mut r_443: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_444: Arc<String> = Arc::new(String::new());
let mut r_445: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_446: Arc<String> = Arc::new(String::new());
let mut r_447: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_448: Arc<String> = Arc::new(String::new());
let mut r_449: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_450: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_451: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_452: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_453: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_454: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_455: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_456: Arc<String> = Arc::new(String::new());
let mut t_457: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_458: u8 = 0u8;
let mut t_459: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_460: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_461: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_462: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_463: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_464: u8 = 0u8;
let mut t_465: u8 = 0u8;
let mut t_466: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_467: u8 = 0u8;
let mut t_468: u8 = 0u8;
let mut t_469: u8 = 0u8;
let mut t_470: u8 = 0u8;
let mut t_471: u8 = 0u8;
let mut t_472: u8 = 0u8;
let mut t_473: Arc<String> = Arc::new(String::new());
let mut t_474: Arc<String> = Arc::new(String::new());
let mut t_475: Arc<String> = Arc::new(String::new());
let mut t_476: Arc<String> = Arc::new(String::new());
let mut t_477: Arc<String> = Arc::new(String::new());
let mut t_478: Arc<String> = Arc::new(String::new());
let mut t_479: Arc<String> = Arc::new(String::new());
let mut t_480: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_481: u8 = 0u8;
let mut r_482: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_483: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_484: Arc<String> = Arc::new(String::new());
let mut r_485: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_486: Arc<String> = Arc::new(String::new());
let mut r_487: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_488: Arc<String> = Arc::new(String::new());
let mut r_489: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_490: Arc<String> = Arc::new(String::new());
let mut r_491: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_492: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_493: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_494: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_495: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_496: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_497: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_498: Arc<String> = Arc::new(String::new());
let mut t_499: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_500: u8 = 0u8;
let mut t_501: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_502: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_503: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_504: Arc<String> = Arc::new(String::new());
let mut t_505: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_506: u8 = 0u8;
let mut v_507: Arc<String> = Arc::new(String::new());
let mut r_508: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_509: Arc<String> = Arc::new(String::new());
let mut r_510: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_511: Arc<String> = Arc::new(String::new());
let mut r_512: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_513: Arc<String> = Arc::new(String::new());
let mut r_514: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_515: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_516: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_517: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_518: Arc<String> = Arc::new(String::new());
let mut t_519: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_520: u8 = 0u8;
let mut t_521: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_522: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_523: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_524: Arc<String> = Arc::new(String::new());
let mut t_525: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_526: u8 = 0u8;
let mut v_527: Arc<String> = Arc::new(String::new());
let mut r_528: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_529: Arc<String> = Arc::new(String::new());
let mut r_530: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_531: Arc<String> = Arc::new(String::new());
let mut r_532: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_533: Arc<String> = Arc::new(String::new());
let mut r_534: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_535: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_536: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_537: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_538: Arc<String> = Arc::new(String::new());
let mut t_539: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_540: u8 = 0u8;
let mut t_541: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_542: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_543: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_544: Arc<String> = Arc::new(String::new());
let mut t_545: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_546: u8 = 0u8;
let mut v_547: Arc<String> = Arc::new(String::new());
let mut r_548: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_549: Arc<String> = Arc::new(String::new());
let mut r_550: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_551: Arc<String> = Arc::new(String::new());
let mut r_552: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_553: Arc<String> = Arc::new(String::new());
let mut r_554: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_555: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_556: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_557: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_558: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_559: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_560: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_561: Arc<String> = Arc::new(String::new());
let mut t_562: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_563: u8 = 0u8;
let mut t_564: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_565: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_566: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_567: Arc<String> = Arc::new(String::new());
let mut t_568: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_569: u8 = 0u8;
let mut v_570: Arc<String> = Arc::new(String::new());
let mut r_571: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_572: Arc<String> = Arc::new(String::new());
let mut r_573: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_574: Arc<String> = Arc::new(String::new());
let mut r_575: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_576: Arc<String> = Arc::new(String::new());
let mut r_577: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_578: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_579: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_580: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_581: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_582: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_583: Arc<String> = Arc::new(String::new());
let mut t_584: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_585: u8 = 0u8;
let mut v_586: Arc<String> = Arc::new(String::new());
let mut r_587: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_588: Arc<String> = Arc::new(String::new());
let mut r_589: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_590: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_591: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_592: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_593: Arc<String> = Arc::new(String::new());
let mut t_594: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_595: u8 = 0u8;
let mut v_596: Arc<String> = Arc::new(String::new());
let mut r_597: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_598: Arc<String> = Arc::new(String::new());
let mut r_599: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut t_600: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_601: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_602: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_603: Arc<String> = Arc::new(String::new());
let mut t_604: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_605: u8 = 0u8;
let mut v_606: Arc<String> = Arc::new(String::new());
let mut r_607: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_608: Arc<String> = Arc::new(String::new());
let mut r_609: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_610: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_611: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_612: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_613: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_614: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_615: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_616: Arc<String> = Arc::new(String::new());
let mut t_617: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_618: u8 = 0u8;
let mut t_619: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_620: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_621: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_622: Arc<String> = Arc::new(String::new());
let mut t_623: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_624: u8 = 0u8;
let mut v_625: Arc<String> = Arc::new(String::new());
let mut r_626: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_627: Arc<String> = Arc::new(String::new());
let mut r_628: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_629: Arc<String> = Arc::new(String::new());
let mut r_630: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_631: Arc<String> = Arc::new(String::new());
let mut r_632: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_633: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_634: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_635: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_636: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_637: Arc<String> = Arc::new(String::new());
let mut t_638: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_639: u8 = 0u8;
let mut v_640: Arc<String> = Arc::new(String::new());
let mut r_641: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_642: Arc<String> = Arc::new(String::new());
let mut r_643: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_644: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_78636de6(v_0);
r_644 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_1)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
t_4 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfc61c9e8();
t_5 = k_strata_kernel_model_core_tenant_rule_lan_0a42b42b_u(a1, t_4, v_2, v_3);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_6 = __f0;
r_8 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_6)) };
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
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
v_9 = __f0;
v_10 = __f1;
v_11 = __f2;
t_12 = (&*(a1.f_1.clone()))(v_10.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_13 = __f0;
t_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_10)) };
t_15 = k_strata_kernel_model_core_tenant_rule_lan_0a42b42b_u(a1, t_14, v_9, v_11);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_16 = __f0;
r_18 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_16)) };
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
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
v_19 = __f0;
r_20 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_19)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_20;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_21 = __f0;
t_22 = (&*(a1.f_3))(v_21.clone());
t_23 = ((t_22) ^ (1u8));
if (t_23) != 0 {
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
v_27 = __f0;
t_28 = (&*(a1.f_4))(v_27.f_0.clone());
t_29 = ((t_28) ^ (1u8));
if (t_29) != 0 {
t_30 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k4d538ed2();
t_31 = __nm_cat(t_30, &*{v_27.f_0});
r_32 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_31)) };
} else {
r_32 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
r_644 = r_32;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_33 = __f0;
t_34 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_33, a1);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_35 = __f0;
t_36 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f();
t_37 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k99290cbc();
t_38 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_35, t_36, t_37);
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_39 = __f0;
r_41 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_42 = __f0;
r_43 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_43;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_44 = __f0;
t_45 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6();
t_46 = t_45;
t_48 = 0u64;
t_49 = (v_44.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.check");
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
t_47 = v_44[__nm_ix(t_48)].clone();
{ let __nm_s = t_46.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_47, a1.clone());
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f();
t_55 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k667a18e4();
r_57 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_53, t_54, t_55);
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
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
v_58 = __f0.clone();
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
v_60 = __f0;
r_62 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_61 = __f0;
r_62 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_61)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_62;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_63 = __f0;
t_64 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k52e87bc6();
t_65 = t_64;
t_67 = 0u64;
t_68 = (v_63.len() as u64);
'l_L_69: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.check");
if ((((t_67) >= (t_68)) as u8)) != 0 {
break 'l_L_69;
} else {
}
t_66 = v_63[__nm_ix(t_67)].clone();
{ let __nm_s = t_65.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_70 = __f0.clone();
t_71 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_66, a1.clone());
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_72 = __f0;
t_73 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f();
t_74 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k667a18e4();
r_76 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_72, t_73, t_74);
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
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
v_77 = __f0.clone();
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
v_79 = __f0;
r_81 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_80 = __f0;
r_81 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_80)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_81;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_82 = __f0;
v_83 = __f1;
v_84 = __f2;
{ let __nm_s = v_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
t_85 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_83, a1.clone());
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_86 = __f0;
t_87 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_84, a1);
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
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
t_111 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_83, a1.clone());
{ let __nm_s = t_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_112 = __f0;
t_113 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_84, a1);
{ let __nm_s = t_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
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
__nm_Tstrata_types_CmpOp::C2 => {
t_137 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_83, a1.clone());
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_138 = __f0;
t_139 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_84, a1);
{ let __nm_s = t_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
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
t_151 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf82d1de0();
t_152 = k_strata_kernel_debug_types_Shape_d236c0b5(v_138);
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd7319111();
t_155 = __nm_cat(t_153, &*{t_154});
t_156 = k_strata_kernel_debug_types_Shape_d236c0b5(v_140);
t_157 = __nm_cat(t_155, &*{t_156});
r_170 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_157)) };
} else {
t_158 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090();
t_159 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2();
t_160 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_138, t_158, t_159);
{ let __nm_s = t_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_161 = __f0;
t_162 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090();
t_163 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2();
t_164 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_140, t_162, t_163);
{ let __nm_s = t_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_165 = __f0;
r_167 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
__nm_Tstrata_types_CmpOp::C3 => {
t_175 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_83, a1.clone());
{ let __nm_s = t_175;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_176 = __f0;
t_177 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_84, a1);
{ let __nm_s = t_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_178 = __f0;
t_179 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_180 = k_strata_types_Shape_eq_003b5d33_u(v_176.clone(), t_179);
t_181 = ((t_180) ^ (1u8));
t_182 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_183 = k_strata_types_Shape_eq_003b5d33_u(v_178.clone(), t_182);
t_184 = ((t_183) ^ (1u8));
t_185 = ((t_181) & (t_184));
t_186 = k_strata_types_Shape_eq_003b5d33_u(v_176.clone(), v_178.clone());
t_187 = ((t_186) ^ (1u8));
t_188 = ((t_185) & (t_187));
if (t_188) != 0 {
t_189 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf82d1de0();
t_190 = k_strata_kernel_debug_types_Shape_d236c0b5(v_176);
t_191 = __nm_cat(t_189, &*{t_190});
t_192 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd7319111();
t_193 = __nm_cat(t_191, &*{t_192});
t_194 = k_strata_kernel_debug_types_Shape_d236c0b5(v_178);
t_195 = __nm_cat(t_193, &*{t_194});
r_208 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_195)) };
} else {
t_196 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090();
t_197 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2();
t_198 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_176, t_196, t_197);
{ let __nm_s = t_198;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_199 = __f0;
t_200 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090();
t_201 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2();
t_202 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_178, t_200, t_201);
{ let __nm_s = t_202;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_203 = __f0;
r_205 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_204 = __f0;
r_205 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_204)) };
}
_ => {
__nm_trap();
}
}
}
r_207 = r_205;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_206 = __f0;
r_207 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_206)) };
}
_ => {
__nm_trap();
}
}
}
r_208 = r_207;
}
r_210 = r_208;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_209 = __f0;
r_210 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_209)) };
}
_ => {
__nm_trap();
}
}
}
r_212 = r_210;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_211 = __f0;
r_212 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_211)) };
}
_ => {
__nm_trap();
}
}
}
r_289 = r_212;
}
__nm_Tstrata_types_CmpOp::C4 => {
t_213 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_83, a1.clone());
{ let __nm_s = t_213;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_214 = __f0;
t_215 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_84, a1);
{ let __nm_s = t_215;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_216 = __f0;
t_217 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_218 = k_strata_types_Shape_eq_003b5d33_u(v_214.clone(), t_217);
t_219 = ((t_218) ^ (1u8));
t_220 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_221 = k_strata_types_Shape_eq_003b5d33_u(v_216.clone(), t_220);
t_222 = ((t_221) ^ (1u8));
t_223 = ((t_219) & (t_222));
t_224 = k_strata_types_Shape_eq_003b5d33_u(v_214.clone(), v_216.clone());
t_225 = ((t_224) ^ (1u8));
t_226 = ((t_223) & (t_225));
if (t_226) != 0 {
t_227 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf82d1de0();
t_228 = k_strata_kernel_debug_types_Shape_d236c0b5(v_214);
t_229 = __nm_cat(t_227, &*{t_228});
t_230 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd7319111();
t_231 = __nm_cat(t_229, &*{t_230});
t_232 = k_strata_kernel_debug_types_Shape_d236c0b5(v_216);
t_233 = __nm_cat(t_231, &*{t_232});
r_246 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_233)) };
} else {
t_234 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090();
t_235 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2();
t_236 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_214, t_234, t_235);
{ let __nm_s = t_236;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_237 = __f0;
t_238 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090();
t_239 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2();
t_240 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_216, t_238, t_239);
{ let __nm_s = t_240;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_241 = __f0;
r_243 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_242 = __f0;
r_243 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_242)) };
}
_ => {
__nm_trap();
}
}
}
r_245 = r_243;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_244 = __f0;
r_245 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_244)) };
}
_ => {
__nm_trap();
}
}
}
r_246 = r_245;
}
r_248 = r_246;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_247 = __f0;
r_248 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_247)) };
}
_ => {
__nm_trap();
}
}
}
r_250 = r_248;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_249 = __f0;
r_250 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_249)) };
}
_ => {
__nm_trap();
}
}
}
r_289 = r_250;
}
__nm_Tstrata_types_CmpOp::C5 => {
t_251 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_83, a1.clone());
{ let __nm_s = t_251;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_252 = __f0;
t_253 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_84, a1);
{ let __nm_s = t_253;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_254 = __f0;
t_255 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_256 = k_strata_types_Shape_eq_003b5d33_u(v_252.clone(), t_255);
t_257 = ((t_256) ^ (1u8));
t_258 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k67f13a0b();
t_259 = k_strata_types_Shape_eq_003b5d33_u(v_254.clone(), t_258);
t_260 = ((t_259) ^ (1u8));
t_261 = ((t_257) & (t_260));
t_262 = k_strata_types_Shape_eq_003b5d33_u(v_252.clone(), v_254.clone());
t_263 = ((t_262) ^ (1u8));
t_264 = ((t_261) & (t_263));
if (t_264) != 0 {
t_265 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf82d1de0();
t_266 = k_strata_kernel_debug_types_Shape_d236c0b5(v_252);
t_267 = __nm_cat(t_265, &*{t_266});
t_268 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd7319111();
t_269 = __nm_cat(t_267, &*{t_268});
t_270 = k_strata_kernel_debug_types_Shape_d236c0b5(v_254);
t_271 = __nm_cat(t_269, &*{t_270});
r_284 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_271)) };
} else {
t_272 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090();
t_273 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2();
t_274 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_252, t_272, t_273);
{ let __nm_s = t_274;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_275 = __f0;
t_276 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kef436090();
t_277 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5c80f1b2();
t_278 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_254, t_276, t_277);
{ let __nm_s = t_278;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_279 = __f0;
r_281 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_280 = __f0;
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
v_282 = __f0;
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
v_285 = __f0;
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
v_287 = __f0;
r_288 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_287)) };
}
_ => {
__nm_trap();
}
}
}
r_289 = r_288;
}
_ => {
__nm_trap();
}
}
}
r_644 = r_289;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_290 = __f0;
v_291 = __f1;
t_292 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_290, a1.clone());
{ let __nm_s = t_292;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_293 = __f0;
t_294 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_291, a1);
{ let __nm_s = t_294;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_295 = __f0;
t_296 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794();
t_297 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3d19c2f0();
t_298 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_295, t_296, t_297);
{ let __nm_s = t_298;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_299 = __f0;
r_301 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_304 = __f0;
r_305 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_304)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_305;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_306 = __f0;
t_307 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_306, a1);
{ let __nm_s = t_307;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_308 = __f0;
r_310 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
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
v_311 = __f0;
t_312 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_311, a1);
{ let __nm_s = t_312;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_313 = __f0;
t_314 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0();
t_315 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_ke6dc4202();
t_316 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_313, t_314, t_315);
{ let __nm_s = t_316;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_317 = __f0;
r_319 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_320 = __f0;
r_321 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_320)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_321;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_322 = __f0;
t_323 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_322, a1);
{ let __nm_s = t_323;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_324 = __f0;
t_325 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_326 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k766a0935();
t_327 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_324, t_325, t_326);
{ let __nm_s = t_327;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_328 = __f0;
r_330 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_331 = __f0;
r_332 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_331)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_332;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_333 = __f0;
v_334 = __f1;
t_335 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_333, a1.clone());
{ let __nm_s = t_335;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_336 = __f0;
t_337 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_334, a1);
{ let __nm_s = t_337;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_338 = __f0;
t_339 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0();
t_340 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3f18d05a();
t_341 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_336.clone(), t_339, t_340);
{ let __nm_s = t_341;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_342 = __f0;
t_343 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k781c8fe7();
t_344 = k_strata_types_Shape_eq_003b5d33_u(v_336, t_343);
if (t_344) != 0 {
t_345 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_346 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3f18d05a();
t_347 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_338, t_345, t_346);
{ let __nm_s = t_347;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_348 = __f0;
r_350 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_356 = __f0;
r_357 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_356)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_357;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_358 = __f0;
v_359 = __f1;
t_360 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_358, a1.clone());
{ let __nm_s = t_360;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_361 = __f0;
t_362 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_363 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k64085c69();
t_364 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_361, t_362, t_363);
{ let __nm_s = t_364;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_365 = __f0;
t_366 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_359, a1);
{ let __nm_s = t_366;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_367 = __f0;
t_368 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_369 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k64085c69();
t_370 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_367, t_368, t_369);
{ let __nm_s = t_370;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_371 = __f0;
r_373 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_378 = __f0;
r_379 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_378)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_379;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_380 = __f0;
t_381 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_380, a1);
{ let __nm_s = t_381;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_382 = __f0;
t_383 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_384 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k19b2f3d8();
t_385 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_382, t_383, t_384);
{ let __nm_s = t_385;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_386 = __f0;
r_388 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_389 = __f0;
r_390 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_389)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_390;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_391 = __f0;
t_392 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_391, a1);
{ let __nm_s = t_392;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_393 = __f0;
t_394 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_395 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k7b293040();
t_396 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_393, t_394, t_395);
{ let __nm_s = t_396;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_397 = __f0;
r_399 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_400 = __f0;
r_401 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_400)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_401;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_402 = __f0;
t_403 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_402, a1);
{ let __nm_s = t_403;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_404 = __f0;
t_405 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_406 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k3a287bb9();
t_407 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_404, t_405, t_406);
{ let __nm_s = t_407;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_408 = __f0;
r_410 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_411 = __f0;
r_412 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_411)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_412;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_413 = __f0;
v_414 = __f1;
v_415 = __f2;
v_416 = __f3;
t_417 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_413, a1.clone());
{ let __nm_s = t_417;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_418 = __f0;
t_419 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3();
t_420 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0d2e7704();
t_421 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_418, t_419, t_420);
{ let __nm_s = t_421;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_422 = __f0;
t_423 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_414, a1.clone());
{ let __nm_s = t_423;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_424 = __f0;
t_425 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kfaf240f3();
t_426 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0d2e7704();
t_427 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_424, t_425, t_426);
{ let __nm_s = t_427;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_428 = __f0;
t_429 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_415);
{ let __nm_s = t_429;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_430 = __f0;
t_431 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_416);
{ let __nm_s = t_431;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_432 = __f0;
t_433 = (&*(a1.f_2))(v_430);
t_434 = (&*(t_433))(v_432);
{ let __nm_s = t_434;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_435 = __f0;
r_437 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k580bec44();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_448 = __f0;
r_449 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_448)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_449;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_450 = __f0;
v_451 = __f1;
v_452 = __f2;
t_453 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_450, a1.clone());
{ let __nm_s = t_453;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_454 = __f0;
t_455 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f();
t_456 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd95d4fe8();
t_457 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_454, t_455, t_456);
{ let __nm_s = t_457;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_458 = __f0;
t_459 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_451, a1.clone());
{ let __nm_s = t_459;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_460 = __f0;
t_461 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_452, a1);
{ let __nm_s = t_461;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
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
t_473 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k7268ecdb();
t_474 = k_strata_kernel_debug_types_Shape_d236c0b5(v_460);
t_475 = __nm_cat(t_473, &*{t_474});
t_476 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k833195d5();
t_477 = __nm_cat(t_475, &*{t_476});
t_478 = k_strata_kernel_debug_types_Shape_d236c0b5(v_462);
t_479 = __nm_cat(t_477, &*{t_478});
r_483 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_479)) };
} else {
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
v_490 = __f0;
r_491 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_490)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_491;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_492 = __f0;
v_493 = __f1;
v_494 = __f2;
{ let __nm_s = v_492;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
t_495 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_493, a1.clone());
{ let __nm_s = t_495;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_496 = __f0;
t_497 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a();
t_498 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k83a6bed3();
t_499 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_496.clone(), t_497, t_498);
{ let __nm_s = t_499;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_500 = __f0;
t_501 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_494, a1);
{ let __nm_s = t_501;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_502 = __f0;
t_503 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_504 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k83a6bed3();
t_505 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_502, t_503, t_504);
{ let __nm_s = t_505;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_506 = __f0;
r_508 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_496)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
t_515 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_493, a1.clone());
{ let __nm_s = t_515;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_516 = __f0;
t_517 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a();
t_518 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5a195660();
t_519 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_516.clone(), t_517, t_518);
{ let __nm_s = t_519;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_520 = __f0;
t_521 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_494, a1);
{ let __nm_s = t_521;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_522 = __f0;
t_523 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_524 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k5a195660();
t_525 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_522, t_523, t_524);
{ let __nm_s = t_525;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_526 = __f0;
r_528 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(v_516)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
t_535 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_493, a1.clone());
{ let __nm_s = t_535;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_536 = __f0;
t_537 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_538 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd05763c0();
t_539 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_536, t_537, t_538);
{ let __nm_s = t_539;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_540 = __f0;
t_541 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_494, a1);
{ let __nm_s = t_541;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_542 = __f0;
t_543 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_544 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd05763c0();
t_545 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_542, t_543, t_544);
{ let __nm_s = t_545;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_546 = __f0;
r_548 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_556 = __f0;
v_557 = __f1;
t_558 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_556, a1.clone());
{ let __nm_s = t_558;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_559 = __f0;
t_560 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9();
t_561 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd8fcc362();
t_562 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_559, t_560, t_561);
{ let __nm_s = t_562;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_563 = __f0;
t_564 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_557, a1);
{ let __nm_s = t_564;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_565 = __f0;
t_566 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9();
t_567 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd8fcc362();
t_568 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_565, t_566, t_567);
{ let __nm_s = t_568;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_569 = __f0;
r_571 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_576 = __f0;
r_577 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_576)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_577;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_578 = __f0;
v_579 = __f1;
{ let __nm_s = v_578;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
t_580 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_579, a1);
{ let __nm_s = t_580;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_581 = __f0;
t_582 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_583 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k273e0330();
t_584 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_581, t_582, t_583);
{ let __nm_s = t_584;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_585 = __f0;
r_587 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
t_590 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_579, a1);
{ let __nm_s = t_590;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_591 = __f0;
t_592 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_593 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k821909c9();
t_594 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_591, t_592, t_593);
{ let __nm_s = t_594;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_595 = __f0;
r_597 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
t_600 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_579, a1);
{ let __nm_s = t_600;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_601 = __f0;
t_602 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd();
t_603 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k0417580a();
t_604 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_601, t_602, t_603);
{ let __nm_s = t_604;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_605 = __f0;
r_607 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_611 = __f0;
v_612 = __f1;
t_613 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_611, a1.clone());
{ let __nm_s = t_613;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_614 = __f0;
t_615 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_616 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff30182a();
t_617 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_614, t_615, t_616);
{ let __nm_s = t_617;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_618 = __f0;
t_619 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_612, a1);
{ let __nm_s = t_619;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_620 = __f0;
t_621 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k6c5221be();
t_622 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff30182a();
t_623 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_620, t_621, t_622);
{ let __nm_s = t_623;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_624 = __f0;
r_626 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_631 = __f0;
r_632 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_631)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_632;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_633 = __f0;
t_634 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_633, a1);
{ let __nm_s = t_634;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_635 = __f0;
t_636 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k57fdc359();
t_637 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kd5653154();
t_638 = k_strata_kernel_model_core_tenant_rule_lan_56e0cdc6_u(v_635, t_636, t_637);
{ let __nm_s = t_638;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_639 = __f0;
r_641 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k482b00d9();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
v_642 = __f0;
r_643 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_642)) };
}
_ => {
__nm_trap();
}
}
}
r_644 = r_643;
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
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
return Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9() -> Tstrata_types_Result_5281cd8e { __nm_konst(15298404389431823261u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k109e59a9__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k15c7e20a__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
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
let mut t_0: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
t_3 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(17653763509553444970u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k276f67b0__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_k28748920__nm_init() -> Tstrata_types_Result_5281cd8e {
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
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
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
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
let mut t_0: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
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
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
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
let mut t_0: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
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
let mut t_0: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(9245532323956100253u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kb842b794__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kc3f0fdb9__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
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
let mut t_0: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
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
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
return Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2() -> Tstrata_types_Result_5281cd8e { __nm_konst(7517469444891216355u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf191c3a2__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kf219c64f__nm_init() -> Arc<Vec<Tstrata_types_Shape>> {
let mut t_0: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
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
let mut t_0: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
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
let mut t_0: Arc<Vec<Tstrata_types_Shape>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Shape>::new());
t_1 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.model_core.tenant_rule_language.check", &mut __t, __v); __t };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd() -> Arc<Vec<Tstrata_types_Shape>> { __nm_konst(3672487400799077082u64, "k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd", k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u_kff448ebd__nm_init) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(mut a0: Tstrata_types_Scope, mut a1: Arc<String>) -> Tstd_Option_4876a7a4 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut r_10: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_11: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_12: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_13: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_14: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: u8 = 0u8;
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: u8 = 0u8;
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: u8 = 0u8;
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: u8 = 0u8;
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: u8 = 0u8;
let mut r_25: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_26: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_27: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_28: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_29: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: u8 = 0u8;
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: u8 = 0u8;
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: u8 = 0u8;
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: u8 = 0u8;
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: u8 = 0u8;
let mut r_40: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_41: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_42: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_43: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_44: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
let mut r_45: Tstd_Option_4876a7a4 = Tstd_Option_4876a7a4::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
t_0 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k600eee10();
t_1 = __nm_seq(&*{a1.clone()}, &*{t_0});
if (t_1) != 0 {
r_14 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e();
} else {
t_2 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2422463b();
t_3 = __nm_seq(&*{a1.clone()}, &*{t_2});
if (t_3) != 0 {
r_13 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece();
} else {
t_4 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_kbea6c56e();
t_5 = __nm_seq(&*{a1.clone()}, &*{t_4});
if (t_5) != 0 {
r_12 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d();
} else {
t_6 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k0e919b2a();
t_7 = __nm_seq(&*{a1.clone()}, &*{t_6});
if (t_7) != 0 {
r_11 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504();
} else {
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
__nm_Tstrata_types_Scope::C1 => {
t_15 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k600eee10();
t_16 = __nm_seq(&*{a1.clone()}, &*{t_15});
if (t_16) != 0 {
r_29 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e();
} else {
t_17 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2422463b();
t_18 = __nm_seq(&*{a1.clone()}, &*{t_17});
if (t_18) != 0 {
r_28 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece();
} else {
t_19 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_kbea6c56e();
t_20 = __nm_seq(&*{a1.clone()}, &*{t_19});
if (t_20) != 0 {
r_27 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d();
} else {
t_21 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k0e919b2a();
t_22 = __nm_seq(&*{a1.clone()}, &*{t_21});
if (t_22) != 0 {
r_26 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504();
} else {
t_23 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_ke57e9df9();
t_24 = __nm_seq(&*{a1}, &*{t_23});
if (t_24) != 0 {
r_25 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504();
} else {
r_25 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k1b2d307c();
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
t_30 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k600eee10();
t_31 = __nm_seq(&*{a1.clone()}, &*{t_30});
if (t_31) != 0 {
r_44 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e();
} else {
t_32 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2422463b();
t_33 = __nm_seq(&*{a1.clone()}, &*{t_32});
if (t_33) != 0 {
r_43 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece();
} else {
t_34 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_kbea6c56e();
t_35 = __nm_seq(&*{a1.clone()}, &*{t_34});
if (t_35) != 0 {
r_42 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d();
} else {
t_36 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k0e919b2a();
t_37 = __nm_seq(&*{a1.clone()}, &*{t_36});
if (t_37) != 0 {
r_41 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504();
} else {
t_38 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_ke57e9df9();
t_39 = __nm_seq(&*{a1}, &*{t_38});
if (t_39) != 0 {
r_40 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504();
} else {
r_40 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k1b2d307c();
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
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e() -> Tstd_Option_4876a7a4 { __nm_konst(14466200821005713869u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece() -> Tstd_Option_4876a7a4 { __nm_konst(577919069059397198u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k600eee10__nm_init() -> Arc<String> {
return Arc::new(String::from("$id"));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k600eee10() -> Arc<String> { __nm_konst(13096644525641969665u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k600eee10", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k600eee10__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504() -> Tstd_Option_4876a7a4 { __nm_konst(8666276583706093735u64, "k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504", k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504__nm_init) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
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
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_39: Big = Big::default();
let mut t_40: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut r_48: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut r_49: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut r_50: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_54: Big = Big::default();
let mut t_55: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut r_58: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut r_59: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut r_60: Tstrata_types_Result_30827ff8 = Tstrata_types_Result_30827ff8::__nm_zero();
let mut tcp_a0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Big = Big::default();
let mut tcp_a3: Arc<String> = Arc::new(String::new());
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.tokenize/loop0/loop2");
t_0 = __nm_blt(a2.clone(), a1.clone());
if (t_0) != 0 {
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
r_50 = k_strata_kernel_model_core_tenant_rule_lan_dcbee1a2_u_k8930b05b();
} else {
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
t_27 = k_std_char_code_b1b749bb(x_16);
t_28 = Big::S(39i64);
t_29 = __nm_beq(t_27, t_28);
t_30 = k_std_char_code_b1b749bb(x_16);
t_31 = Big::S(92i64);
t_32 = __nm_beq(t_30, t_31);
t_33 = ((t_29) | (t_32));
if (t_33) != 0 {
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
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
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
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k014509c7();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k72a363d6();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k01b68498();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_kcc187679();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0;
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k19e92528();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0;
r_6 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c_k38e250d1();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0;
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_2: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_8: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_9: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_10: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Parser = Tstrata_kernel_model_core_tenant_rule_language_Parser::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.Parser.level_5/loop0");
t_0 = k_strata_kernel_model_core_tenant_rule_lan_ea08445f_u_k5a028126();
t_1 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(a1, t_0);
if (t_1.f_0) != 0 {
t_2 = k_strata_kernel_model_core_tenant_rule_lan_941e3562(t_1.f_1);
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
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
let mut t_0: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_4: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_8: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_11: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_14: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_16: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_18: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_21: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_24: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_26: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_28: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_31: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_34: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_36: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_41: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_44: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_46: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_48: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_49: Arc<String> = Arc::new(String::new());
let mut t_50: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_51: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_54: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_56: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_59: Arc<String> = Arc::new(String::new());
let mut t_60: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_61: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Tstd_Tuple2_ba8de39a = Tstd_Tuple2_ba8de39a::__nm_zero();
let mut t_64: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_68: Arc<String> = Arc::new(String::new());
let mut t_69: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_70: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut t_71: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_72: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_73: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_74: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_75: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_76: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_77: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut r_78: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
let mut v_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_81: Tstd_Tuple2_47d36745 = Tstd_Tuple2_47d36745::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(a0);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k514c69ef();
t_3 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_0.f_1, t_2);
if (t_3.f_0) != 0 {
t_4 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_3.f_1);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kba5ebee6();
t_7 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_6, v_1, v_5)) };
t_8 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_7)) };
r_11 = Tstd_Tuple2_47d36745 { f_0: t_8, f_1: t_4.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
t_12 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k826d7825();
t_13 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_3.f_1, t_12);
if (t_13.f_0) != 0 {
t_14 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_13.f_1);
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k618fe459();
t_17 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_16, v_1, v_15)) };
t_18 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_17)) };
r_21 = Tstd_Tuple2_47d36745 { f_0: t_18, f_1: t_14.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
t_22 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kf81f71e0();
t_23 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_13.f_1, t_22);
if (t_23.f_0) != 0 {
t_24 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_23.f_1);
{ let __nm_s = t_24.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k51483dc1();
t_27 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_26, v_1, v_25)) };
t_28 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_27)) };
r_31 = Tstd_Tuple2_47d36745 { f_0: t_28, f_1: t_24.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
t_32 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k1961900e();
t_33 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_23.f_1, t_32);
if (t_33.f_0) != 0 {
t_34 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_33.f_1);
{ let __nm_s = t_34.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_35 = __f0;
t_36 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k27fa976a();
t_37 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_36, v_1, v_35)) };
t_38 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_37)) };
r_41 = Tstd_Tuple2_47d36745 { f_0: t_38, f_1: t_34.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
t_42 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k9d981d82();
t_43 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_33.f_1, t_42);
if (t_43.f_0) != 0 {
t_44 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_43.f_1);
{ let __nm_s = t_44.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_45 = __f0;
t_46 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_kb694cbd3();
t_47 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_46, v_1, v_45)) };
t_48 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_47)) };
r_51 = Tstd_Tuple2_47d36745 { f_0: t_48, f_1: t_44.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
t_52 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k14b4c01e();
t_53 = k_strata_kernel_model_core_tenant_rule_lan_638b307c_u(t_43.f_1, t_52);
if (t_53.f_0) != 0 {
t_54 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_53.f_1);
{ let __nm_s = t_54.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_55 = __f0;
t_56 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k56b673c5();
t_57 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_56, v_1, v_55)) };
t_58 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_57)) };
r_61 = Tstd_Tuple2_47d36745 { f_0: t_58, f_1: t_54.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
t_62 = k_strata_kernel_model_core_tenant_rule_lan_eb8520c1_k6288bee0();
t_63 = k_strata_kernel_model_core_tenant_rule_lan_30d45805_u(t_53.f_1, t_62);
if (t_63.f_0) != 0 {
t_64 = k_strata_kernel_model_core_tenant_rule_lan_0e782069(t_63.f_1);
{ let __nm_s = t_64.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_65 = __f0;
t_66 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_1, v_65)) };
t_67 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_66)) };
r_70 = Tstd_Tuple2_47d36745 { f_0: t_67, f_1: t_64.f_1 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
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
let mut t_0: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_7: i64 = 0i64;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_10: u8 = 0u8;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_13: i64 = 0i64;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut r_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_17: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_23: i64 = 0i64;
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_26: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_29: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_32: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_36: u8 = 0u8;
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_39: i64 = 0i64;
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_42: Arc<String> = Arc::new(String::new());
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut r_45: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_46: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_47: u8 = 0u8;
let mut t_48: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_49: i64 = 0i64;
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_52: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_55: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_58: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_59: i64 = 0i64;
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_62: u8 = 0u8;
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_65: i64 = 0i64;
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_71: i64 = 0i64;
let mut t_72: u8 = 0u8;
let mut t_73: u8 = 0u8;
let mut r_74: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_75: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_76: u8 = 0u8;
let mut t_77: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_78: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_81: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_84: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_85: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_88: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_91: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_92: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_93: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_94: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
t_0 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_1 = __f0;
if (v_1) != 0 {
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_2 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_3 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_2, a0);
r_91 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_3)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_6 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_5, a0);
r_91 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_6)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
t_8 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_9 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_8, a0);
r_32 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_9)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_12 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_11, a0);
r_32 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_12)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_13 = __f0;
t_14 = (((v_7) < (v_13)) as u8);
if (t_14) != 0 {
r_17 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k91463efe();
} else {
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
__nm_Tstrata_types_Value::C3(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_22 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_21, a0);
r_32 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_22)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_23 = __f0;
t_24 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_25 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_24, a0);
r_32 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_25)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_26 = __f0;
t_27 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_28 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_27, a0);
r_32 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_28)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_29 = __f0;
t_30 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_31 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_30, a0);
r_32 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_31)) };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_32;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_33 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
t_34 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_35 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_34, a0);
r_58 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_35)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_36 = __f0;
t_37 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_38 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_37, a0);
r_58 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_38)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_39 = __f0;
t_40 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_41 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_40, a0);
r_58 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_41)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_42 = __f0;
t_43 = __nm_slt(&*{v_33.clone()}, &*{v_42.clone()});
if (t_43) != 0 {
r_46 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k91463efe();
} else {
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
__nm_Tstrata_types_Value::C4(__f0) => {
v_49 = __f0;
t_50 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_51 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_50, a0);
r_58 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_51)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_52 = __f0;
t_53 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_54 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_53, a0);
r_58 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_54)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_55 = __f0;
t_56 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_57 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_56, a0);
r_58 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_57)) };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_58;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_59 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
t_60 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_61 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_60, a0);
r_84 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_61)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_62 = __f0;
t_63 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_64 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_63, a0);
r_84 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_64)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_65 = __f0;
t_66 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_67 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_66, a0);
r_84 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_67)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_68 = __f0;
t_69 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_70 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_69, a0);
r_84 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_70)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_71 = __f0;
t_72 = (((v_59) < (v_71)) as u8);
if (t_72) != 0 {
r_75 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k91463efe();
} else {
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
__nm_Tstrata_types_Value::C5(__f0) => {
v_78 = __f0;
t_79 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_80 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_79, a0);
r_84 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_80)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_81 = __f0;
t_82 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_83 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_82, a0);
r_84 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_83)) };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_84;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_85 = __f0.clone();
t_86 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_87 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_86, a0);
r_91 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_87)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_88 = __f0.clone();
t_89 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k9a82f347();
t_90 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(t_89, a0);
r_91 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_90)) };
}
_ => {
__nm_trap();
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
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut v_1: u8 = 0u8;
let mut r_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut t_4: Big = Big::default();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: u32 = 0u32;
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut x_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_24: Big = Big::default();
let mut t_25: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut r_26: Arc<String> = Arc::new(String::new());
let mut r_27: Arc<String> = Arc::new(String::new());
let mut r_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut v_31: i64 = 0i64;
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Big = Big::default();
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut v_38: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Big = Big::default();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut v_45: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Big = Big::default();
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut t_56: Big = Big::default();
let mut t_57: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut r_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut r_63: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
t_0 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k0e070ce1();
r_63 = __nm_cat(a1, &*{t_0});
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1 = __f0;
if (v_1) != 0 {
r_2 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k8cfb124b();
} else {
r_2 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_kd8781062();
}
r_63 = __nm_cat(a1, &*{r_2});
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0;
t_4 = __nm_bofs(((v_3) as i128));
t_5 = __nm_bdec(t_4);
r_63 = __nm_cat(a1, &*{t_5});
}
__nm_Tstrata_types_Value::C3(__f0) => {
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
t_19 = Big::S(92i64);
t_20 = __nm_beq(x_16.clone(), t_19);
if (t_20) != 0 {
r_27 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k6748a193();
} else {
t_21 = Big::S(10i64);
t_22 = __nm_beq(x_16, t_21);
if (t_22) != 0 {
r_26 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k2eab5cb7();
} else {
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
let mut t_0: Big = Big::default();
t_0 = k_std_str_grapheme_count_2b5b6d92(a0);
if (((__nm_blt(t_0.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.graphemes", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
return ((__nm_btos(t_0)) as i64);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_fe32428b(mut a0: Tstrata_kernel_model_core_tenant_rule_language_Parser) -> Tstd_Tuple2_9214bf06 {
let mut x_0: Tstd_Tuple2_97668a25 = Tstd_Tuple2_97668a25::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>);
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_6: Tstrata_kernel_model_core_tenant_rule_language_Token = Tstrata_kernel_model_core_tenant_rule_language_Token::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_9: i64 = 0i64;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>);
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>);
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>);
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_27: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
let mut r_28: Tstd_Tuple2_9214bf06 = Tstd_Tuple2_9214bf06::__nm_zero();
x_0 = k_strata_kernel_model_core_tenant_rule_lan_4eee708b(a0);
{ let __nm_s = x_0.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ae9e396::C0 => {
t_1 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b_kc0230e9c();
t_2 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_3 = k_strata_kernel_debug_option_ebf99868_u(t_2, x_0.f_0);
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_4)) };
r_28 = Tstd_Tuple2_9214bf06 { f_0: t_5, f_1: x_0.f_1 };
}
__nm_Tstd_Option_2ae9e396::C1(__f0) => {
v_6 = __f0.clone();
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C0(__f0) => {
v_7 = __f0;
t_8 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_7)) };
r_27 = Tstd_Tuple2_9214bf06 { f_0: t_8, f_1: x_0.f_1 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C1(__f0) => {
v_9 = __f0;
t_10 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b_kc0230e9c();
t_11 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_12 = k_strata_kernel_debug_option_ebf99868_u(t_11, x_0.f_0);
t_13 = __nm_cat(t_10, &*{t_12});
t_14 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_13)) };
r_27 = Tstd_Tuple2_9214bf06 { f_0: t_14, f_1: x_0.f_1 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C2(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b_kc0230e9c();
t_17 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_18 = k_strata_kernel_debug_option_ebf99868_u(t_17, x_0.f_0);
t_19 = __nm_cat(t_16, &*{t_18});
t_20 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_19)) };
r_27 = Tstd_Tuple2_9214bf06 { f_0: t_20, f_1: x_0.f_1 };
}
__nm_Tstrata_kernel_model_core_tenant_rule_language_Token::C3(__f0) => {
v_21 = __f0;
t_22 = k_strata_kernel_model_core_tenant_rule_lan_fe32428b_kc0230e9c();
t_23 = { (Arc::new(move |_a0: Tstrata_kernel_model_core_tenant_rule_language_Token| -> Arc<String> { k_strata_kernel_debug_model_core_tenant_ru_eb124835(_a0) }) as Arc<dyn Fn(Tstrata_kernel_model_core_tenant_rule_language_Token) -> Arc<String>>) };
t_24 = k_strata_kernel_debug_option_ebf99868_u(t_23, x_0.f_0);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_25)) };
r_27 = Tstd_Tuple2_9214bf06 { f_0: t_26, f_1: x_0.f_1 };
}
_ => {
__nm_trap();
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

