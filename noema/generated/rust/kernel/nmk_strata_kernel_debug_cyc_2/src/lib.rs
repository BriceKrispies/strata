#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_model::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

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
pub struct Tstrata_kernel_model_core_tenant_rule_language_Parser {
pub f_0: Arc<Vec<Tstrata_kernel_model_core_tenant_rule_language_Token>>,
pub f_1: Big,
}

impl Tstrata_kernel_model_core_tenant_rule_language_Parser {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_Parser { f_0: Arc::new(Vec::new()), f_1: Big::default() } }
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

pub fn k_strata_kernel_debug_array_0976565c_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationLeg>>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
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
t_0 = k_strata_kernel_debug_array_0976565c_u_k2125db04();
t_1 = k_strata_kernel_debug_array_0976565c_u_k5a9939d8();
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
t_9 = k_strata_kernel_debug_array_0976565c_u_k8c774845();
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
r_14 = k_strata_kernel_debug_array_0976565c_u_k6d89778f();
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
t_16 = k_strata_kernel_debug_array_0976565c_u_k255ec9d4();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_0976565c_u_k2125db04__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_0976565c_u_k2125db04() -> Arc<String> { __nm_konst(15180671365007632960u64, "k_strata_kernel_debug_array_0976565c_u_k2125db04", k_strata_kernel_debug_array_0976565c_u_k2125db04__nm_init) }

fn k_strata_kernel_debug_array_0976565c_u_k255ec9d4__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_0976565c_u_k255ec9d4() -> Arc<String> { __nm_konst(8763532936586258008u64, "k_strata_kernel_debug_array_0976565c_u_k255ec9d4", k_strata_kernel_debug_array_0976565c_u_k255ec9d4__nm_init) }

fn k_strata_kernel_debug_array_0976565c_u_k6d89778f__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_0976565c_u_k6d89778f() -> Arc<String> { __nm_konst(4909453033431795224u64, "k_strata_kernel_debug_array_0976565c_u_k6d89778f", k_strata_kernel_debug_array_0976565c_u_k6d89778f__nm_init) }

fn k_strata_kernel_debug_array_0976565c_u_k8c774845__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_0976565c_u_k8c774845() -> Arc<String> { __nm_konst(3279350974352518601u64, "k_strata_kernel_debug_array_0976565c_u_k8c774845", k_strata_kernel_debug_array_0976565c_u_k8c774845__nm_init) }

pub fn k_strata_kernel_debug_array_18f53501_u(mut a0: Arc<dyn Fn(Tstrata_types_UiField) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_UiField>>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_UiField = Tstrata_types_UiField::__nm_zero();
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
t_0 = k_strata_kernel_debug_array_18f53501_u_kc4ef9b47();
t_1 = k_strata_kernel_debug_array_18f53501_u_k8d936342();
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
t_9 = k_strata_kernel_debug_array_18f53501_u_k9069840b();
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
r_14 = k_strata_kernel_debug_array_18f53501_u_k23e32a99();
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
t_16 = k_strata_kernel_debug_array_18f53501_u_ka821afe2();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_18f53501_u_k23e32a99__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_18f53501_u_k23e32a99() -> Arc<String> { __nm_konst(2045388116528514234u64, "k_strata_kernel_debug_array_18f53501_u_k23e32a99", k_strata_kernel_debug_array_18f53501_u_k23e32a99__nm_init) }

fn k_strata_kernel_debug_array_18f53501_u_k9069840b__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_18f53501_u_k9069840b() -> Arc<String> { __nm_konst(17386315937106159144u64, "k_strata_kernel_debug_array_18f53501_u_k9069840b", k_strata_kernel_debug_array_18f53501_u_k9069840b__nm_init) }

fn k_strata_kernel_debug_array_18f53501_u_ka821afe2__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_18f53501_u_ka821afe2() -> Arc<String> { __nm_konst(16937279003046170461u64, "k_strata_kernel_debug_array_18f53501_u_ka821afe2", k_strata_kernel_debug_array_18f53501_u_ka821afe2__nm_init) }

fn k_strata_kernel_debug_array_18f53501_u_kc4ef9b47__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_18f53501_u_kc4ef9b47() -> Arc<String> { __nm_konst(16265032390833213076u64, "k_strata_kernel_debug_array_18f53501_u_kc4ef9b47", k_strata_kernel_debug_array_18f53501_u_kc4ef9b47__nm_init) }

pub fn k_strata_kernel_debug_array_2293952b(mut a0: Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<String>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<String>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_UiOption>>| -> Arc<String> { k_strata_kernel_debug_array_2293952b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<String>>) };
}

fn k_strata_kernel_debug_array_2293952b_k1544122e__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_2293952b_k1544122e() -> Arc<String> { __nm_konst(15537188247887695302u64, "k_strata_kernel_debug_array_2293952b_k1544122e", k_strata_kernel_debug_array_2293952b_k1544122e__nm_init) }

fn k_strata_kernel_debug_array_2293952b_k5ea5f581__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_2293952b_k5ea5f581() -> Arc<String> { __nm_konst(13206948655402971468u64, "k_strata_kernel_debug_array_2293952b_k5ea5f581", k_strata_kernel_debug_array_2293952b_k5ea5f581__nm_init) }

fn k_strata_kernel_debug_array_2293952b_k76e728d3__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_2293952b_k76e728d3() -> Arc<String> { __nm_konst(17618913545154351336u64, "k_strata_kernel_debug_array_2293952b_k76e728d3", k_strata_kernel_debug_array_2293952b_k76e728d3__nm_init) }

fn k_strata_kernel_debug_array_2293952b_k8f5d5fb5__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_2293952b_k8f5d5fb5() -> Arc<String> { __nm_konst(501860394958909492u64, "k_strata_kernel_debug_array_2293952b_k8f5d5fb5", k_strata_kernel_debug_array_2293952b_k8f5d5fb5__nm_init) }

pub fn k_strata_kernel_debug_array_2293952b_l_0(mut cp_8: Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<String>>, mut a0: Arc<Vec<Tstrata_types_UiOption>>) -> Arc<String> {
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstrata_types_UiOption = Tstrata_types_UiOption::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut x_9: Arc<String> = Arc::new(String::new());
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut r_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
t_1 = k_strata_kernel_debug_array_2293952b_k1544122e();
t_2 = k_strata_kernel_debug_array_2293952b_k166c36bf();
t_3 = t_2;
t_5 = 0u64;
t_6 = (a0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.array");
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
v_10 = __f0;
t_11 = k_strata_kernel_debug_array_2293952b_k8f5d5fb5();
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
r_16 = k_strata_kernel_debug_array_2293952b_k5ea5f581();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_15 = __f0;
r_16 = v_15;
}
_ => {
__nm_trap();
}
}
}
t_17 = __nm_cat(t_1, &*{r_16});
t_18 = k_strata_kernel_debug_array_2293952b_k76e728d3();
return __nm_cat(t_17, &*{t_18});
}

pub fn k_strata_kernel_debug_array_6462ce2f_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationInput>>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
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
t_0 = k_strata_kernel_debug_array_6462ce2f_u_k11b9938e();
t_1 = k_strata_kernel_debug_array_6462ce2f_u_k114e1d02();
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
t_9 = k_strata_kernel_debug_array_6462ce2f_u_k0460f9a9();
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
r_14 = k_strata_kernel_debug_array_6462ce2f_u_k6f3ac4b2();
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
t_16 = k_strata_kernel_debug_array_6462ce2f_u_k17ac9210();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_6462ce2f_u_k0460f9a9__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_6462ce2f_u_k0460f9a9() -> Arc<String> { __nm_konst(1235665934018881412u64, "k_strata_kernel_debug_array_6462ce2f_u_k0460f9a9", k_strata_kernel_debug_array_6462ce2f_u_k0460f9a9__nm_init) }

fn k_strata_kernel_debug_array_6462ce2f_u_k11b9938e__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_6462ce2f_u_k11b9938e() -> Arc<String> { __nm_konst(13892346728103869095u64, "k_strata_kernel_debug_array_6462ce2f_u_k11b9938e", k_strata_kernel_debug_array_6462ce2f_u_k11b9938e__nm_init) }

fn k_strata_kernel_debug_array_6462ce2f_u_k17ac9210__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_6462ce2f_u_k17ac9210() -> Arc<String> { __nm_konst(690296562195663871u64, "k_strata_kernel_debug_array_6462ce2f_u_k17ac9210", k_strata_kernel_debug_array_6462ce2f_u_k17ac9210__nm_init) }

fn k_strata_kernel_debug_array_6462ce2f_u_k6f3ac4b2__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_6462ce2f_u_k6f3ac4b2() -> Arc<String> { __nm_konst(6035195273895835405u64, "k_strata_kernel_debug_array_6462ce2f_u_k6f3ac4b2", k_strata_kernel_debug_array_6462ce2f_u_k6f3ac4b2__nm_init) }

pub fn k_strata_kernel_debug_array_7d70232b_u(mut a0: Arc<dyn Fn(Tstrata_types_EntityRef) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_EntityRef>>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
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
t_0 = k_strata_kernel_debug_array_7d70232b_u_ka74d7b59();
t_1 = k_strata_kernel_debug_array_7d70232b_u_k9a2145c9();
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
t_9 = k_strata_kernel_debug_array_7d70232b_u_k5353074c();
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
r_14 = k_strata_kernel_debug_array_7d70232b_u_kb65fd474();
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
t_16 = k_strata_kernel_debug_array_7d70232b_u_keb2feb3e();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_7d70232b_u_k5353074c__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_7d70232b_u_k5353074c() -> Arc<String> { __nm_konst(7735849568891256337u64, "k_strata_kernel_debug_array_7d70232b_u_k5353074c", k_strata_kernel_debug_array_7d70232b_u_k5353074c__nm_init) }

fn k_strata_kernel_debug_array_7d70232b_u_ka74d7b59__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_7d70232b_u_ka74d7b59() -> Arc<String> { __nm_konst(6786799642811878195u64, "k_strata_kernel_debug_array_7d70232b_u_ka74d7b59", k_strata_kernel_debug_array_7d70232b_u_ka74d7b59__nm_init) }

fn k_strata_kernel_debug_array_7d70232b_u_kb65fd474__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_7d70232b_u_kb65fd474() -> Arc<String> { __nm_konst(2008747263705081762u64, "k_strata_kernel_debug_array_7d70232b_u_kb65fd474", k_strata_kernel_debug_array_7d70232b_u_kb65fd474__nm_init) }

fn k_strata_kernel_debug_array_7d70232b_u_keb2feb3e__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_7d70232b_u_keb2feb3e() -> Arc<String> { __nm_konst(10557092560770802716u64, "k_strata_kernel_debug_array_7d70232b_u_keb2feb3e", k_strata_kernel_debug_array_7d70232b_u_keb2feb3e__nm_init) }

pub fn k_strata_kernel_debug_array_83cba083_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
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
t_0 = k_strata_kernel_debug_array_83cba083_u_k86c62504();
t_1 = k_strata_kernel_debug_array_83cba083_u_ke267f1a1();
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
t_9 = k_strata_kernel_debug_array_83cba083_u_kddb477ab();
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
r_14 = k_strata_kernel_debug_array_83cba083_u_k8de1f12c();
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
t_16 = k_strata_kernel_debug_array_83cba083_u_k1cbafa90();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_83cba083_u_k1cbafa90__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_83cba083_u_k1cbafa90() -> Arc<String> { __nm_konst(12279079251282555440u64, "k_strata_kernel_debug_array_83cba083_u_k1cbafa90", k_strata_kernel_debug_array_83cba083_u_k1cbafa90__nm_init) }

fn k_strata_kernel_debug_array_83cba083_u_k86c62504__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_83cba083_u_k86c62504() -> Arc<String> { __nm_konst(18037008494629498468u64, "k_strata_kernel_debug_array_83cba083_u_k86c62504", k_strata_kernel_debug_array_83cba083_u_k86c62504__nm_init) }

fn k_strata_kernel_debug_array_83cba083_u_k8de1f12c__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_83cba083_u_k8de1f12c() -> Arc<String> { __nm_konst(15333491372207063161u64, "k_strata_kernel_debug_array_83cba083_u_k8de1f12c", k_strata_kernel_debug_array_83cba083_u_k8de1f12c__nm_init) }

fn k_strata_kernel_debug_array_83cba083_u_kddb477ab__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_83cba083_u_kddb477ab() -> Arc<String> { __nm_konst(10030118087237159907u64, "k_strata_kernel_debug_array_83cba083_u_kddb477ab", k_strata_kernel_debug_array_83cba083_u_kddb477ab__nm_init) }

pub fn k_strata_kernel_debug_array_8d4bb1d4_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_TenantOperationCondition>>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_TenantOperationCondition = Tstrata_types_TenantOperationCondition::__nm_zero();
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
t_0 = k_strata_kernel_debug_array_8d4bb1d4_u_k53f0727c();
t_1 = k_strata_kernel_debug_array_8d4bb1d4_u_k08a7dbc6();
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
t_9 = k_strata_kernel_debug_array_8d4bb1d4_u_kf4e81285();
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
r_14 = k_strata_kernel_debug_array_8d4bb1d4_u_k6a82e4b7();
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
t_16 = k_strata_kernel_debug_array_8d4bb1d4_u_k75748d8c();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_array_8d4bb1d4_u_k53f0727c__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_debug_array_8d4bb1d4_u_k53f0727c() -> Arc<String> { __nm_konst(10823182969192382515u64, "k_strata_kernel_debug_array_8d4bb1d4_u_k53f0727c", k_strata_kernel_debug_array_8d4bb1d4_u_k53f0727c__nm_init) }

fn k_strata_kernel_debug_array_8d4bb1d4_u_k6a82e4b7__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_array_8d4bb1d4_u_k6a82e4b7() -> Arc<String> { __nm_konst(4213059147096717089u64, "k_strata_kernel_debug_array_8d4bb1d4_u_k6a82e4b7", k_strata_kernel_debug_array_8d4bb1d4_u_k6a82e4b7__nm_init) }

fn k_strata_kernel_debug_array_8d4bb1d4_u_k75748d8c__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_debug_array_8d4bb1d4_u_k75748d8c() -> Arc<String> { __nm_konst(8805576927321102941u64, "k_strata_kernel_debug_array_8d4bb1d4_u_k75748d8c", k_strata_kernel_debug_array_8d4bb1d4_u_k75748d8c__nm_init) }

fn k_strata_kernel_debug_array_8d4bb1d4_u_kf4e81285__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_array_8d4bb1d4_u_kf4e81285() -> Arc<String> { __nm_konst(11115899012584053403u64, "k_strata_kernel_debug_array_8d4bb1d4_u_kf4e81285", k_strata_kernel_debug_array_8d4bb1d4_u_kf4e81285__nm_init) }

pub fn k_strata_kernel_debug_array_c5ae3805_u(mut a0: Arc<dyn Fn(Tstrata_types_Permission) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Permission>>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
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
t_0 = k_strata_kernel_debug_array_c5ae3805_u_k90d97a09();
t_1 = k_strata_kernel_debug_array_c5ae3805_u_kdb564ec4();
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

pub fn k_strata_kernel_debug_map_5a23b334(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>> { k_strata_kernel_debug_map_5a23b334_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>>) };
}

fn k_strata_kernel_debug_map_5a23b334_k09a428c9__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_5a23b334_k09a428c9() -> Arc<String> { __nm_konst(16090624954883608953u64, "k_strata_kernel_debug_map_5a23b334_k09a428c9", k_strata_kernel_debug_map_5a23b334_k09a428c9__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_k6534543b__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_5a23b334_k6534543b() -> Arc<String> { __nm_konst(2507798054516409684u64, "k_strata_kernel_debug_map_5a23b334_k6534543b", k_strata_kernel_debug_map_5a23b334_k6534543b__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_kb158c4bf__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_5a23b334_kb158c4bf() -> Arc<String> { __nm_konst(3335363241269652223u64, "k_strata_kernel_debug_map_5a23b334_kb158c4bf", k_strata_kernel_debug_map_5a23b334_kb158c4bf__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_kd62200ce__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_5a23b334_kd62200ce() -> Arc<String> { __nm_konst(3050987719009075526u64, "k_strata_kernel_debug_map_5a23b334_kd62200ce", k_strata_kernel_debug_map_5a23b334_kd62200ce__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_ke7e17e1a__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_5a23b334_ke7e17e1a() -> Arc<String> { __nm_konst(3044927671628653397u64, "k_strata_kernel_debug_map_5a23b334_ke7e17e1a", k_strata_kernel_debug_map_5a23b334_ke7e17e1a__nm_init) }

pub fn k_strata_kernel_debug_map_5a23b334_l_0(mut cp_26: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>> {
return { let __c0 = cp_26; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<String> { k_strata_kernel_debug_map_5a23b334_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>) };
}

pub fn k_strata_kernel_debug_map_5a23b334_l_1(mut cp_10: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut cp_14: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a0: Tstd_Map_f7883c28) -> Arc<String> {
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_6: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut x_16: Arc<String> = Arc::new(String::new());
let mut v_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut r_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_22: Arc<String> = Arc::new(String::new());
let mut r_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
t_2 = k_strata_kernel_debug_map_5a23b334_ke7e17e1a();
t_3 = k_std_map_entries_6e086e87(a0);
t_4 = k_strata_kernel_debug_map_5a23b334_k3eb827ef();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.debug.map");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_11 = (&*(cp_10.clone()))(t_6.f_0);
t_12 = k_strata_kernel_debug_map_5a23b334_k09a428c9();
t_13 = __nm_cat(t_11, &*{t_12});
t_15 = (&*(cp_14.clone()))(t_6.f_1);
x_16 = __nm_cat(t_13, &*{t_15});
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_16)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0;
t_18 = k_strata_kernel_debug_map_5a23b334_k6534543b();
t_19 = __nm_cat(v_17, &*{t_18});
t_20 = __nm_cat(t_19, &*{x_16});
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_21;
t_7 = (t_7).wrapping_add(1u64);
}
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = k_strata_kernel_debug_map_5a23b334_kd62200ce();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_22 = __f0;
r_23 = v_22;
}
_ => {
__nm_trap();
}
}
}
t_24 = __nm_cat(t_2, &*{r_23});
t_25 = k_strata_kernel_debug_map_5a23b334_kb158c4bf();
return __nm_cat(t_24, &*{t_25});
}

pub fn k_strata_kernel_debug_map_5a23b334_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a1: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a2: Tstd_Map_f7883c28) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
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
t_0 = k_strata_kernel_debug_map_5a23b334_u_k6da992dc();
t_1 = k_std_map_entries_6e086e87(a2);
t_2 = k_strata_kernel_debug_map_5a23b334_u_k3b61a6d9();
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
t_9 = k_strata_kernel_debug_map_5a23b334_u_kcc3c4ba9();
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
t_14 = k_strata_kernel_debug_map_5a23b334_u_k6c8879f4();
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
r_19 = k_strata_kernel_debug_map_5a23b334_u_k8878c4e5();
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
t_21 = k_strata_kernel_debug_map_5a23b334_u_k120cbc6b();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_map_5a23b334_u_k120cbc6b__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_5a23b334_u_k120cbc6b() -> Arc<String> { __nm_konst(12205639934852275478u64, "k_strata_kernel_debug_map_5a23b334_u_k120cbc6b", k_strata_kernel_debug_map_5a23b334_u_k120cbc6b__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_u_k6c8879f4__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_5a23b334_u_k6c8879f4() -> Arc<String> { __nm_konst(9906796273636212908u64, "k_strata_kernel_debug_map_5a23b334_u_k6c8879f4", k_strata_kernel_debug_map_5a23b334_u_k6c8879f4__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_u_k6da992dc__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_5a23b334_u_k6da992dc() -> Arc<String> { __nm_konst(2873305654392617924u64, "k_strata_kernel_debug_map_5a23b334_u_k6da992dc", k_strata_kernel_debug_map_5a23b334_u_k6da992dc__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_u_k8878c4e5__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_5a23b334_u_k8878c4e5() -> Arc<String> { __nm_konst(409297878495467968u64, "k_strata_kernel_debug_map_5a23b334_u_k8878c4e5", k_strata_kernel_debug_map_5a23b334_u_k8878c4e5__nm_init) }

fn k_strata_kernel_debug_map_5a23b334_u_kcc3c4ba9__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_5a23b334_u_kcc3c4ba9() -> Arc<String> { __nm_konst(14805639274958547092u64, "k_strata_kernel_debug_map_5a23b334_u_kcc3c4ba9", k_strata_kernel_debug_map_5a23b334_u_kcc3c4ba9__nm_init) }

pub fn k_strata_kernel_debug_map_82f7c0fc_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>, mut a1: Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Arc<String>>, mut a2: Tstd_Map_b6eb4a85) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_36398dd8>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstd_Tuple2_36398dd8 = Tstd_Tuple2_36398dd8::__nm_zero();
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
t_0 = k_strata_kernel_debug_map_82f7c0fc_u_k1493fcd0();
t_1 = k_std_map_entries_00560616(a2);
t_2 = k_strata_kernel_debug_map_82f7c0fc_u_kba4aa7ad();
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
t_9 = k_strata_kernel_debug_map_82f7c0fc_u_kacb761f8();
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
t_14 = k_strata_kernel_debug_map_82f7c0fc_u_k7343b55f();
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
r_19 = k_strata_kernel_debug_map_82f7c0fc_u_kddcb7f47();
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
t_21 = k_strata_kernel_debug_map_82f7c0fc_u_k32ad2875();
return __nm_cat(t_20, &*{t_21});
}

fn k_strata_kernel_debug_map_82f7c0fc_u_k1493fcd0__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_map_82f7c0fc_u_k1493fcd0() -> Arc<String> { __nm_konst(2484292127195807346u64, "k_strata_kernel_debug_map_82f7c0fc_u_k1493fcd0", k_strata_kernel_debug_map_82f7c0fc_u_k1493fcd0__nm_init) }

fn k_strata_kernel_debug_map_82f7c0fc_u_k32ad2875__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_map_82f7c0fc_u_k32ad2875() -> Arc<String> { __nm_konst(4849413640890078325u64, "k_strata_kernel_debug_map_82f7c0fc_u_k32ad2875", k_strata_kernel_debug_map_82f7c0fc_u_k32ad2875__nm_init) }

fn k_strata_kernel_debug_map_82f7c0fc_u_k7343b55f__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_map_82f7c0fc_u_k7343b55f() -> Arc<String> { __nm_konst(1529824730606244592u64, "k_strata_kernel_debug_map_82f7c0fc_u_k7343b55f", k_strata_kernel_debug_map_82f7c0fc_u_k7343b55f__nm_init) }

fn k_strata_kernel_debug_map_82f7c0fc_u_kacb761f8__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_debug_map_82f7c0fc_u_kacb761f8() -> Arc<String> { __nm_konst(17744057366020412823u64, "k_strata_kernel_debug_map_82f7c0fc_u_kacb761f8", k_strata_kernel_debug_map_82f7c0fc_u_kacb761f8__nm_init) }

fn k_strata_kernel_debug_map_82f7c0fc_u_kddcb7f47__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_map_82f7c0fc_u_kddcb7f47() -> Arc<String> { __nm_konst(196163414795759528u64, "k_strata_kernel_debug_map_82f7c0fc_u_kddcb7f47", k_strata_kernel_debug_map_82f7c0fc_u_kddcb7f47__nm_init) }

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

pub fn k_strata_kernel_debug_option_0264567f_u(mut a0: Arc<dyn Fn(Tstrata_types_UiErrorField) -> Arc<String>>, mut a1: Tstd_Option_d20b2e08) -> Arc<String> {
let mut v_0: Tstrata_types_UiErrorField = Tstrata_types_UiErrorField::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d20b2e08::C0 => {
r_5 = k_strata_kernel_debug_option_0264567f_u_k5d82ee86();
}
__nm_Tstd_Option_d20b2e08::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_0264567f_u_k23d6dc04();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_0264567f_u_kae9b5945();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_0264567f_u_k23d6dc04__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_0264567f_u_k23d6dc04() -> Arc<String> { __nm_konst(17551190527910257639u64, "k_strata_kernel_debug_option_0264567f_u_k23d6dc04", k_strata_kernel_debug_option_0264567f_u_k23d6dc04__nm_init) }

fn k_strata_kernel_debug_option_0264567f_u_k5d82ee86__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_0264567f_u_k5d82ee86() -> Arc<String> { __nm_konst(549475132468576872u64, "k_strata_kernel_debug_option_0264567f_u_k5d82ee86", k_strata_kernel_debug_option_0264567f_u_k5d82ee86__nm_init) }

fn k_strata_kernel_debug_option_0264567f_u_kae9b5945__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_0264567f_u_kae9b5945() -> Arc<String> { __nm_konst(10599479693745525745u64, "k_strata_kernel_debug_option_0264567f_u_kae9b5945", k_strata_kernel_debug_option_0264567f_u_kae9b5945__nm_init) }

pub fn k_strata_kernel_debug_option_150f0175_u(mut a0: Arc<dyn Fn(Tstrata_types_UiWhenRefused) -> Arc<String>>, mut a1: Tstd_Option_3624ff86) -> Arc<String> {
let mut v_0: Tstrata_types_UiWhenRefused = Tstrata_types_UiWhenRefused::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3624ff86::C0 => {
r_5 = k_strata_kernel_debug_option_150f0175_u_kac232605();
}
__nm_Tstd_Option_3624ff86::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_150f0175_u_k3ffb06a2();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_150f0175_u_k1b26eaa1();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_150f0175_u_k1b26eaa1__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_150f0175_u_k1b26eaa1() -> Arc<String> { __nm_konst(807584685879853635u64, "k_strata_kernel_debug_option_150f0175_u_k1b26eaa1", k_strata_kernel_debug_option_150f0175_u_k1b26eaa1__nm_init) }

fn k_strata_kernel_debug_option_150f0175_u_k3ffb06a2__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_150f0175_u_k3ffb06a2() -> Arc<String> { __nm_konst(1943327779268789826u64, "k_strata_kernel_debug_option_150f0175_u_k3ffb06a2", k_strata_kernel_debug_option_150f0175_u_k3ffb06a2__nm_init) }

fn k_strata_kernel_debug_option_150f0175_u_kac232605__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_150f0175_u_kac232605() -> Arc<String> { __nm_konst(5757469794983786498u64, "k_strata_kernel_debug_option_150f0175_u_kac232605", k_strata_kernel_debug_option_150f0175_u_kac232605__nm_init) }

pub fn k_strata_kernel_debug_option_2bef3ed3_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>>, mut a1: Tstd_Option_95a49c0d) -> Arc<String> {
let mut v_0: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_95a49c0d::C0 => {
r_5 = k_strata_kernel_debug_option_2bef3ed3_u_ka1e8f467();
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_2bef3ed3_u_ke0689f9a();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_2bef3ed3_u_k5fc91b08();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_2bef3ed3_u_k5fc91b08__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_2bef3ed3_u_k5fc91b08() -> Arc<String> { __nm_konst(15146126862700580537u64, "k_strata_kernel_debug_option_2bef3ed3_u_k5fc91b08", k_strata_kernel_debug_option_2bef3ed3_u_k5fc91b08__nm_init) }

fn k_strata_kernel_debug_option_2bef3ed3_u_ka1e8f467__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_2bef3ed3_u_ka1e8f467() -> Arc<String> { __nm_konst(12103705211241049195u64, "k_strata_kernel_debug_option_2bef3ed3_u_ka1e8f467", k_strata_kernel_debug_option_2bef3ed3_u_ka1e8f467__nm_init) }

fn k_strata_kernel_debug_option_2bef3ed3_u_ke0689f9a__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_2bef3ed3_u_ke0689f9a() -> Arc<String> { __nm_konst(1465305140293137829u64, "k_strata_kernel_debug_option_2bef3ed3_u_ke0689f9a", k_strata_kernel_debug_option_2bef3ed3_u_ke0689f9a__nm_init) }

pub fn k_strata_kernel_debug_option_2cf76081_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerExpiry) -> Arc<String>>, mut a1: Tstd_Option_28ed1865) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerExpiry = Tstrata_types_LedgerExpiry::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28ed1865::C0 => {
r_5 = k_strata_kernel_debug_option_2cf76081_u_kf6eccd19();
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_2cf76081_u_ke2bb7948();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_2cf76081_u_k62f5ddb0();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_2cf76081_u_k62f5ddb0__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_2cf76081_u_k62f5ddb0() -> Arc<String> { __nm_konst(8021534497866151296u64, "k_strata_kernel_debug_option_2cf76081_u_k62f5ddb0", k_strata_kernel_debug_option_2cf76081_u_k62f5ddb0__nm_init) }

fn k_strata_kernel_debug_option_2cf76081_u_ke2bb7948__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_2cf76081_u_ke2bb7948() -> Arc<String> { __nm_konst(16188750526761604544u64, "k_strata_kernel_debug_option_2cf76081_u_ke2bb7948", k_strata_kernel_debug_option_2cf76081_u_ke2bb7948__nm_init) }

fn k_strata_kernel_debug_option_2cf76081_u_kf6eccd19__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_2cf76081_u_kf6eccd19() -> Arc<String> { __nm_konst(10003283438195454212u64, "k_strata_kernel_debug_option_2cf76081_u_kf6eccd19", k_strata_kernel_debug_option_2cf76081_u_kf6eccd19__nm_init) }

pub fn k_strata_kernel_debug_option_2ff81389_u(mut a0: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>, mut a1: Tstd_Option_41bef1c5) -> Arc<String> {
let mut v_0: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_41bef1c5::C0 => {
r_5 = k_strata_kernel_debug_option_2ff81389_u_k9f060e84();
}
__nm_Tstd_Option_41bef1c5::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_2ff81389_u_ka37b07a4();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_2ff81389_u_kbe6f0359();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_2ff81389_u_k9f060e84__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_2ff81389_u_k9f060e84() -> Arc<String> { __nm_konst(16358397128007317889u64, "k_strata_kernel_debug_option_2ff81389_u_k9f060e84", k_strata_kernel_debug_option_2ff81389_u_k9f060e84__nm_init) }

fn k_strata_kernel_debug_option_2ff81389_u_ka37b07a4__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_2ff81389_u_ka37b07a4() -> Arc<String> { __nm_konst(16343201467711660594u64, "k_strata_kernel_debug_option_2ff81389_u_ka37b07a4", k_strata_kernel_debug_option_2ff81389_u_ka37b07a4__nm_init) }

fn k_strata_kernel_debug_option_2ff81389_u_kbe6f0359__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_2ff81389_u_kbe6f0359() -> Arc<String> { __nm_konst(8616006902196711000u64, "k_strata_kernel_debug_option_2ff81389_u_kbe6f0359", k_strata_kernel_debug_option_2ff81389_u_kbe6f0359__nm_init) }

pub fn k_strata_kernel_debug_option_38635440_u(mut a0: Arc<dyn Fn(Tstrata_types_SchemaVersion) -> Arc<String>>, mut a1: Tstd_Option_5fb31810) -> Arc<String> {
let mut v_0: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5fb31810::C0 => {
r_5 = k_strata_kernel_debug_option_38635440_u_k6e28130a();
}
__nm_Tstd_Option_5fb31810::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_38635440_u_k286e8cf2();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_38635440_u_k87fda7d6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_38635440_u_k286e8cf2__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_38635440_u_k286e8cf2() -> Arc<String> { __nm_konst(8034041247788345234u64, "k_strata_kernel_debug_option_38635440_u_k286e8cf2", k_strata_kernel_debug_option_38635440_u_k286e8cf2__nm_init) }

fn k_strata_kernel_debug_option_38635440_u_k6e28130a__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_38635440_u_k6e28130a() -> Arc<String> { __nm_konst(6180004237607859008u64, "k_strata_kernel_debug_option_38635440_u_k6e28130a", k_strata_kernel_debug_option_38635440_u_k6e28130a__nm_init) }

fn k_strata_kernel_debug_option_38635440_u_k87fda7d6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_38635440_u_k87fda7d6() -> Arc<String> { __nm_konst(258985798862073847u64, "k_strata_kernel_debug_option_38635440_u_k87fda7d6", k_strata_kernel_debug_option_38635440_u_k87fda7d6__nm_init) }

pub fn k_strata_kernel_debug_option_46f475b2_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<String>>, mut a1: Tstd_Option_19a690c6) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_5 = k_strata_kernel_debug_option_46f475b2_u_k6846562e();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_46f475b2_u_k86bafb5a();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_46f475b2_u_k2c474f10();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_46f475b2_u_k2c474f10__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_46f475b2_u_k2c474f10() -> Arc<String> { __nm_konst(3669458308465985134u64, "k_strata_kernel_debug_option_46f475b2_u_k2c474f10", k_strata_kernel_debug_option_46f475b2_u_k2c474f10__nm_init) }

fn k_strata_kernel_debug_option_46f475b2_u_k6846562e__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_46f475b2_u_k6846562e() -> Arc<String> { __nm_konst(2975240030050434652u64, "k_strata_kernel_debug_option_46f475b2_u_k6846562e", k_strata_kernel_debug_option_46f475b2_u_k6846562e__nm_init) }

fn k_strata_kernel_debug_option_46f475b2_u_k86bafb5a__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_46f475b2_u_k86bafb5a() -> Arc<String> { __nm_konst(10874829132911185504u64, "k_strata_kernel_debug_option_46f475b2_u_k86bafb5a", k_strata_kernel_debug_option_46f475b2_u_k86bafb5a__nm_init) }

pub fn k_strata_kernel_debug_option_4d8398e4_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<String>>, mut a1: Tstd_Option_fa0a2375) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_5 = k_strata_kernel_debug_option_4d8398e4_u_k58b6fd76();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_4d8398e4_u_kf4c128a8();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_4d8398e4_u_k3743268c();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_4d8398e4_u_k3743268c__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_4d8398e4_u_k3743268c() -> Arc<String> { __nm_konst(6237861164649126981u64, "k_strata_kernel_debug_option_4d8398e4_u_k3743268c", k_strata_kernel_debug_option_4d8398e4_u_k3743268c__nm_init) }

fn k_strata_kernel_debug_option_4d8398e4_u_k58b6fd76__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_4d8398e4_u_k58b6fd76() -> Arc<String> { __nm_konst(3990889803847498561u64, "k_strata_kernel_debug_option_4d8398e4_u_k58b6fd76", k_strata_kernel_debug_option_4d8398e4_u_k58b6fd76__nm_init) }

fn k_strata_kernel_debug_option_4d8398e4_u_kf4c128a8__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_4d8398e4_u_kf4c128a8() -> Arc<String> { __nm_konst(2079830391653003194u64, "k_strata_kernel_debug_option_4d8398e4_u_kf4c128a8", k_strata_kernel_debug_option_4d8398e4_u_kf4c128a8__nm_init) }

pub fn k_strata_kernel_debug_option_4ee7440e_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Arc<String>>, mut a1: Tstd_Option_36a743c9) -> Arc<String> {
let mut v_0: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_36a743c9::C0 => {
r_5 = k_strata_kernel_debug_option_4ee7440e_u_k006f36f2();
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_4ee7440e_u_kdf0082d3();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_4ee7440e_u_k99c88f16();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_4ee7440e_u_k006f36f2__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_4ee7440e_u_k006f36f2() -> Arc<String> { __nm_konst(2582592256251788934u64, "k_strata_kernel_debug_option_4ee7440e_u_k006f36f2", k_strata_kernel_debug_option_4ee7440e_u_k006f36f2__nm_init) }

fn k_strata_kernel_debug_option_4ee7440e_u_k99c88f16__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_4ee7440e_u_k99c88f16() -> Arc<String> { __nm_konst(3354638208794053499u64, "k_strata_kernel_debug_option_4ee7440e_u_k99c88f16", k_strata_kernel_debug_option_4ee7440e_u_k99c88f16__nm_init) }

fn k_strata_kernel_debug_option_4ee7440e_u_kdf0082d3__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_4ee7440e_u_kdf0082d3() -> Arc<String> { __nm_konst(278954629240911480u64, "k_strata_kernel_debug_option_4ee7440e_u_kdf0082d3", k_strata_kernel_debug_option_4ee7440e_u_kdf0082d3__nm_init) }

pub fn k_strata_kernel_debug_option_68c0d443_u(mut a0: Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>, mut a1: Tstd_Option_8bca4f8a) -> Arc<String> {
let mut v_0: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8bca4f8a::C0 => {
r_5 = k_strata_kernel_debug_option_68c0d443_u_k5b8a650a();
}
__nm_Tstd_Option_8bca4f8a::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_68c0d443_u_kaddfe18a();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_68c0d443_u_kd7d2b1d6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_68c0d443_u_k5b8a650a__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_68c0d443_u_k5b8a650a() -> Arc<String> { __nm_konst(18281089513234693545u64, "k_strata_kernel_debug_option_68c0d443_u_k5b8a650a", k_strata_kernel_debug_option_68c0d443_u_k5b8a650a__nm_init) }

fn k_strata_kernel_debug_option_68c0d443_u_kaddfe18a__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_68c0d443_u_kaddfe18a() -> Arc<String> { __nm_konst(305475755558764416u64, "k_strata_kernel_debug_option_68c0d443_u_kaddfe18a", k_strata_kernel_debug_option_68c0d443_u_kaddfe18a__nm_init) }

fn k_strata_kernel_debug_option_68c0d443_u_kd7d2b1d6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_68c0d443_u_kd7d2b1d6() -> Arc<String> { __nm_konst(7266166119802038601u64, "k_strata_kernel_debug_option_68c0d443_u_kd7d2b1d6", k_strata_kernel_debug_option_68c0d443_u_kd7d2b1d6__nm_init) }

pub fn k_strata_kernel_debug_option_74b7c7ea_u(mut a0: Arc<dyn Fn(Tstrata_types_PlatformCompat) -> Arc<String>>, mut a1: Tstd_Option_eecd993a) -> Arc<String> {
let mut v_0: Tstrata_types_PlatformCompat = Tstrata_types_PlatformCompat::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eecd993a::C0 => {
r_5 = k_strata_kernel_debug_option_74b7c7ea_u_k9d3eb386();
}
__nm_Tstd_Option_eecd993a::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_74b7c7ea_u_k8abf5058();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_74b7c7ea_u_k13121be6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_74b7c7ea_u_k13121be6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_74b7c7ea_u_k13121be6() -> Arc<String> { __nm_konst(11442645466523374371u64, "k_strata_kernel_debug_option_74b7c7ea_u_k13121be6", k_strata_kernel_debug_option_74b7c7ea_u_k13121be6__nm_init) }

fn k_strata_kernel_debug_option_74b7c7ea_u_k8abf5058__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_74b7c7ea_u_k8abf5058() -> Arc<String> { __nm_konst(6763109584428440618u64, "k_strata_kernel_debug_option_74b7c7ea_u_k8abf5058", k_strata_kernel_debug_option_74b7c7ea_u_k8abf5058__nm_init) }

fn k_strata_kernel_debug_option_74b7c7ea_u_k9d3eb386__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_74b7c7ea_u_k9d3eb386() -> Arc<String> { __nm_konst(12345418774716035174u64, "k_strata_kernel_debug_option_74b7c7ea_u_k9d3eb386", k_strata_kernel_debug_option_74b7c7ea_u_k9d3eb386__nm_init) }

pub fn k_strata_kernel_debug_option_83604a6b_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerTransferLimits) -> Arc<String>>, mut a1: Tstd_Option_eb0c804e) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerTransferLimits = Tstrata_types_LedgerTransferLimits::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb0c804e::C0 => {
r_5 = k_strata_kernel_debug_option_83604a6b_u_k9c9653ff();
}
__nm_Tstd_Option_eb0c804e::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_83604a6b_u_kf12a7445();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_83604a6b_u_kb3005e85();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_83604a6b_u_k9c9653ff__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_83604a6b_u_k9c9653ff() -> Arc<String> { __nm_konst(17209277879967382521u64, "k_strata_kernel_debug_option_83604a6b_u_k9c9653ff", k_strata_kernel_debug_option_83604a6b_u_k9c9653ff__nm_init) }

fn k_strata_kernel_debug_option_83604a6b_u_kb3005e85__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_83604a6b_u_kb3005e85() -> Arc<String> { __nm_konst(3989819334568947593u64, "k_strata_kernel_debug_option_83604a6b_u_kb3005e85", k_strata_kernel_debug_option_83604a6b_u_kb3005e85__nm_init) }

fn k_strata_kernel_debug_option_83604a6b_u_kf12a7445__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_83604a6b_u_kf12a7445() -> Arc<String> { __nm_konst(6093165060075167883u64, "k_strata_kernel_debug_option_83604a6b_u_kf12a7445", k_strata_kernel_debug_option_83604a6b_u_kf12a7445__nm_init) }

pub fn k_strata_kernel_debug_option_9177956c_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>>, mut a1: Tstd_Option_0a901e80) -> Arc<String> {
let mut v_0: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0a901e80::C0 => {
r_5 = k_strata_kernel_debug_option_9177956c_u_ke618191e();
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_9177956c_u_kefd55fd5();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_9177956c_u_k55fc5ca6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_9177956c_u_k55fc5ca6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_9177956c_u_k55fc5ca6() -> Arc<String> { __nm_konst(12387787309546046883u64, "k_strata_kernel_debug_option_9177956c_u_k55fc5ca6", k_strata_kernel_debug_option_9177956c_u_k55fc5ca6__nm_init) }

fn k_strata_kernel_debug_option_9177956c_u_ke618191e__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_9177956c_u_ke618191e() -> Arc<String> { __nm_konst(2267039378580552486u64, "k_strata_kernel_debug_option_9177956c_u_ke618191e", k_strata_kernel_debug_option_9177956c_u_ke618191e__nm_init) }

fn k_strata_kernel_debug_option_9177956c_u_kefd55fd5__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_9177956c_u_kefd55fd5() -> Arc<String> { __nm_konst(7111871350980526186u64, "k_strata_kernel_debug_option_9177956c_u_kefd55fd5", k_strata_kernel_debug_option_9177956c_u_kefd55fd5__nm_init) }

pub fn k_strata_kernel_debug_option_9fb543c1_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingAllowed) -> Arc<String>>, mut a1: Tstd_Option_94b86190) -> Arc<String> {
let mut v_0: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_94b86190::C0 => {
r_5 = k_strata_kernel_debug_option_9fb543c1_u_ke60d1a37();
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_9fb543c1_u_k98d406d8();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_9fb543c1_u_k7469f2a1();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_9fb543c1_u_k7469f2a1__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_9fb543c1_u_k7469f2a1() -> Arc<String> { __nm_konst(329597599099309283u64, "k_strata_kernel_debug_option_9fb543c1_u_k7469f2a1", k_strata_kernel_debug_option_9fb543c1_u_k7469f2a1__nm_init) }

fn k_strata_kernel_debug_option_9fb543c1_u_k98d406d8__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_9fb543c1_u_k98d406d8() -> Arc<String> { __nm_konst(15014469050990001175u64, "k_strata_kernel_debug_option_9fb543c1_u_k98d406d8", k_strata_kernel_debug_option_9fb543c1_u_k98d406d8__nm_init) }

fn k_strata_kernel_debug_option_9fb543c1_u_ke60d1a37__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_9fb543c1_u_ke60d1a37() -> Arc<String> { __nm_konst(1568780572163375619u64, "k_strata_kernel_debug_option_9fb543c1_u_ke60d1a37", k_strata_kernel_debug_option_9fb543c1_u_ke60d1a37__nm_init) }

pub fn k_strata_kernel_debug_option_a7394fce_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<String>>, mut a1: Tstd_Option_3c059af0) -> Arc<String> {
let mut v_0: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3c059af0::C0 => {
r_5 = k_strata_kernel_debug_option_a7394fce_u_k55d12abd();
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_a7394fce_u_k1c7e05ea();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_a7394fce_u_ka5a17cd6();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_a7394fce_u_k1c7e05ea__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_a7394fce_u_k1c7e05ea() -> Arc<String> { __nm_konst(1646877533742668481u64, "k_strata_kernel_debug_option_a7394fce_u_k1c7e05ea", k_strata_kernel_debug_option_a7394fce_u_k1c7e05ea__nm_init) }

fn k_strata_kernel_debug_option_a7394fce_u_k55d12abd__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_a7394fce_u_k55d12abd() -> Arc<String> { __nm_konst(4110388605781296728u64, "k_strata_kernel_debug_option_a7394fce_u_k55d12abd", k_strata_kernel_debug_option_a7394fce_u_k55d12abd__nm_init) }

fn k_strata_kernel_debug_option_a7394fce_u_ka5a17cd6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_a7394fce_u_ka5a17cd6() -> Arc<String> { __nm_konst(633072939336466490u64, "k_strata_kernel_debug_option_a7394fce_u_ka5a17cd6", k_strata_kernel_debug_option_a7394fce_u_ka5a17cd6__nm_init) }

pub fn k_strata_kernel_debug_option_a993a11c_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<String>>, mut a1: Tstd_Option_3e83249f) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3e83249f::C0 => {
r_5 = k_strata_kernel_debug_option_a993a11c_u_kbc2ef5a8();
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_a993a11c_u_k13f60139();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_a993a11c_u_k28c83abc();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_a993a11c_u_k13f60139__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_a993a11c_u_k13f60139() -> Arc<String> { __nm_konst(17444141919810299574u64, "k_strata_kernel_debug_option_a993a11c_u_k13f60139", k_strata_kernel_debug_option_a993a11c_u_k13f60139__nm_init) }

fn k_strata_kernel_debug_option_a993a11c_u_k28c83abc__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_a993a11c_u_k28c83abc() -> Arc<String> { __nm_konst(18125402859767891759u64, "k_strata_kernel_debug_option_a993a11c_u_k28c83abc", k_strata_kernel_debug_option_a993a11c_u_k28c83abc__nm_init) }

fn k_strata_kernel_debug_option_a993a11c_u_kbc2ef5a8__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_a993a11c_u_kbc2ef5a8() -> Arc<String> { __nm_konst(11269007757873636468u64, "k_strata_kernel_debug_option_a993a11c_u_kbc2ef5a8", k_strata_kernel_debug_option_a993a11c_u_kbc2ef5a8__nm_init) }

pub fn k_strata_kernel_debug_option_c21e8bb1_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<String>>, mut a1: Tstd_Option_7b468963) -> Arc<String> {
let mut v_0: Arc<Vec<Tstrata_types_UiOption>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7b468963::C0 => {
r_5 = k_strata_kernel_debug_option_c21e8bb1_u_kdc4cb662();
}
__nm_Tstd_Option_7b468963::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_c21e8bb1_u_k4c9cf0d2();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_c21e8bb1_u_k3a159744();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_c21e8bb1_u_k3a159744__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_c21e8bb1_u_k3a159744() -> Arc<String> { __nm_konst(14023065942047617578u64, "k_strata_kernel_debug_option_c21e8bb1_u_k3a159744", k_strata_kernel_debug_option_c21e8bb1_u_k3a159744__nm_init) }

fn k_strata_kernel_debug_option_c21e8bb1_u_k4c9cf0d2__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_c21e8bb1_u_k4c9cf0d2() -> Arc<String> { __nm_konst(14940506781532009336u64, "k_strata_kernel_debug_option_c21e8bb1_u_k4c9cf0d2", k_strata_kernel_debug_option_c21e8bb1_u_k4c9cf0d2__nm_init) }

fn k_strata_kernel_debug_option_c21e8bb1_u_kdc4cb662__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_c21e8bb1_u_kdc4cb662() -> Arc<String> { __nm_konst(9249304292466398550u64, "k_strata_kernel_debug_option_c21e8bb1_u_kdc4cb662", k_strata_kernel_debug_option_c21e8bb1_u_kdc4cb662__nm_init) }

pub fn k_strata_kernel_debug_option_cbf2c7e4_u(mut a0: Arc<dyn Fn(Tstrata_types_AgentPolicy) -> Arc<String>>, mut a1: Tstd_Option_f2a84d40) -> Arc<String> {
let mut v_0: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2a84d40::C0 => {
r_5 = k_strata_kernel_debug_option_cbf2c7e4_u_kc22c43af();
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_cbf2c7e4_u_k94ec146e();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_cbf2c7e4_u_k5ef5415d();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_cbf2c7e4_u_k5ef5415d__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_cbf2c7e4_u_k5ef5415d() -> Arc<String> { __nm_konst(15942988752427570423u64, "k_strata_kernel_debug_option_cbf2c7e4_u_k5ef5415d", k_strata_kernel_debug_option_cbf2c7e4_u_k5ef5415d__nm_init) }

fn k_strata_kernel_debug_option_cbf2c7e4_u_k94ec146e__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_cbf2c7e4_u_k94ec146e() -> Arc<String> { __nm_konst(3603418421354587021u64, "k_strata_kernel_debug_option_cbf2c7e4_u_k94ec146e", k_strata_kernel_debug_option_cbf2c7e4_u_k94ec146e__nm_init) }

fn k_strata_kernel_debug_option_cbf2c7e4_u_kc22c43af__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_cbf2c7e4_u_kc22c43af() -> Arc<String> { __nm_konst(15795956513700970973u64, "k_strata_kernel_debug_option_cbf2c7e4_u_kc22c43af", k_strata_kernel_debug_option_cbf2c7e4_u_kc22c43af__nm_init) }

pub fn k_strata_kernel_debug_option_dfee56b9_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>, mut a1: Tstd_Option_04403683) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_5 = k_strata_kernel_debug_option_dfee56b9_u_k8d7afef7();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_dfee56b9_u_kfd534454();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_dfee56b9_u_k433dae96();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_dfee56b9_u_k433dae96__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_dfee56b9_u_k433dae96() -> Arc<String> { __nm_konst(448151801216504099u64, "k_strata_kernel_debug_option_dfee56b9_u_k433dae96", k_strata_kernel_debug_option_dfee56b9_u_k433dae96__nm_init) }

fn k_strata_kernel_debug_option_dfee56b9_u_k8d7afef7__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_dfee56b9_u_k8d7afef7() -> Arc<String> { __nm_konst(14734823600837692642u64, "k_strata_kernel_debug_option_dfee56b9_u_k8d7afef7", k_strata_kernel_debug_option_dfee56b9_u_k8d7afef7__nm_init) }

fn k_strata_kernel_debug_option_dfee56b9_u_kfd534454__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_dfee56b9_u_kfd534454() -> Arc<String> { __nm_konst(16085474202146282470u64, "k_strata_kernel_debug_option_dfee56b9_u_kfd534454", k_strata_kernel_debug_option_dfee56b9_u_kfd534454__nm_init) }

pub fn k_strata_kernel_debug_option_e3a20f73_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>>, mut a1: Tstd_Option_be921c6a) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be921c6a::C0 => {
r_5 = k_strata_kernel_debug_option_e3a20f73_u_ka1069248();
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_option_e3a20f73_u_k0cbda80d();
t_2 = (&*(a0))(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_option_e3a20f73_u_ka8256d15();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_option_e3a20f73_u_k0cbda80d__nm_init() -> Arc<String> {
return Arc::new(String::from("Some("));
}

pub fn k_strata_kernel_debug_option_e3a20f73_u_k0cbda80d() -> Arc<String> { __nm_konst(10802543096394220877u64, "k_strata_kernel_debug_option_e3a20f73_u_k0cbda80d", k_strata_kernel_debug_option_e3a20f73_u_k0cbda80d__nm_init) }

fn k_strata_kernel_debug_option_e3a20f73_u_ka1069248__nm_init() -> Arc<String> {
return Arc::new(String::from("None"));
}

pub fn k_strata_kernel_debug_option_e3a20f73_u_ka1069248() -> Arc<String> { __nm_konst(15884163010204788951u64, "k_strata_kernel_debug_option_e3a20f73_u_ka1069248", k_strata_kernel_debug_option_e3a20f73_u_ka1069248__nm_init) }

fn k_strata_kernel_debug_option_e3a20f73_u_ka8256d15__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_option_e3a20f73_u_ka8256d15() -> Arc<String> { __nm_konst(6695531512153748721u64, "k_strata_kernel_debug_option_e3a20f73_u_ka8256d15", k_strata_kernel_debug_option_e3a20f73_u_ka8256d15__nm_init) }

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

pub fn k_strata_kernel_debug_set_6944618d_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>>, mut a1: Tstd_Set_be3942e6) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut x_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut r_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_set_6944618d_u_k6da942c7();
t_1 = k_std_set_elements_f70c683a(a1);
t_2 = k_strata_kernel_debug_set_6944618d_u_k8aa213c3();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.debug.set");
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
v_9 = __f0;
t_10 = k_strata_kernel_debug_set_6944618d_u_kbbb789a7();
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
r_15 = k_strata_kernel_debug_set_6944618d_u_ka4c376e9();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0;
r_15 = v_14;
}
_ => {
__nm_trap();
}
}
}
t_16 = __nm_cat(t_0, &*{r_15});
t_17 = k_strata_kernel_debug_set_6944618d_u_kd8a6d0c7();
return __nm_cat(t_16, &*{t_17});
}

fn k_strata_kernel_debug_set_6944618d_u_k6da942c7__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_kernel_debug_set_6944618d_u_k6da942c7() -> Arc<String> { __nm_konst(342520582443457082u64, "k_strata_kernel_debug_set_6944618d_u_k6da942c7", k_strata_kernel_debug_set_6944618d_u_k6da942c7__nm_init) }

fn k_strata_kernel_debug_set_6944618d_u_ka4c376e9__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_debug_set_6944618d_u_ka4c376e9() -> Arc<String> { __nm_konst(6457710590371317819u64, "k_strata_kernel_debug_set_6944618d_u_ka4c376e9", k_strata_kernel_debug_set_6944618d_u_ka4c376e9__nm_init) }

fn k_strata_kernel_debug_set_6944618d_u_kbbb789a7__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_debug_set_6944618d_u_kbbb789a7() -> Arc<String> { __nm_konst(14322108290431517451u64, "k_strata_kernel_debug_set_6944618d_u_kbbb789a7", k_strata_kernel_debug_set_6944618d_u_kbbb789a7__nm_init) }

fn k_strata_kernel_debug_set_6944618d_u_kd8a6d0c7__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_kernel_debug_set_6944618d_u_kd8a6d0c7() -> Arc<String> { __nm_konst(14040598001564303926u64, "k_strata_kernel_debug_set_6944618d_u_kd8a6d0c7", k_strata_kernel_debug_set_6944618d_u_kd8a6d0c7__nm_init) }

pub fn k_strata_kernel_debug_types_AgentPolicy_52f85771(mut a0: Tstrata_types_AgentPolicy) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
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

pub fn k_strata_kernel_debug_types_BranchTest_e9c46891(mut a0: Tstrata_types_BranchTest) -> Arc<String> {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut r_10: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_BranchTest_e9c46891_kc4d4092b();
t_2 = k_strata_kernel_debug_str_366768f8(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_BranchTest_e9c46891_k2b7226ef();
r_10 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_BranchTest_e9c46891_k10b2f9fe();
t_7 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_BranchTest_e9c46891_k2b7226ef();
r_10 = __nm_cat(t_8, &*{t_9});
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

fn k_strata_kernel_debug_types_BranchTest_e9c46891_k10b2f9fe__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Condition { ")), &*{Arc::new(String::from("expr: "))});
}

pub fn k_strata_kernel_debug_types_BranchTest_e9c46891_k10b2f9fe() -> Arc<String> { __nm_konst(6895324495325957244u64, "k_strata_kernel_debug_types_BranchTest_e9c46891_k10b2f9fe", k_strata_kernel_debug_types_BranchTest_e9c46891_k10b2f9fe__nm_init) }

fn k_strata_kernel_debug_types_BranchTest_e9c46891_k2b7226ef__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_BranchTest_e9c46891_k2b7226ef() -> Arc<String> { __nm_konst(5580298886692602048u64, "k_strata_kernel_debug_types_BranchTest_e9c46891_k2b7226ef", k_strata_kernel_debug_types_BranchTest_e9c46891_k2b7226ef__nm_init) }

fn k_strata_kernel_debug_types_BranchTest_e9c46891_kc4d4092b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Found { ")), &*{Arc::new(String::from("binding: "))});
}

pub fn k_strata_kernel_debug_types_BranchTest_e9c46891_kc4d4092b() -> Arc<String> { __nm_konst(17985594696717379128u64, "k_strata_kernel_debug_types_BranchTest_e9c46891_kc4d4092b", k_strata_kernel_debug_types_BranchTest_e9c46891_kc4d4092b__nm_init) }

pub fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6(mut a0: Tstrata_types_CapabilityDef) -> Arc<String> {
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
t_0 = k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k0bf53070();
t_1 = k_strata_kernel_debug_types_CapabilityName_12bad06e(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k4e61833a();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k01a4f348();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k6fcf288b();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k01a4f348__nm_init() -> Arc<String> {
return Arc::new(String::from(", description: "));
}

pub fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k01a4f348() -> Arc<String> { __nm_konst(16194749697966373958u64, "k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k01a4f348", k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k01a4f348__nm_init) }

fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k0bf53070__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("CapabilityDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k0bf53070() -> Arc<String> { __nm_konst(3508356077894017967u64, "k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k0bf53070", k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k0bf53070__nm_init) }

fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k4e61833a__nm_init() -> Arc<String> {
return Arc::new(String::from(", name: "));
}

pub fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k4e61833a() -> Arc<String> { __nm_konst(10715889158403811377u64, "k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k4e61833a", k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k4e61833a__nm_init) }

fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k6fcf288b__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k6fcf288b() -> Arc<String> { __nm_konst(52460730605725828u64, "k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k6fcf288b", k_strata_kernel_debug_types_CapabilityDef_776b3cd6_k6fcf288b__nm_init) }

pub fn k_strata_kernel_debug_types_CapabilityName_12bad06e(mut a0: Tstrata_types_CapabilityName) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_CapabilityName_12bad06e_kcdc4083c();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_CapabilityName_12bad06e_k27fa4f36();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_CapabilityName_12bad06e_k27fa4f36__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_CapabilityName_12bad06e_k27fa4f36() -> Arc<String> { __nm_konst(13444398961056849109u64, "k_strata_kernel_debug_types_CapabilityName_12bad06e_k27fa4f36", k_strata_kernel_debug_types_CapabilityName_12bad06e_k27fa4f36__nm_init) }

fn k_strata_kernel_debug_types_CapabilityName_12bad06e_kcdc4083c__nm_init() -> Arc<String> {
return Arc::new(String::from("CapabilityName("));
}

pub fn k_strata_kernel_debug_types_CapabilityName_12bad06e_kcdc4083c() -> Arc<String> { __nm_konst(18391174719473878471u64, "k_strata_kernel_debug_types_CapabilityName_12bad06e_kcdc4083c", k_strata_kernel_debug_types_CapabilityName_12bad06e_kcdc4083c__nm_init) }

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

pub fn k_strata_kernel_debug_types_EntityRef_3b43f67c(mut a0: Tstrata_types_EntityRef) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_EntityRef_3b43f67c_kf0932131();
t_1 = k_strata_kernel_debug_types_EntityKind_f389e27d(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_EntityRef_3b43f67c_kba60fc35();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_EntityRef_3b43f67c_kc7d01b90();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_EntityRef_3b43f67c_kba60fc35__nm_init() -> Arc<String> {
return Arc::new(String::from(", id: "));
}

pub fn k_strata_kernel_debug_types_EntityRef_3b43f67c_kba60fc35() -> Arc<String> { __nm_konst(6594114580649335631u64, "k_strata_kernel_debug_types_EntityRef_3b43f67c_kba60fc35", k_strata_kernel_debug_types_EntityRef_3b43f67c_kba60fc35__nm_init) }

fn k_strata_kernel_debug_types_EntityRef_3b43f67c_kc7d01b90__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_EntityRef_3b43f67c_kc7d01b90() -> Arc<String> { __nm_konst(6733842617197632326u64, "k_strata_kernel_debug_types_EntityRef_3b43f67c_kc7d01b90", k_strata_kernel_debug_types_EntityRef_3b43f67c_kc7d01b90__nm_init) }

fn k_strata_kernel_debug_types_EntityRef_3b43f67c_kf0932131__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("EntityRef { ")), &*{Arc::new(String::from("kind: "))});
}

pub fn k_strata_kernel_debug_types_EntityRef_3b43f67c_kf0932131() -> Arc<String> { __nm_konst(16995414676490665598u64, "k_strata_kernel_debug_types_EntityRef_3b43f67c_kf0932131", k_strata_kernel_debug_types_EntityRef_3b43f67c_kf0932131__nm_init) }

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

pub fn k_strata_kernel_debug_types_Expression_c139f414(mut a0: Tstrata_types_Expression) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_Expression_c139f414_ke97df99c();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_Expression_c139f414_k26c7966a();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_Expression_c139f414_k26c7966a__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_Expression_c139f414_k26c7966a() -> Arc<String> { __nm_konst(15459363846920141999u64, "k_strata_kernel_debug_types_Expression_c139f414_k26c7966a", k_strata_kernel_debug_types_Expression_c139f414_k26c7966a__nm_init) }

fn k_strata_kernel_debug_types_Expression_c139f414_ke97df99c__nm_init() -> Arc<String> {
return Arc::new(String::from("Expression("));
}

pub fn k_strata_kernel_debug_types_Expression_c139f414_ke97df99c() -> Arc<String> { __nm_konst(13582378278297066531u64, "k_strata_kernel_debug_types_Expression_c139f414_ke97df99c", k_strata_kernel_debug_types_Expression_c139f414_ke97df99c__nm_init) }

pub fn k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc(mut a0: Tstrata_types_HoldRuleId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_kec930349();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_k560c81d6();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_k560c81d6__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_k560c81d6() -> Arc<String> { __nm_konst(10331624934202908222u64, "k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_k560c81d6", k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_k560c81d6__nm_init) }

fn k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_kec930349__nm_init() -> Arc<String> {
return Arc::new(String::from("HoldRuleId("));
}

pub fn k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_kec930349() -> Arc<String> { __nm_konst(10956983066519348978u64, "k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_kec930349", k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc_kec930349__nm_init) }

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503(mut a0: Tstrata_types_HoldRule) -> Arc<String> {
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
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>);
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_HoldRule_9ea90503_kc85259a8();
t_1 = k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_HoldRule_9ea90503_k29fdd92e();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_HoldRule_9ea90503_kd912c5ac();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_HoldTarget_02a345d1(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_HoldRule_9ea90503_k9ab7c692();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_option_1f5f57a2_u(t_13, a0.f_3);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_kernel_debug_types_HoldRule_9ea90503_kdcff676b();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_debug_types_CapabilityName_12bad06e(a0.f_4);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_debug_types_HoldRule_9ea90503_k8cba9597();
return __nm_cat(t_19, &*{t_20});
}

fn k_strata_kernel_debug_types_HoldRule_9ea90503_k29fdd92e__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503_k29fdd92e() -> Arc<String> { __nm_konst(6641970161254018867u64, "k_strata_kernel_debug_types_HoldRule_9ea90503_k29fdd92e", k_strata_kernel_debug_types_HoldRule_9ea90503_k29fdd92e__nm_init) }

fn k_strata_kernel_debug_types_HoldRule_9ea90503_k8cba9597__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503_k8cba9597() -> Arc<String> { __nm_konst(8054998397781877059u64, "k_strata_kernel_debug_types_HoldRule_9ea90503_k8cba9597", k_strata_kernel_debug_types_HoldRule_9ea90503_k8cba9597__nm_init) }

fn k_strata_kernel_debug_types_HoldRule_9ea90503_k9ab7c692__nm_init() -> Arc<String> {
return Arc::new(String::from(", when: "));
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503_k9ab7c692() -> Arc<String> { __nm_konst(7462651417402345389u64, "k_strata_kernel_debug_types_HoldRule_9ea90503_k9ab7c692", k_strata_kernel_debug_types_HoldRule_9ea90503_k9ab7c692__nm_init) }

fn k_strata_kernel_debug_types_HoldRule_9ea90503_kc85259a8__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("HoldRule { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503_kc85259a8() -> Arc<String> { __nm_konst(2629212596239535286u64, "k_strata_kernel_debug_types_HoldRule_9ea90503_kc85259a8", k_strata_kernel_debug_types_HoldRule_9ea90503_kc85259a8__nm_init) }

fn k_strata_kernel_debug_types_HoldRule_9ea90503_kd912c5ac__nm_init() -> Arc<String> {
return Arc::new(String::from(", target: "));
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503_kd912c5ac() -> Arc<String> { __nm_konst(1147217018530350505u64, "k_strata_kernel_debug_types_HoldRule_9ea90503_kd912c5ac", k_strata_kernel_debug_types_HoldRule_9ea90503_kd912c5ac__nm_init) }

fn k_strata_kernel_debug_types_HoldRule_9ea90503_kdcff676b__nm_init() -> Arc<String> {
return Arc::new(String::from(", approver: "));
}

pub fn k_strata_kernel_debug_types_HoldRule_9ea90503_kdcff676b() -> Arc<String> { __nm_konst(5787196332190161366u64, "k_strata_kernel_debug_types_HoldRule_9ea90503_kdcff676b", k_strata_kernel_debug_types_HoldRule_9ea90503_kdcff676b__nm_init) }

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5(mut a0: Tstrata_types_HoldState) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldState::C0 => {
r_0 = k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb();
}
__nm_Tstrata_types_HoldState::C1 => {
r_0 = k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305();
}
__nm_Tstrata_types_HoldState::C2 => {
r_0 = k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305__nm_init() -> Arc<String> {
return Arc::new(String::from("Applied"));
}

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305() -> Arc<String> { __nm_konst(11806045490057818325u64, "k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305", k_strata_kernel_debug_types_HoldState_b4a637c5_kac86c305__nm_init) }

fn k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb__nm_init() -> Arc<String> {
return Arc::new(String::from("Pending"));
}

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb() -> Arc<String> { __nm_konst(14557923545625308753u64, "k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb", k_strata_kernel_debug_types_HoldState_b4a637c5_kce253eeb__nm_init) }

fn k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc__nm_init() -> Arc<String> {
return Arc::new(String::from("Rejected"));
}

pub fn k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc() -> Arc<String> { __nm_konst(6338581534768546881u64, "k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc", k_strata_kernel_debug_types_HoldState_b4a637c5_kd5eb4bcc__nm_init) }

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

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794(mut a0: Tstrata_types_InstalledProduct) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_PlatformCompat) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_PlatformCompat| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PlatformCompat) -> Arc<String>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_EntityRef) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_EntityRef| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Arc<String>>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<dyn Fn(Tstrata_types_SchemaVersion) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_SchemaVersion| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaVersion) -> Arc<String>>);
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_InstalledProdu_4f800794_k4643a26d();
t_1 = k_strata_kernel_debug_types_ProductId_71c8f0df(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_InstalledProdu_4f800794_k1d3e0760();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_InstalledProdu_4f800794_kc3043e40();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_PlatformCompat| -> Arc<String> { k_strata_kernel_debug_types_PlatformCompat_836bdac1(_a0) }) as Arc<dyn Fn(Tstrata_types_PlatformCompat) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_74b7c7ea_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_InstalledProdu_4f800794_kaf5b3add();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = { (Arc::new(move |_a0: Tstrata_types_EntityRef| -> Arc<String> { k_strata_kernel_debug_types_EntityRef_3b43f67c(_a0) }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Arc<String>>) };
t_15 = k_strata_kernel_debug_array_7d70232b_u(t_14, a0.f_3);
t_16 = __nm_cat(t_13, &*{t_15});
t_17 = k_strata_kernel_debug_types_InstalledProdu_4f800794_kb7c752a2();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = { (Arc::new(move |_a0: Tstrata_types_SchemaVersion| -> Arc<String> { k_strata_kernel_debug_types_SchemaVersion_0d8946a0(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaVersion) -> Arc<String>>) };
t_20 = k_strata_kernel_debug_option_38635440_u(t_19, a0.f_4);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_debug_types_InstalledProdu_4f800794_kc85bdbd8();
return __nm_cat(t_21, &*{t_22});
}

fn k_strata_kernel_debug_types_InstalledProdu_4f800794_k1d3e0760__nm_init() -> Arc<String> {
return Arc::new(String::from(", version: "));
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794_k1d3e0760() -> Arc<String> { __nm_konst(6392451502294348011u64, "k_strata_kernel_debug_types_InstalledProdu_4f800794_k1d3e0760", k_strata_kernel_debug_types_InstalledProdu_4f800794_k1d3e0760__nm_init) }

fn k_strata_kernel_debug_types_InstalledProdu_4f800794_k4643a26d__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("InstalledProduct { ")), &*{Arc::new(String::from("product: "))});
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794_k4643a26d() -> Arc<String> { __nm_konst(7416552397273540755u64, "k_strata_kernel_debug_types_InstalledProdu_4f800794_k4643a26d", k_strata_kernel_debug_types_InstalledProdu_4f800794_k4643a26d__nm_init) }

fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kaf5b3add__nm_init() -> Arc<String> {
return Arc::new(String::from(", owns: "));
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kaf5b3add() -> Arc<String> { __nm_konst(6608565589335660174u64, "k_strata_kernel_debug_types_InstalledProdu_4f800794_kaf5b3add", k_strata_kernel_debug_types_InstalledProdu_4f800794_kaf5b3add__nm_init) }

fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kb7c752a2__nm_init() -> Arc<String> {
return Arc::new(String::from(", schema_version: "));
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kb7c752a2() -> Arc<String> { __nm_konst(3654882444535012104u64, "k_strata_kernel_debug_types_InstalledProdu_4f800794_kb7c752a2", k_strata_kernel_debug_types_InstalledProdu_4f800794_kb7c752a2__nm_init) }

fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kc3043e40__nm_init() -> Arc<String> {
return Arc::new(String::from(", platform: "));
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kc3043e40() -> Arc<String> { __nm_konst(6618724624904462929u64, "k_strata_kernel_debug_types_InstalledProdu_4f800794_kc3043e40", k_strata_kernel_debug_types_InstalledProdu_4f800794_kc3043e40__nm_init) }

fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kc85bdbd8__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_InstalledProdu_4f800794_kc85bdbd8() -> Arc<String> { __nm_konst(3986843106958313414u64, "k_strata_kernel_debug_types_InstalledProdu_4f800794_kc85bdbd8", k_strata_kernel_debug_types_InstalledProdu_4f800794_kc85bdbd8__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerAmount_ad298454(mut a0: Tstrata_types_LedgerAmount) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_LedgerAmount_ad298454_k9843ac19();
t_1 = k_strata_kernel_debug_i64_83d260ae(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerAmount_ad298454_kd5050c58();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_LedgerAmount_ad298454_k9843ac19__nm_init() -> Arc<String> {
return Arc::new(String::from("LedgerAmount("));
}

pub fn k_strata_kernel_debug_types_LedgerAmount_ad298454_k9843ac19() -> Arc<String> { __nm_konst(4987461107779395444u64, "k_strata_kernel_debug_types_LedgerAmount_ad298454_k9843ac19", k_strata_kernel_debug_types_LedgerAmount_ad298454_k9843ac19__nm_init) }

fn k_strata_kernel_debug_types_LedgerAmount_ad298454_kd5050c58__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_LedgerAmount_ad298454_kd5050c58() -> Arc<String> { __nm_konst(7756511979525212758u64, "k_strata_kernel_debug_types_LedgerAmount_ad298454_kd5050c58", k_strata_kernel_debug_types_LedgerAmount_ad298454_kd5050c58__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360(mut a0: Tstrata_types_LedgerDefinitionRef) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_11: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_12: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<String>>);
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerScope| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<String>>);
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut r_27: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kdd5600db();
t_2 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185();
r_27 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kc992e2c6();
t_7 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185();
r_27 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
t_13 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_ka39f7eb2();
t_14 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_10);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k228d7b5a();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<String> { k_strata_kernel_debug_types_LedgerOwner_224ff0c5(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<String>>) };
t_19 = k_strata_kernel_debug_option_4d8398e4_u(t_18, v_11);
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k738924e5();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = { (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Arc<String> { k_strata_kernel_debug_types_LedgerScope_6878dbfc(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<String>>) };
t_24 = k_strata_kernel_debug_option_46f475b2_u(t_23, v_12);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185();
r_27 = __nm_cat(t_25, &*{t_26});
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k228d7b5a__nm_init() -> Arc<String> {
return Arc::new(String::from(", owner: "));
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k228d7b5a() -> Arc<String> { __nm_konst(5679464981456440491u64, "k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k228d7b5a", k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k228d7b5a__nm_init) }

fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k738924e5__nm_init() -> Arc<String> {
return Arc::new(String::from(", scope: "));
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k738924e5() -> Arc<String> { __nm_konst(14775095350193462093u64, "k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k738924e5", k_strata_kernel_debug_types_LedgerDefiniti_d1371360_k738924e5__nm_init) }

fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_ka39f7eb2__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Limit { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_ka39f7eb2() -> Arc<String> { __nm_konst(10734344374958319304u64, "k_strata_kernel_debug_types_LedgerDefiniti_d1371360_ka39f7eb2", k_strata_kernel_debug_types_LedgerDefiniti_d1371360_ka39f7eb2__nm_init) }

fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kc992e2c6__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Pool { ")), &*{Arc::new(String::from("pool: "))});
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kc992e2c6() -> Arc<String> { __nm_konst(2643329819128016415u64, "k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kc992e2c6", k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kc992e2c6__nm_init) }

fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185() -> Arc<String> { __nm_konst(16081012893644105464u64, "k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185", k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kcfe13185__nm_init) }

fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kdd5600db__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Unit { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kdd5600db() -> Arc<String> { __nm_konst(7812822759409418808u64, "k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kdd5600db", k_strata_kernel_debug_types_LedgerDefiniti_d1371360_kdd5600db__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746(mut a0: Tstrata_types_LedgerExpiry) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_LedgerExpiry_81e6a746_ka84d3037();
t_1 = k_strata_kernel_debug_types_LedgerPeriod_15fdd566(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k5fb32aef();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_u32_b59a57a5(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k7b75a424();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k5fb32aef__nm_init() -> Arc<String> {
return Arc::new(String::from(", periods: "));
}

pub fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k5fb32aef() -> Arc<String> { __nm_konst(17776008835504162787u64, "k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k5fb32aef", k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k5fb32aef__nm_init) }

fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k7b75a424__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k7b75a424() -> Arc<String> { __nm_konst(1912736489474017724u64, "k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k7b75a424", k_strata_kernel_debug_types_LedgerExpiry_81e6a746_k7b75a424__nm_init) }

fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746_ka84d3037__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("LedgerExpiry { ")), &*{Arc::new(String::from("period: "))});
}

pub fn k_strata_kernel_debug_types_LedgerExpiry_81e6a746_ka84d3037() -> Arc<String> { __nm_konst(5868835547826113588u64, "k_strata_kernel_debug_types_LedgerExpiry_81e6a746_ka84d3037", k_strata_kernel_debug_types_LedgerExpiry_81e6a746_ka84d3037__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3(mut a0: Tstrata_types_LedgerLimit) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<String>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>);
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>);
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<dyn Fn(u64) -> Arc<String>> = (Arc::new(|_p0: u64| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<String>>);
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerPeriod| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<String>>);
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerScope| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<String>>);
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<dyn Fn(u8) -> Arc<String>> = (Arc::new(|_p0: u8| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<String>>);
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4686fb77();
t_1 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k5e3f4106();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<String> { k_strata_kernel_debug_types_LedgerOwner_224ff0c5(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_4d8398e4_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4a772ea3();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<String> { k_strata_kernel_debug_types_LedgerAmount_ad298454(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>) };
t_11 = k_strata_kernel_debug_option_dfee56b9_u(t_10, a0.f_2);
t_12 = __nm_cat(t_9, &*{t_11});
t_13 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_kbe2a8068();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<String> { k_strata_kernel_debug_types_LedgerAmount_ad298454(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>) };
t_16 = k_strata_kernel_debug_option_dfee56b9_u(t_15, a0.f_3);
t_17 = __nm_cat(t_14, &*{t_16});
t_18 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8f7e3f2e();
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = { (Arc::new(move |_a0: u64| -> Arc<String> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<String>>) };
t_21 = k_strata_kernel_debug_option_c8c442a3_u(t_20, a0.f_4);
t_22 = __nm_cat(t_19, &*{t_21});
t_23 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k7c0913b4();
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = { (Arc::new(move |_a0: Tstrata_types_LedgerPeriod| -> Arc<String> { k_strata_kernel_debug_types_LedgerPeriod_15fdd566(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Arc<String>>) };
t_26 = k_strata_kernel_debug_option_a993a11c_u(t_25, a0.f_5);
t_27 = __nm_cat(t_24, &*{t_26});
t_28 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8b6188e3();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = { (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Arc<String> { k_strata_kernel_debug_types_LedgerScope_6878dbfc(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<String>>) };
t_31 = k_strata_kernel_debug_option_46f475b2_u(t_30, a0.f_6);
t_32 = __nm_cat(t_29, &*{t_31});
t_33 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k850360be();
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = { (Arc::new(move |_a0: u8| -> Arc<String> { k_strata_kernel_debug_bool_a84b00b3(_a0) }) as Arc<dyn Fn(u8) -> Arc<String>>) };
t_36 = k_strata_kernel_debug_option_a85a9e3a_u(t_35, a0.f_7);
t_37 = __nm_cat(t_34, &*{t_36});
t_38 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k98890846();
return __nm_cat(t_37, &*{t_38});
}

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4686fb77__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("LedgerLimit { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4686fb77() -> Arc<String> { __nm_konst(2652163426800109745u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4686fb77", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4686fb77__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4a772ea3__nm_init() -> Arc<String> {
return Arc::new(String::from(", floor: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4a772ea3() -> Arc<String> { __nm_konst(7997165570176478057u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4a772ea3", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k4a772ea3__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k5e3f4106__nm_init() -> Arc<String> {
return Arc::new(String::from(", owner: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k5e3f4106() -> Arc<String> { __nm_konst(2058659446459816395u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k5e3f4106", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k5e3f4106__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k7c0913b4__nm_init() -> Arc<String> {
return Arc::new(String::from(", period: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k7c0913b4() -> Arc<String> { __nm_konst(13822471237182554472u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k7c0913b4", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k7c0913b4__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k850360be__nm_init() -> Arc<String> {
return Arc::new(String::from(", additions_only: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k850360be() -> Arc<String> { __nm_konst(2677571447878329349u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k850360be", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k850360be__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8b6188e3__nm_init() -> Arc<String> {
return Arc::new(String::from(", scope: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8b6188e3() -> Arc<String> { __nm_konst(12003986089658945000u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8b6188e3", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8b6188e3__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8f7e3f2e__nm_init() -> Arc<String> {
return Arc::new(String::from(", period_cap: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8f7e3f2e() -> Arc<String> { __nm_konst(3225765121672940850u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8f7e3f2e", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k8f7e3f2e__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k98890846__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k98890846() -> Arc<String> { __nm_konst(12906394286499261224u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k98890846", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_k98890846__nm_init) }

fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_kbe2a8068__nm_init() -> Arc<String> {
return Arc::new(String::from(", cap: "));
}

pub fn k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_kbe2a8068() -> Arc<String> { __nm_konst(9204479778616542573u64, "k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_kbe2a8068", k_strata_kernel_debug_types_LedgerLimit_9de9b6f3_kbe2a8068__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566(mut a0: Tstrata_types_LedgerPeriod) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_0 = k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k1db0f25c();
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_0 = k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k8f71cdde();
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_0 = k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5eed6943();
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_0 = k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5751ffcf();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k1db0f25c__nm_init() -> Arc<String> {
return Arc::new(String::from("Hour"));
}

pub fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k1db0f25c() -> Arc<String> { __nm_konst(8340540300588507960u64, "k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k1db0f25c", k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k1db0f25c__nm_init) }

fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5751ffcf__nm_init() -> Arc<String> {
return Arc::new(String::from("Month"));
}

pub fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5751ffcf() -> Arc<String> { __nm_konst(17231517685484467411u64, "k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5751ffcf", k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5751ffcf__nm_init) }

fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5eed6943__nm_init() -> Arc<String> {
return Arc::new(String::from("Week"));
}

pub fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5eed6943() -> Arc<String> { __nm_konst(12238213057572651726u64, "k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5eed6943", k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k5eed6943__nm_init) }

fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k8f71cdde__nm_init() -> Arc<String> {
return Arc::new(String::from("Day"));
}

pub fn k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k8f71cdde() -> Arc<String> { __nm_konst(11748449254867489565u64, "k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k8f71cdde", k_strata_kernel_debug_types_LedgerPeriod_15fdd566_k8f71cdde__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd(mut a0: Tstrata_types_LedgerPoolDecl) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k7cc6cefc();
t_1 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k67a657d4();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k82739102();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<String> { k_strata_kernel_debug_types_LedgerPoolName_ec402583(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_e3a20f73_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k34dce2c2();
return __nm_cat(t_11, &*{t_12});
}

fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k34dce2c2__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k34dce2c2() -> Arc<String> { __nm_konst(5937334745233552936u64, "k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k34dce2c2", k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k34dce2c2__nm_init) }

fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k67a657d4__nm_init() -> Arc<String> {
return Arc::new(String::from(", description: "));
}

pub fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k67a657d4() -> Arc<String> { __nm_konst(83844089033595897u64, "k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k67a657d4", k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k67a657d4__nm_init) }

fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k7cc6cefc__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("LedgerPoolDecl { ")), &*{Arc::new(String::from("pool: "))});
}

pub fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k7cc6cefc() -> Arc<String> { __nm_konst(2969176997075484687u64, "k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k7cc6cefc", k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k7cc6cefc__nm_init) }

fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k82739102__nm_init() -> Arc<String> {
return Arc::new(String::from(", parent: "));
}

pub fn k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k82739102() -> Arc<String> { __nm_konst(17068700820853860382u64, "k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k82739102", k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd_k82739102__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5(mut a0: Tstrata_types_LedgerTransferLimits) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerAmount| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>);
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_LedgerTransfer_b62743d5_ke3115146();
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<String> { k_strata_kernel_debug_types_LedgerAmount_ad298454(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>) };
t_2 = k_strata_kernel_debug_option_dfee56b9_u(t_1, a0.f_0);
t_3 = __nm_cat(t_0, &*{t_2});
t_4 = k_strata_kernel_debug_types_LedgerTransfer_b62743d5_kb5dfb9b1();
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = { (Arc::new(move |_a0: Tstrata_types_LedgerAmount| -> Arc<String> { k_strata_kernel_debug_types_LedgerAmount_ad298454(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAmount) -> Arc<String>>) };
t_7 = k_strata_kernel_debug_option_dfee56b9_u(t_6, a0.f_1);
t_8 = __nm_cat(t_5, &*{t_7});
t_9 = k_strata_kernel_debug_types_LedgerTransfer_b62743d5_k477bcc53();
return __nm_cat(t_8, &*{t_9});
}

fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5_k477bcc53__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5_k477bcc53() -> Arc<String> { __nm_konst(2385141629486161602u64, "k_strata_kernel_debug_types_LedgerTransfer_b62743d5_k477bcc53", k_strata_kernel_debug_types_LedgerTransfer_b62743d5_k477bcc53__nm_init) }

fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5_kb5dfb9b1__nm_init() -> Arc<String> {
return Arc::new(String::from(", max: "));
}

pub fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5_kb5dfb9b1() -> Arc<String> { __nm_konst(4592178963745734637u64, "k_strata_kernel_debug_types_LedgerTransfer_b62743d5_kb5dfb9b1", k_strata_kernel_debug_types_LedgerTransfer_b62743d5_kb5dfb9b1__nm_init) }

fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5_ke3115146__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("LedgerTransferLimits { ")), &*{Arc::new(String::from("min: "))});
}

pub fn k_strata_kernel_debug_types_LedgerTransfer_b62743d5_ke3115146() -> Arc<String> { __nm_konst(7050036578665511071u64, "k_strata_kernel_debug_types_LedgerTransfer_b62743d5_ke3115146", k_strata_kernel_debug_types_LedgerTransfer_b62743d5_ke3115146__nm_init) }

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9(mut a0: Tstrata_types_LedgerUnitDecl) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerExpiry) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerExpiry| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerExpiry) -> Arc<String>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_LedgerTransferLimits) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_LedgerTransferLimits| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerTransferLimits) -> Arc<String>>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k418e423a();
t_1 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_kdd049f7c();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k347a5bbf();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_LedgerExpiry| -> Arc<String> { k_strata_kernel_debug_types_LedgerExpiry_81e6a746(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerExpiry) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_2cf76081_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k79a369dc();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = { (Arc::new(move |_a0: Tstrata_types_LedgerTransferLimits| -> Arc<String> { k_strata_kernel_debug_types_LedgerTransfer_b62743d5(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerTransferLimits) -> Arc<String>>) };
t_15 = k_strata_kernel_debug_option_83604a6b_u(t_14, a0.f_3);
t_16 = __nm_cat(t_13, &*{t_15});
t_17 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_ka15144b3();
return __nm_cat(t_16, &*{t_17});
}

fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k347a5bbf__nm_init() -> Arc<String> {
return Arc::new(String::from(", expiry: "));
}

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k347a5bbf() -> Arc<String> { __nm_konst(3297460670196723726u64, "k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k347a5bbf", k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k347a5bbf__nm_init) }

fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k418e423a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("LedgerUnitDecl { ")), &*{Arc::new(String::from("unit: "))});
}

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k418e423a() -> Arc<String> { __nm_konst(8606374336024900472u64, "k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k418e423a", k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k418e423a__nm_init) }

fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k79a369dc__nm_init() -> Arc<String> {
return Arc::new(String::from(", transfer: "));
}

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k79a369dc() -> Arc<String> { __nm_konst(16925646714943922424u64, "k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k79a369dc", k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_k79a369dc__nm_init) }

fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_ka15144b3__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_ka15144b3() -> Arc<String> { __nm_konst(10307941824820227729u64, "k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_ka15144b3", k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_ka15144b3__nm_init) }

fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_kdd049f7c__nm_init() -> Arc<String> {
return Arc::new(String::from(", description: "));
}

pub fn k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_kdd049f7c() -> Arc<String> { __nm_konst(14260837687320840687u64, "k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_kdd049f7c", k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9_kdd049f7c__nm_init) }

pub fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565(mut a0: Tstrata_types_MailTemplateDecl) -> Arc<String> {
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
t_0 = k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k55e06512();
t_1 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_kaf798885();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k680635f9();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_StructuredBloc_54014057(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k41fe0db0();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k41fe0db0__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k41fe0db0() -> Arc<String> { __nm_konst(16289187244514786587u64, "k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k41fe0db0", k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k41fe0db0__nm_init) }

fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k55e06512__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("MailTemplateDecl { ")), &*{Arc::new(String::from("template: "))});
}

pub fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k55e06512() -> Arc<String> { __nm_konst(11319359134148106441u64, "k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k55e06512", k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k55e06512__nm_init) }

fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k680635f9__nm_init() -> Arc<String> {
return Arc::new(String::from(", body: "));
}

pub fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k680635f9() -> Arc<String> { __nm_konst(4776978431570087824u64, "k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k680635f9", k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_k680635f9__nm_init) }

fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_kaf798885__nm_init() -> Arc<String> {
return Arc::new(String::from(", subject: "));
}

pub fn k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_kaf798885() -> Arc<String> { __nm_konst(1585000158548820630u64, "k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_kaf798885", k_strata_kernel_debug_types_MailTemplateDe_9ecd2565_kaf798885__nm_init) }

pub fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d(mut a0: Tstrata_types_NoticeTemplateDecl) -> Arc<String> {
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
t_0 = k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k57209c50();
t_1 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k85500a5d();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k4da983fe();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_StructuredBloc_54014057(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k96154beb();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k4da983fe__nm_init() -> Arc<String> {
return Arc::new(String::from(", body: "));
}

pub fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k4da983fe() -> Arc<String> { __nm_konst(14461828059880200268u64, "k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k4da983fe", k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k4da983fe__nm_init) }

fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k57209c50__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("NoticeTemplateDecl { ")), &*{Arc::new(String::from("template: "))});
}

pub fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k57209c50() -> Arc<String> { __nm_konst(17922135448247863003u64, "k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k57209c50", k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k57209c50__nm_init) }

fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k85500a5d__nm_init() -> Arc<String> {
return Arc::new(String::from(", title: "));
}

pub fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k85500a5d() -> Arc<String> { __nm_konst(11135856522949652313u64, "k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k85500a5d", k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k85500a5d__nm_init) }

fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k96154beb__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k96154beb() -> Arc<String> { __nm_konst(9546728412688533480u64, "k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k96154beb", k_strata_kernel_debug_types_NoticeTemplate_30172f0d_k96154beb__nm_init) }

pub fn k_strata_kernel_debug_types_OperationSetti_36ca4ed5(mut a0: Tstrata_types_OperationSettingLevel) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_0 = k_strata_kernel_debug_types_OperationSetti_36ca4ed5_k47581f00();
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_0 = k_strata_kernel_debug_types_OperationSetti_36ca4ed5_kbbd0c213();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_OperationSetti_36ca4ed5_k47581f00__nm_init() -> Arc<String> {
return Arc::new(String::from("Person"));
}

pub fn k_strata_kernel_debug_types_OperationSetti_36ca4ed5_k47581f00() -> Arc<String> { __nm_konst(13345690864084688275u64, "k_strata_kernel_debug_types_OperationSetti_36ca4ed5_k47581f00", k_strata_kernel_debug_types_OperationSetti_36ca4ed5_k47581f00__nm_init) }

fn k_strata_kernel_debug_types_OperationSetti_36ca4ed5_kbbd0c213__nm_init() -> Arc<String> {
return Arc::new(String::from("Tenant"));
}

pub fn k_strata_kernel_debug_types_OperationSetti_36ca4ed5_kbbd0c213() -> Arc<String> { __nm_konst(10169576392548215982u64, "k_strata_kernel_debug_types_OperationSetti_36ca4ed5_kbbd0c213", k_strata_kernel_debug_types_OperationSetti_36ca4ed5_kbbd0c213__nm_init) }

pub fn k_strata_kernel_debug_types_PlatformCompat_836bdac1(mut a0: Tstrata_types_PlatformCompat) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_PlatformCompat_836bdac1_k2fee89d7();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_PlatformCompat_836bdac1_ke83f6484();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_efd61121_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_PlatformCompat_836bdac1_k0a5df25a();
return __nm_cat(t_7, &*{t_8});
}

fn k_strata_kernel_debug_types_PlatformCompat_836bdac1_k0a5df25a__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_PlatformCompat_836bdac1_k0a5df25a() -> Arc<String> { __nm_konst(4176438040890633101u64, "k_strata_kernel_debug_types_PlatformCompat_836bdac1_k0a5df25a", k_strata_kernel_debug_types_PlatformCompat_836bdac1_k0a5df25a__nm_init) }

fn k_strata_kernel_debug_types_PlatformCompat_836bdac1_k2fee89d7__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PlatformCompat { ")), &*{Arc::new(String::from("min: "))});
}

pub fn k_strata_kernel_debug_types_PlatformCompat_836bdac1_k2fee89d7() -> Arc<String> { __nm_konst(4424201098815022058u64, "k_strata_kernel_debug_types_PlatformCompat_836bdac1_k2fee89d7", k_strata_kernel_debug_types_PlatformCompat_836bdac1_k2fee89d7__nm_init) }

fn k_strata_kernel_debug_types_PlatformCompat_836bdac1_ke83f6484__nm_init() -> Arc<String> {
return Arc::new(String::from(", below: "));
}

pub fn k_strata_kernel_debug_types_PlatformCompat_836bdac1_ke83f6484() -> Arc<String> { __nm_konst(8017574206022007540u64, "k_strata_kernel_debug_types_PlatformCompat_836bdac1_ke83f6484", k_strata_kernel_debug_types_PlatformCompat_836bdac1_ke83f6484__nm_init) }

pub fn k_strata_kernel_debug_types_Principal_e782b42d(mut a0: Tstrata_types_Principal) -> Arc<String> {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_5 = k_strata_kernel_debug_types_Principal_e782b42d_k7d8cd457();
}
__nm_Tstrata_types_Principal::C1 => {
r_5 = k_strata_kernel_debug_types_Principal_e782b42d_k4e425e05();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_Principal_e782b42d_k38cef786();
t_2 = k_strata_kernel_debug_types_PrincipalId_14653677(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_Principal_e782b42d_kf1d2c8f4();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_types_Principal_e782b42d_k38cef786__nm_init() -> Arc<String> {
return Arc::new(String::from("User("));
}

pub fn k_strata_kernel_debug_types_Principal_e782b42d_k38cef786() -> Arc<String> { __nm_konst(8390415973555974599u64, "k_strata_kernel_debug_types_Principal_e782b42d_k38cef786", k_strata_kernel_debug_types_Principal_e782b42d_k38cef786__nm_init) }

fn k_strata_kernel_debug_types_Principal_e782b42d_k4e425e05__nm_init() -> Arc<String> {
return Arc::new(String::from("Anonymous"));
}

pub fn k_strata_kernel_debug_types_Principal_e782b42d_k4e425e05() -> Arc<String> { __nm_konst(774286892171040846u64, "k_strata_kernel_debug_types_Principal_e782b42d_k4e425e05", k_strata_kernel_debug_types_Principal_e782b42d_k4e425e05__nm_init) }

fn k_strata_kernel_debug_types_Principal_e782b42d_k7d8cd457__nm_init() -> Arc<String> {
return Arc::new(String::from("System"));
}

pub fn k_strata_kernel_debug_types_Principal_e782b42d_k7d8cd457() -> Arc<String> { __nm_konst(1903151586399718105u64, "k_strata_kernel_debug_types_Principal_e782b42d_k7d8cd457", k_strata_kernel_debug_types_Principal_e782b42d_k7d8cd457__nm_init) }

fn k_strata_kernel_debug_types_Principal_e782b42d_kf1d2c8f4__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_Principal_e782b42d_kf1d2c8f4() -> Arc<String> { __nm_konst(11379263198835099263u64, "k_strata_kernel_debug_types_Principal_e782b42d_kf1d2c8f4", k_strata_kernel_debug_types_Principal_e782b42d_kf1d2c8f4__nm_init) }

pub fn k_strata_kernel_debug_types_ProductId_71c8f0df(mut a0: Tstrata_types_ProductId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_ProductId_71c8f0df_k01d36e74();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_ProductId_71c8f0df_k9af52105();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_ProductId_71c8f0df_k01d36e74__nm_init() -> Arc<String> {
return Arc::new(String::from("ProductId("));
}

pub fn k_strata_kernel_debug_types_ProductId_71c8f0df_k01d36e74() -> Arc<String> { __nm_konst(11453936970080346462u64, "k_strata_kernel_debug_types_ProductId_71c8f0df_k01d36e74", k_strata_kernel_debug_types_ProductId_71c8f0df_k01d36e74__nm_init) }

fn k_strata_kernel_debug_types_ProductId_71c8f0df_k9af52105__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_ProductId_71c8f0df_k9af52105() -> Arc<String> { __nm_konst(12853785604787743205u64, "k_strata_kernel_debug_types_ProductId_71c8f0df_k9af52105", k_strata_kernel_debug_types_ProductId_71c8f0df_k9af52105__nm_init) }

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620(mut a0: Tstrata_types_PublicationDef) -> Arc<String> {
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
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>>);
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k331e4b14();
t_1 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k67908abb();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k717113f5();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k6ca7a57d();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_str_366768f8(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k2ec089c3();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_18 = k_strata_kernel_debug_option_efd61121_u(t_17, a0.f_4);
t_19 = __nm_cat(t_16, &*{t_18});
t_20 = k_strata_kernel_debug_types_PublicationDef_bc6af620_kfa777eaa();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_23 = k_strata_kernel_debug_option_efd61121_u(t_22, a0.f_5);
t_24 = __nm_cat(t_21, &*{t_23});
t_25 = k_strata_kernel_debug_types_PublicationDef_bc6af620_kc51753c6();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_28 = k_strata_kernel_debug_option_38f43224_u(t_27, a0.f_6);
t_29 = __nm_cat(t_26, &*{t_28});
t_30 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k3bcaa983();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<String> { k_strata_kernel_debug_types_WorkflowId_c309540a(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>>) };
t_33 = k_strata_kernel_debug_option_2bef3ed3_u(t_32, a0.f_7);
t_34 = __nm_cat(t_31, &*{t_33});
t_35 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k2290f7bf();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_38 = k_strata_kernel_debug_option_38f43224_u(t_37, a0.f_8);
t_39 = __nm_cat(t_36, &*{t_38});
t_40 = k_strata_kernel_debug_types_PublicationDef_bc6af620_k168e270f();
return __nm_cat(t_39, &*{t_40});
}

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k168e270f__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k168e270f() -> Arc<String> { __nm_konst(4499355947485724192u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k168e270f", k_strata_kernel_debug_types_PublicationDef_bc6af620_k168e270f__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k2290f7bf__nm_init() -> Arc<String> {
return Arc::new(String::from(", review_run_field: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k2290f7bf() -> Arc<String> { __nm_konst(7973398202408718851u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k2290f7bf", k_strata_kernel_debug_types_PublicationDef_bc6af620_k2290f7bf__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k2ec089c3__nm_init() -> Arc<String> {
return Arc::new(String::from(", in_review: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k2ec089c3() -> Arc<String> { __nm_konst(12930040529539050383u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k2ec089c3", k_strata_kernel_debug_types_PublicationDef_bc6af620_k2ec089c3__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k331e4b14__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("PublicationDef { ")), &*{Arc::new(String::from("state_field: "))});
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k331e4b14() -> Arc<String> { __nm_konst(18346767264017241741u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k331e4b14", k_strata_kernel_debug_types_PublicationDef_bc6af620_k331e4b14__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k3bcaa983__nm_init() -> Arc<String> {
return Arc::new(String::from(", review_workflow: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k3bcaa983() -> Arc<String> { __nm_konst(12339693193279194004u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k3bcaa983", k_strata_kernel_debug_types_PublicationDef_bc6af620_k3bcaa983__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k67908abb__nm_init() -> Arc<String> {
return Arc::new(String::from(", draft: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k67908abb() -> Arc<String> { __nm_konst(2269953743456859521u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k67908abb", k_strata_kernel_debug_types_PublicationDef_bc6af620_k67908abb__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k6ca7a57d__nm_init() -> Arc<String> {
return Arc::new(String::from(", withdrawn: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k6ca7a57d() -> Arc<String> { __nm_konst(3882527819515122606u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k6ca7a57d", k_strata_kernel_debug_types_PublicationDef_bc6af620_k6ca7a57d__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k717113f5__nm_init() -> Arc<String> {
return Arc::new(String::from(", published: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_k717113f5() -> Arc<String> { __nm_konst(5675810069599396459u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_k717113f5", k_strata_kernel_debug_types_PublicationDef_bc6af620_k717113f5__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_kc51753c6__nm_init() -> Arc<String> {
return Arc::new(String::from(", time_field: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_kc51753c6() -> Arc<String> { __nm_konst(12053336880840955687u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_kc51753c6", k_strata_kernel_debug_types_PublicationDef_bc6af620_kc51753c6__nm_init) }

fn k_strata_kernel_debug_types_PublicationDef_bc6af620_kfa777eaa__nm_init() -> Arc<String> {
return Arc::new(String::from(", approved: "));
}

pub fn k_strata_kernel_debug_types_PublicationDef_bc6af620_kfa777eaa() -> Arc<String> { __nm_konst(2712019488907849020u64, "k_strata_kernel_debug_types_PublicationDef_bc6af620_kfa777eaa", k_strata_kernel_debug_types_PublicationDef_bc6af620_kfa777eaa__nm_init) }

pub fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33(mut a0: Tstrata_types_RetentionRule) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_RetentionRule_7cdd1f33_kc6d2f653();
t_1 = k_strata_kernel_debug_u32_b59a57a5(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k3b1f8e74();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_RetentionStart_872b2867(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k5963741d();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k3b1f8e74__nm_init() -> Arc<String> {
return Arc::new(String::from(", from: "));
}

pub fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k3b1f8e74() -> Arc<String> { __nm_konst(1374610522163195017u64, "k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k3b1f8e74", k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k3b1f8e74__nm_init) }

fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k5963741d__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k5963741d() -> Arc<String> { __nm_konst(16905060184319750284u64, "k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k5963741d", k_strata_kernel_debug_types_RetentionRule_7cdd1f33_k5963741d__nm_init) }

fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33_kc6d2f653__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("RetentionRule { ")), &*{Arc::new(String::from("days: "))});
}

pub fn k_strata_kernel_debug_types_RetentionRule_7cdd1f33_kc6d2f653() -> Arc<String> { __nm_konst(1417791722960606319u64, "k_strata_kernel_debug_types_RetentionRule_7cdd1f33_kc6d2f653", k_strata_kernel_debug_types_RetentionRule_7cdd1f33_kc6d2f653__nm_init) }

pub fn k_strata_kernel_debug_types_RetentionStart_872b2867(mut a0: Tstrata_types_RetentionStart) -> Arc<String> {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_RetentionStart::C0 => {
r_5 = k_strata_kernel_debug_types_RetentionStart_872b2867_k79eeeb5c();
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_5 = k_strata_kernel_debug_types_RetentionStart_872b2867_kc55b1321();
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_RetentionStart_872b2867_kf26cbe46();
t_2 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_RetentionStart_872b2867_k57c5cd5a();
r_5 = __nm_cat(t_3, &*{t_4});
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_debug_types_RetentionStart_872b2867_k57c5cd5a__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_RetentionStart_872b2867_k57c5cd5a() -> Arc<String> { __nm_konst(8851507296929647048u64, "k_strata_kernel_debug_types_RetentionStart_872b2867_k57c5cd5a", k_strata_kernel_debug_types_RetentionStart_872b2867_k57c5cd5a__nm_init) }

fn k_strata_kernel_debug_types_RetentionStart_872b2867_k79eeeb5c__nm_init() -> Arc<String> {
return Arc::new(String::from("Created"));
}

pub fn k_strata_kernel_debug_types_RetentionStart_872b2867_k79eeeb5c() -> Arc<String> { __nm_konst(2758236671866989889u64, "k_strata_kernel_debug_types_RetentionStart_872b2867_k79eeeb5c", k_strata_kernel_debug_types_RetentionStart_872b2867_k79eeeb5c__nm_init) }

fn k_strata_kernel_debug_types_RetentionStart_872b2867_kc55b1321__nm_init() -> Arc<String> {
return Arc::new(String::from("LastChanged"));
}

pub fn k_strata_kernel_debug_types_RetentionStart_872b2867_kc55b1321() -> Arc<String> { __nm_konst(14452832732113335002u64, "k_strata_kernel_debug_types_RetentionStart_872b2867_kc55b1321", k_strata_kernel_debug_types_RetentionStart_872b2867_kc55b1321__nm_init) }

fn k_strata_kernel_debug_types_RetentionStart_872b2867_kf26cbe46__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Field { ")), &*{Arc::new(String::from("field: "))});
}

pub fn k_strata_kernel_debug_types_RetentionStart_872b2867_kf26cbe46() -> Arc<String> { __nm_konst(3586050605230531763u64, "k_strata_kernel_debug_types_RetentionStart_872b2867_kf26cbe46", k_strata_kernel_debug_types_RetentionStart_872b2867_kf26cbe46__nm_init) }

pub fn k_strata_kernel_debug_types_SchemaChange_c4a6de9e(mut a0: Tstrata_types_SchemaChange) -> Arc<String> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_22: Arc<String> = Arc::new(String::new());
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_25: u8 = 0u8;
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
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
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut v_80: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut v_85: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_86: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<dyn Fn(Tstrata_types_Permission) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Permission| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Permission) -> Arc<String>>);
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut v_96: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut v_101: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut v_106: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut v_111: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut v_116: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut v_121: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut v_126: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut v_131: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut v_136: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut v_141: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut v_146: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut v_151: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut v_156: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut v_161: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut v_166: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_167: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut v_176: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_177: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut v_186: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut v_191: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut v_196: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut v_201: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut v_206: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut v_211: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut v_216: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut v_221: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_222: Arc<String> = Arc::new(String::new());
let mut t_223: Arc<String> = Arc::new(String::new());
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut v_226: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_227: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Arc<String> = Arc::new(String::new());
let mut v_236: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut v_241: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_242: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut v_251: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_252: Arc<String> = Arc::new(String::new());
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<String> = Arc::new(String::new());
let mut v_256: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_257: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_258: Arc<String> = Arc::new(String::new());
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut v_266: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut v_271: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_272: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Arc<String> = Arc::new(String::new());
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut v_281: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_282: Arc<String> = Arc::new(String::new());
let mut t_283: Arc<String> = Arc::new(String::new());
let mut t_284: Arc<String> = Arc::new(String::new());
let mut t_285: Arc<String> = Arc::new(String::new());
let mut v_286: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_287: u8 = 0u8;
let mut t_288: Arc<String> = Arc::new(String::new());
let mut t_289: Arc<String> = Arc::new(String::new());
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Arc<String> = Arc::new(String::new());
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: Arc<String> = Arc::new(String::new());
let mut v_296: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut v_301: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: Arc<String> = Arc::new(String::new());
let mut t_305: Arc<String> = Arc::new(String::new());
let mut v_306: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_307: Arc<String> = Arc::new(String::new());
let mut t_308: Arc<String> = Arc::new(String::new());
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Arc<String> = Arc::new(String::new());
let mut v_311: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_312: Arc<String> = Arc::new(String::new());
let mut t_313: Arc<String> = Arc::new(String::new());
let mut t_314: Arc<String> = Arc::new(String::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut v_316: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_317: Arc<String> = Arc::new(String::new());
let mut t_318: Arc<String> = Arc::new(String::new());
let mut t_319: Arc<String> = Arc::new(String::new());
let mut t_320: Arc<String> = Arc::new(String::new());
let mut v_321: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_322: Arc<String> = Arc::new(String::new());
let mut t_323: Arc<String> = Arc::new(String::new());
let mut t_324: Arc<String> = Arc::new(String::new());
let mut t_325: Arc<String> = Arc::new(String::new());
let mut v_326: Arc<String> = Arc::new(String::new());
let mut t_327: Arc<String> = Arc::new(String::new());
let mut t_328: Arc<String> = Arc::new(String::new());
let mut t_329: Arc<String> = Arc::new(String::new());
let mut t_330: Arc<String> = Arc::new(String::new());
let mut v_331: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_332: Arc<String> = Arc::new(String::new());
let mut t_333: Arc<String> = Arc::new(String::new());
let mut t_334: Arc<String> = Arc::new(String::new());
let mut t_335: Arc<String> = Arc::new(String::new());
let mut v_336: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_337: Arc<String> = Arc::new(String::new());
let mut t_338: Arc<String> = Arc::new(String::new());
let mut t_339: Arc<String> = Arc::new(String::new());
let mut t_340: Arc<String> = Arc::new(String::new());
let mut v_341: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_342: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_343: Arc<String> = Arc::new(String::new());
let mut t_344: Arc<String> = Arc::new(String::new());
let mut t_345: Arc<String> = Arc::new(String::new());
let mut t_346: Arc<String> = Arc::new(String::new());
let mut t_347: Arc<String> = Arc::new(String::new());
let mut t_348: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_349: Arc<String> = Arc::new(String::new());
let mut t_350: Arc<String> = Arc::new(String::new());
let mut t_351: Arc<String> = Arc::new(String::new());
let mut v_352: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_353: Arc<String> = Arc::new(String::new());
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut v_357: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_358: Arc<String> = Arc::new(String::new());
let mut t_359: Arc<String> = Arc::new(String::new());
let mut t_360: Arc<String> = Arc::new(String::new());
let mut t_361: Arc<String> = Arc::new(String::new());
let mut v_362: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_363: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_364: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_365: Arc<String> = Arc::new(String::new());
let mut t_366: Arc<String> = Arc::new(String::new());
let mut t_367: Arc<String> = Arc::new(String::new());
let mut t_368: Arc<String> = Arc::new(String::new());
let mut t_369: Arc<String> = Arc::new(String::new());
let mut t_370: Arc<String> = Arc::new(String::new());
let mut t_371: Arc<String> = Arc::new(String::new());
let mut t_372: Arc<String> = Arc::new(String::new());
let mut t_373: Arc<String> = Arc::new(String::new());
let mut t_374: Arc<String> = Arc::new(String::new());
let mut t_375: Arc<String> = Arc::new(String::new());
let mut t_376: Arc<String> = Arc::new(String::new());
let mut v_377: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_378: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_379: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_380: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_381: Arc<String> = Arc::new(String::new());
let mut t_382: Arc<String> = Arc::new(String::new());
let mut t_383: Arc<String> = Arc::new(String::new());
let mut t_384: Arc<String> = Arc::new(String::new());
let mut t_385: Arc<String> = Arc::new(String::new());
let mut t_386: Arc<String> = Arc::new(String::new());
let mut t_387: Arc<String> = Arc::new(String::new());
let mut t_388: Arc<String> = Arc::new(String::new());
let mut t_389: Arc<String> = Arc::new(String::new());
let mut t_390: Arc<String> = Arc::new(String::new());
let mut t_391: Arc<String> = Arc::new(String::new());
let mut t_392: Arc<String> = Arc::new(String::new());
let mut t_393: Arc<String> = Arc::new(String::new());
let mut t_394: Arc<String> = Arc::new(String::new());
let mut t_395: Arc<String> = Arc::new(String::new());
let mut t_396: Arc<String> = Arc::new(String::new());
let mut v_397: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_398: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_399: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_400: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_401: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_402: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_403: Arc<String> = Arc::new(String::new());
let mut t_404: Arc<String> = Arc::new(String::new());
let mut t_405: Arc<String> = Arc::new(String::new());
let mut t_406: Arc<String> = Arc::new(String::new());
let mut t_407: Arc<String> = Arc::new(String::new());
let mut t_408: Arc<String> = Arc::new(String::new());
let mut t_409: Arc<String> = Arc::new(String::new());
let mut t_410: Arc<String> = Arc::new(String::new());
let mut t_411: Arc<String> = Arc::new(String::new());
let mut t_412: Arc<String> = Arc::new(String::new());
let mut t_413: Arc<String> = Arc::new(String::new());
let mut t_414: Arc<String> = Arc::new(String::new());
let mut t_415: Arc<String> = Arc::new(String::new());
let mut t_416: Arc<String> = Arc::new(String::new());
let mut t_417: Arc<String> = Arc::new(String::new());
let mut t_418: Arc<String> = Arc::new(String::new());
let mut t_419: Arc<String> = Arc::new(String::new());
let mut t_420: Arc<String> = Arc::new(String::new());
let mut t_421: Arc<String> = Arc::new(String::new());
let mut t_422: Arc<String> = Arc::new(String::new());
let mut t_423: Arc<String> = Arc::new(String::new());
let mut t_424: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<String>>);
let mut t_425: Arc<String> = Arc::new(String::new());
let mut t_426: Arc<String> = Arc::new(String::new());
let mut t_427: Arc<String> = Arc::new(String::new());
let mut v_428: Arc<String> = Arc::new(String::new());
let mut v_429: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_430: Arc<String> = Arc::new(String::new());
let mut t_431: Arc<String> = Arc::new(String::new());
let mut t_432: Arc<String> = Arc::new(String::new());
let mut t_433: Arc<String> = Arc::new(String::new());
let mut t_434: Arc<String> = Arc::new(String::new());
let mut t_435: Arc<String> = Arc::new(String::new());
let mut t_436: Arc<String> = Arc::new(String::new());
let mut t_437: Arc<String> = Arc::new(String::new());
let mut v_438: Arc<String> = Arc::new(String::new());
let mut t_439: Arc<String> = Arc::new(String::new());
let mut t_440: Arc<String> = Arc::new(String::new());
let mut t_441: Arc<String> = Arc::new(String::new());
let mut t_442: Arc<String> = Arc::new(String::new());
let mut v_443: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_444: Arc<String> = Arc::new(String::new());
let mut t_445: Arc<String> = Arc::new(String::new());
let mut t_446: Arc<String> = Arc::new(String::new());
let mut t_447: Arc<String> = Arc::new(String::new());
let mut v_448: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_449: Arc<String> = Arc::new(String::new());
let mut t_450: Arc<String> = Arc::new(String::new());
let mut t_451: Arc<String> = Arc::new(String::new());
let mut t_452: Arc<String> = Arc::new(String::new());
let mut v_453: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_454: Arc<String> = Arc::new(String::new());
let mut t_455: Arc<String> = Arc::new(String::new());
let mut t_456: Arc<String> = Arc::new(String::new());
let mut t_457: Arc<String> = Arc::new(String::new());
let mut v_458: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_459: Arc<String> = Arc::new(String::new());
let mut t_460: Arc<String> = Arc::new(String::new());
let mut t_461: Arc<String> = Arc::new(String::new());
let mut t_462: Arc<String> = Arc::new(String::new());
let mut r_463: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcbb5e835();
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k5ee5dc16();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_str_366768f8(v_1);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
t_12 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k60daa36f();
t_13 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_10);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_debug_types_FieldDef_b8f6a9b6(v_11);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_18, &*{t_19});
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_20 = __f0;
v_21 = __f1;
v_22 = __f2;
v_23 = __f3;
v_24 = __f4;
v_25 = __f5;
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
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_50 = __f0;
v_51 = __f1;
t_52 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63e144a7();
t_53 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_50);
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_51);
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_58, &*{t_59});
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_60 = __f0;
v_61 = __f1;
t_62 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfbfaa5cb();
t_63 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_60);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k218f2f37();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_debug_types_ConstraintDef_ef8d7ff5(v_61);
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_68, &*{t_69});
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_70 = __f0;
v_71 = __f1;
t_72 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k95225316();
t_73 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_70);
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k218f2f37();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(v_71);
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_78, &*{t_79});
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_80 = __f0;
t_81 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbf3f7e40();
t_82 = k_strata_kernel_debug_types_RoleDef_dfcb8a77(v_80);
t_83 = __nm_cat(t_81, &*{t_82});
t_84 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_83, &*{t_84});
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_85 = __f0;
v_86 = __f1;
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
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_96 = __f0;
t_97 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb8453401();
t_98 = k_strata_kernel_debug_types_PolicyDef_910aead9(v_96);
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_99, &*{t_100});
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_101 = __f0;
t_102 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd2e41088();
t_103 = k_strata_kernel_debug_types_PolicyId_e7b0ab9a(v_101);
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_104, &*{t_105});
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_106 = __f0;
t_107 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k479da1c3();
t_108 = k_strata_kernel_debug_types_WorkflowDef_b4075c49(v_106);
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_109, &*{t_110});
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_111 = __f0;
t_112 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke07fddf8();
t_113 = k_strata_kernel_debug_types_WorkflowId_c309540a(v_111);
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_114, &*{t_115});
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_116 = __f0;
t_117 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddee5cb3();
t_118 = k_strata_kernel_debug_types_QueryDef_1658bd8f(v_116);
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_119, &*{t_120});
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_121 = __f0;
t_122 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3b6df570();
t_123 = k_strata_kernel_debug_types_QueryId_67d9cf75(v_121);
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_124, &*{t_125});
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_126 = __f0;
t_127 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kffd9eea2();
t_128 = k_strata_kernel_debug_types_ViewDef_1d08191b(v_126);
t_129 = __nm_cat(t_127, &*{t_128});
t_130 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_129, &*{t_130});
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_131 = __f0;
t_132 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke51c9ae9();
t_133 = k_strata_kernel_debug_types_ViewId_5cadff89(v_131);
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_134, &*{t_135});
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_136 = __f0;
t_137 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ke59c6c7d();
t_138 = k_strata_kernel_debug_types_TriggerDef_b83d4036(v_136);
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_139, &*{t_140});
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_141 = __f0;
t_142 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kb27a7e2a();
t_143 = k_strata_kernel_debug_types_TriggerId_d22de928(v_141);
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_144, &*{t_145});
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_146 = __f0;
t_147 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k73dbcac1();
t_148 = k_strata_kernel_debug_types_AutomationDef_9b1b539e(v_146);
t_149 = __nm_cat(t_147, &*{t_148});
t_150 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_149, &*{t_150});
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_151 = __f0;
t_152 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kbe6095d0();
t_153 = k_strata_kernel_debug_types_WorkflowId_c309540a(v_151);
t_154 = __nm_cat(t_152, &*{t_153});
t_155 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_154, &*{t_155});
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_156 = __f0;
t_157 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k97ee5165();
t_158 = k_strata_kernel_debug_types_TenantOperatio_3a465b53(v_156);
t_159 = __nm_cat(t_157, &*{t_158});
t_160 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_159, &*{t_160});
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_161 = __f0;
t_162 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka59fa188();
t_163 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(v_161);
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_164, &*{t_165});
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_166 = __f0;
v_167 = __f1;
t_168 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfb9a7051();
t_169 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_166);
t_170 = __nm_cat(t_168, &*{t_169});
t_171 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k528fd0be();
t_172 = __nm_cat(t_170, &*{t_171});
t_173 = k_strata_kernel_debug_types_UniqueDef_281bd872(v_167);
t_174 = __nm_cat(t_172, &*{t_173});
t_175 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_174, &*{t_175});
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_176 = __f0;
v_177 = __f1;
t_178 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7175c0a6();
t_179 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_176);
t_180 = __nm_cat(t_178, &*{t_179});
t_181 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k528fd0be();
t_182 = __nm_cat(t_180, &*{t_181});
t_183 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(v_177);
t_184 = __nm_cat(t_182, &*{t_183});
t_185 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_184, &*{t_185});
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_186 = __f0;
t_187 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k74d01cb1();
t_188 = k_strata_kernel_debug_types_SettingDef_564e7757(v_186);
t_189 = __nm_cat(t_187, &*{t_188});
t_190 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_189, &*{t_190});
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_191 = __f0;
t_192 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kea0da780();
t_193 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_191);
t_194 = __nm_cat(t_192, &*{t_193});
t_195 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_194, &*{t_195});
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_196 = __f0;
t_197 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kee1fddcb();
t_198 = k_strata_kernel_debug_types_CapabilityDef_776b3cd6(v_196);
t_199 = __nm_cat(t_197, &*{t_198});
t_200 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_199, &*{t_200});
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_201 = __f0;
t_202 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7303916c();
t_203 = k_strata_kernel_debug_types_CapabilityName_12bad06e(v_201);
t_204 = __nm_cat(t_202, &*{t_203});
t_205 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_204, &*{t_205});
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_206 = __f0;
t_207 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9353af4c();
t_208 = k_strata_kernel_debug_types_LedgerUnitDecl_31a318a9(v_206);
t_209 = __nm_cat(t_207, &*{t_208});
t_210 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_209, &*{t_210});
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_211 = __f0;
t_212 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1b21fe22();
t_213 = k_strata_kernel_debug_types_LedgerPoolDecl_27770ecd(v_211);
t_214 = __nm_cat(t_212, &*{t_213});
t_215 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_214, &*{t_215});
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_216 = __f0;
t_217 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2240f363();
t_218 = k_strata_kernel_debug_types_LedgerLimit_9de9b6f3(v_216);
t_219 = __nm_cat(t_217, &*{t_218});
t_220 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_219, &*{t_220});
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_221 = __f0;
t_222 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kcd1b180e();
t_223 = k_strata_kernel_debug_types_LedgerDefiniti_d1371360(v_221);
t_224 = __nm_cat(t_222, &*{t_223});
t_225 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_224, &*{t_225});
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_226 = __f0;
v_227 = __f1;
t_228 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kf79d4530();
t_229 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_226);
t_230 = __nm_cat(t_228, &*{t_229});
t_231 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3d2cb440();
t_232 = __nm_cat(t_230, &*{t_231});
t_233 = k_strata_kernel_debug_types_RetentionRule_7cdd1f33(v_227);
t_234 = __nm_cat(t_232, &*{t_233});
t_235 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_234, &*{t_235});
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_236 = __f0;
t_237 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k06193687();
t_238 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_236);
t_239 = __nm_cat(t_237, &*{t_238});
t_240 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_239, &*{t_240});
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_241 = __f0;
v_242 = __f1;
t_243 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k012bd77a();
t_244 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_241);
t_245 = __nm_cat(t_243, &*{t_244});
t_246 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k05babef1();
t_247 = __nm_cat(t_245, &*{t_246});
t_248 = k_strata_kernel_debug_types_PublicationDef_bc6af620(v_242);
t_249 = __nm_cat(t_247, &*{t_248});
t_250 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_249, &*{t_250});
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_251 = __f0;
t_252 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3ca3bf6a();
t_253 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_251);
t_254 = __nm_cat(t_252, &*{t_253});
t_255 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_254, &*{t_255});
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_256 = __f0;
v_257 = __f1;
t_258 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k8d420686();
t_259 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_256);
t_260 = __nm_cat(t_258, &*{t_259});
t_261 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_262 = __nm_cat(t_260, &*{t_261});
t_263 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_257);
t_264 = __nm_cat(t_262, &*{t_263});
t_265 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_264, &*{t_265});
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_266 = __f0;
t_267 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k54a1fccf();
t_268 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_266);
t_269 = __nm_cat(t_267, &*{t_268});
t_270 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_269, &*{t_270});
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_271 = __f0;
v_272 = __f1;
t_273 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7f5d2be2();
t_274 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_271);
t_275 = __nm_cat(t_273, &*{t_274});
t_276 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k6f4bff02();
t_277 = __nm_cat(t_275, &*{t_276});
t_278 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_272);
t_279 = __nm_cat(t_277, &*{t_278});
t_280 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_279, &*{t_280});
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_281 = __f0;
t_282 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc568bda4();
t_283 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_281);
t_284 = __nm_cat(t_282, &*{t_283});
t_285 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_284, &*{t_285});
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_286 = __f0;
v_287 = __f1;
t_288 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_ka94ad5c2();
t_289 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_286);
t_290 = __nm_cat(t_288, &*{t_289});
t_291 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k63c3985d();
t_292 = __nm_cat(t_290, &*{t_291});
t_293 = k_strata_kernel_debug_bool_a84b00b3(v_287);
t_294 = __nm_cat(t_292, &*{t_293});
t_295 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_294, &*{t_295});
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_296 = __f0;
t_297 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k2ab1d592();
t_298 = k_strata_kernel_debug_types_RoleId_b47b78db(v_296);
t_299 = __nm_cat(t_297, &*{t_298});
t_300 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_299, &*{t_300});
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_301 = __f0;
t_302 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k67ee6e4f();
t_303 = k_strata_kernel_debug_types_MailTemplateDe_9ecd2565(v_301);
t_304 = __nm_cat(t_302, &*{t_303});
t_305 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_304, &*{t_305});
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_306 = __f0;
t_307 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k0d77778f();
t_308 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_306);
t_309 = __nm_cat(t_307, &*{t_308});
t_310 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_309, &*{t_310});
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_311 = __f0;
t_312 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k50d928dd();
t_313 = k_strata_kernel_debug_types_NoticeTemplate_30172f0d(v_311);
t_314 = __nm_cat(t_312, &*{t_313});
t_315 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_314, &*{t_315});
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_316 = __f0;
t_317 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k9714f99d();
t_318 = k_strata_kernel_debug_types_TemplateId_ed03d4b6(v_316);
t_319 = __nm_cat(t_317, &*{t_318});
t_320 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_319, &*{t_320});
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_321 = __f0;
t_322 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kddb81cb8();
t_323 = k_strata_kernel_debug_types_TokenDecl_343cbc14(v_321);
t_324 = __nm_cat(t_322, &*{t_323});
t_325 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_324, &*{t_325});
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_326 = __f0;
t_327 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90de50d9();
t_328 = k_strata_kernel_debug_str_366768f8(v_326);
t_329 = __nm_cat(t_327, &*{t_328});
t_330 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_329, &*{t_330});
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_331 = __f0;
t_332 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34dc0514();
t_333 = k_strata_kernel_debug_types_InstalledProdu_4f800794(v_331);
t_334 = __nm_cat(t_332, &*{t_333});
t_335 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_334, &*{t_335});
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_336 = __f0;
t_337 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k90e38277();
t_338 = k_strata_kernel_debug_types_ProductId_71c8f0df(v_336);
t_339 = __nm_cat(t_337, &*{t_338});
t_340 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_339, &*{t_340});
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_341 = __f0;
v_342 = __f1;
t_343 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kfe044a9b();
t_344 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_341);
t_345 = __nm_cat(t_343, &*{t_344});
t_346 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k7b19a435();
t_347 = __nm_cat(t_345, &*{t_346});
t_348 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_349 = k_strata_kernel_debug_array_fa74faa7_u(t_348, v_342);
t_350 = __nm_cat(t_347, &*{t_349});
t_351 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_350, &*{t_351});
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_352 = __f0;
t_353 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k083af161();
t_354 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_352);
t_355 = __nm_cat(t_353, &*{t_354});
t_356 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_355, &*{t_356});
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_357 = __f0;
t_358 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3cf103f5();
t_359 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_357);
t_360 = __nm_cat(t_358, &*{t_359});
t_361 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_360, &*{t_361});
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_362 = __f0;
v_363 = __f1;
v_364 = __f2;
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
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_377 = __f0;
v_378 = __f1;
v_379 = __f2;
v_380 = __f3;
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
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_397 = __f0;
v_398 = __f1;
v_399 = __f2;
v_400 = __f3;
v_401 = __f4;
v_402 = __f5;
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
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_428 = __f0;
v_429 = __f1;
t_430 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kdcd3cf26();
t_431 = k_strata_kernel_debug_str_366768f8(v_428);
t_432 = __nm_cat(t_430, &*{t_431});
t_433 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3dfd3b5c();
t_434 = __nm_cat(t_432, &*{t_433});
t_435 = k_strata_kernel_debug_types_UiElement_3d9adec9(v_429);
t_436 = __nm_cat(t_434, &*{t_435});
t_437 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k1add4cb7();
r_463 = __nm_cat(t_436, &*{t_437});
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_438 = __f0;
t_439 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k81f0d8ba();
t_440 = k_strata_kernel_debug_str_366768f8(v_438);
t_441 = __nm_cat(t_439, &*{t_440});
t_442 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_441, &*{t_442});
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_443 = __f0;
t_444 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kd0e3fe8c();
t_445 = k_strata_kernel_debug_types_HoldRule_9ea90503(v_443);
t_446 = __nm_cat(t_444, &*{t_445});
t_447 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_446, &*{t_447});
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_448 = __f0;
t_449 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k34bd5873();
t_450 = k_strata_kernel_debug_types_HoldRuleId_c2eaa5dc(v_448);
t_451 = __nm_cat(t_449, &*{t_450});
t_452 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_451, &*{t_452});
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_453 = __f0;
t_454 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k739afa7a();
t_455 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2(v_453);
t_456 = __nm_cat(t_454, &*{t_455});
t_457 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_456, &*{t_457});
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_458 = __f0;
t_459 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_k3991e129();
t_460 = k_strata_kernel_debug_types_SeparationId_99a171d6(v_458);
t_461 = __nm_cat(t_459, &*{t_460});
t_462 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e_kc9bb8137();
r_463 = __nm_cat(t_461, &*{t_462});
}
_ => {
__nm_trap();
}
}
}
return r_463;
}

pub fn k_strata_kernel_debug_types_SchemaVersion_0d8946a0(mut a0: Tstrata_types_SchemaVersion) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k3cbdef39();
t_1 = k_strata_kernel_debug_u64_e56c4624(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k7d34faaf();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k3cbdef39__nm_init() -> Arc<String> {
return Arc::new(String::from("SchemaVersion("));
}

pub fn k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k3cbdef39() -> Arc<String> { __nm_konst(369132917461707438u64, "k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k3cbdef39", k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k3cbdef39__nm_init) }

fn k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k7d34faaf__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k7d34faaf() -> Arc<String> { __nm_konst(10064464687434022156u64, "k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k7d34faaf", k_strata_kernel_debug_types_SchemaVersion_0d8946a0_k7d34faaf__nm_init) }

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2(mut a0: Tstrata_types_SeparationDef) -> Arc<String> {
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
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k4061b008();
t_1 = k_strata_kernel_debug_types_SeparationId_99a171d6(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_CapabilityName_12bad06e(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_types_CapabilityName_12bad06e(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_debug_str_366768f8(a0.f_4);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e();
return __nm_cat(t_18, &*{t_19});
}

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357__nm_init() -> Arc<String> {
return Arc::new(String::from(", right: "));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357() -> Arc<String> { __nm_konst(16235022967547098475u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k3b60e357__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k4061b008__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SeparationDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k4061b008() -> Arc<String> { __nm_konst(10691744906620848655u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k4061b008", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k4061b008__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e() -> Arc<String> { __nm_konst(7909333296885593195u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_k7e0c309e__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971__nm_init() -> Arc<String> {
return Arc::new(String::from(", left_duty: "));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971() -> Arc<String> { __nm_konst(16531522529303203536u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_ka6d36971__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d__nm_init() -> Arc<String> {
return Arc::new(String::from(", left: "));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d() -> Arc<String> { __nm_konst(14481889235209222375u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kb9ecb43d__nm_init) }

fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f__nm_init() -> Arc<String> {
return Arc::new(String::from(", right_duty: "));
}

pub fn k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f() -> Arc<String> { __nm_konst(1172148545429874967u64, "k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f", k_strata_kernel_debug_types_SeparationDef_ac2e10a2_kc575a29f__nm_init) }

pub fn k_strata_kernel_debug_types_SeparationId_99a171d6(mut a0: Tstrata_types_SeparationId) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66() -> Arc<String> { __nm_konst(17631473073642684338u64, "k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66", k_strata_kernel_debug_types_SeparationId_99a171d6_k90bb9f66__nm_init) }

fn k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217__nm_init() -> Arc<String> {
return Arc::new(String::from("SeparationId("));
}

pub fn k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217() -> Arc<String> { __nm_konst(9288852649847127869u64, "k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217", k_strata_kernel_debug_types_SeparationId_99a171d6_kb674c217__nm_init) }

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34(mut a0: Tstrata_types_SettingAllowed) -> Arc<String> {
let mut v_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>);
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: i64 = 0i64;
let mut v_7: i64 = 0i64;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut r_21: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingAllowed::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k39fe2f4b();
t_2 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_3 = k_strata_kernel_debug_array_0944478f_u(t_2, v_0);
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f();
r_21 = __nm_cat(t_4, &*{t_5});
}
__nm_Tstrata_types_SettingAllowed::C1(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
t_8 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k26e6fe77();
t_9 = k_strata_kernel_debug_i64_83d260ae(v_6);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k1898c53c();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_i64_83d260ae(v_7);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f();
r_21 = __nm_cat(t_14, &*{t_15});
}
__nm_Tstrata_types_SettingAllowed::C2(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k9ba492c0();
t_18 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_16);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f();
r_21 = __nm_cat(t_19, &*{t_20});
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k1898c53c__nm_init() -> Arc<String> {
return Arc::new(String::from(", max: "));
}

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k1898c53c() -> Arc<String> { __nm_konst(17463069357923213297u64, "k_strata_kernel_debug_types_SettingAllowed_290c4c34_k1898c53c", k_strata_kernel_debug_types_SettingAllowed_290c4c34_k1898c53c__nm_init) }

fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k26e6fe77__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Range { ")), &*{Arc::new(String::from("min: "))});
}

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k26e6fe77() -> Arc<String> { __nm_konst(11060530020067529344u64, "k_strata_kernel_debug_types_SettingAllowed_290c4c34_k26e6fe77", k_strata_kernel_debug_types_SettingAllowed_290c4c34_k26e6fe77__nm_init) }

fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f() -> Arc<String> { __nm_konst(11699892229674121503u64, "k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f", k_strata_kernel_debug_types_SettingAllowed_290c4c34_k298a991f__nm_init) }

fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k39fe2f4b__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Closed { ")), &*{Arc::new(String::from("values: "))});
}

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k39fe2f4b() -> Arc<String> { __nm_konst(11505063602516399710u64, "k_strata_kernel_debug_types_SettingAllowed_290c4c34_k39fe2f4b", k_strata_kernel_debug_types_SettingAllowed_290c4c34_k39fe2f4b__nm_init) }

fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k9ba492c0__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("Reference { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_SettingAllowed_290c4c34_k9ba492c0() -> Arc<String> { __nm_konst(650762590247109685u64, "k_strata_kernel_debug_types_SettingAllowed_290c4c34_k9ba492c0", k_strata_kernel_debug_types_SettingAllowed_290c4c34_k9ba492c0__nm_init) }

pub fn k_strata_kernel_debug_types_SettingDef_564e7757(mut a0: Tstrata_types_SettingDef) -> Arc<String> {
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
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>>);
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>>);
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<String>>);
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<dyn Fn(Tstrata_types_SettingAllowed) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_SettingAllowed| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingAllowed) -> Arc<String>>);
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_SettingDef_564e7757_k79bf93fa();
t_1 = k_strata_kernel_debug_types_SettingId_649eb2b6(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SettingDef_564e7757_k34479d01();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_SettingDef_564e7757_k1f44dc19();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_SettingType_73ec1b44(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_SettingDef_564e7757_k36ced5a2();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_types_Value_e585e563(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_SettingDef_564e7757_k769f3c2b();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<String> { k_strata_kernel_debug_types_SettingLevel_9efa7482(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>>) };
t_18 = k_strata_kernel_debug_set_6944618d_u(t_17, a0.f_4);
t_19 = __nm_cat(t_16, &*{t_18});
t_20 = k_strata_kernel_debug_types_SettingDef_564e7757_k6c5f0428();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<String> { k_strata_kernel_debug_types_SettingLevel_9efa7482(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<String>>) };
t_23 = k_strata_kernel_debug_option_9177956c_u(t_22, a0.f_5);
t_24 = __nm_cat(t_21, &*{t_23});
t_25 = k_strata_kernel_debug_types_SettingDef_564e7757_k88ec2d69();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<String> { k_strata_kernel_debug_types_ProductId_71c8f0df(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<String>>) };
t_28 = k_strata_kernel_debug_option_a7394fce_u(t_27, a0.f_6);
t_29 = __nm_cat(t_26, &*{t_28});
t_30 = k_strata_kernel_debug_types_SettingDef_564e7757_kb234cb03();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_33 = k_strata_kernel_debug_option_efd61121_u(t_32, a0.f_7);
t_34 = __nm_cat(t_31, &*{t_33});
t_35 = k_strata_kernel_debug_types_SettingDef_564e7757_k59552913();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = { (Arc::new(move |_a0: Tstrata_types_SettingAllowed| -> Arc<String> { k_strata_kernel_debug_types_SettingAllowed_290c4c34(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingAllowed) -> Arc<String>>) };
t_38 = k_strata_kernel_debug_option_9fb543c1_u(t_37, a0.f_8);
t_39 = __nm_cat(t_36, &*{t_38});
t_40 = k_strata_kernel_debug_types_SettingDef_564e7757_kab005df2();
return __nm_cat(t_39, &*{t_40});
}

fn k_strata_kernel_debug_types_SettingDef_564e7757_k1f44dc19__nm_init() -> Arc<String> {
return Arc::new(String::from(", r#type: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k1f44dc19() -> Arc<String> { __nm_konst(8108762079257464769u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k1f44dc19", k_strata_kernel_debug_types_SettingDef_564e7757_k1f44dc19__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k34479d01__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k34479d01() -> Arc<String> { __nm_konst(10186157285805536961u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k34479d01", k_strata_kernel_debug_types_SettingDef_564e7757_k34479d01__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k36ced5a2__nm_init() -> Arc<String> {
return Arc::new(String::from(", default: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k36ced5a2() -> Arc<String> { __nm_konst(2389677675667706710u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k36ced5a2", k_strata_kernel_debug_types_SettingDef_564e7757_k36ced5a2__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k59552913__nm_init() -> Arc<String> {
return Arc::new(String::from(", allowed: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k59552913() -> Arc<String> { __nm_konst(1222118854745646304u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k59552913", k_strata_kernel_debug_types_SettingDef_564e7757_k59552913__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k6c5f0428__nm_init() -> Arc<String> {
return Arc::new(String::from(", locked_by: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k6c5f0428() -> Arc<String> { __nm_konst(15069857073417173832u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k6c5f0428", k_strata_kernel_debug_types_SettingDef_564e7757_k6c5f0428__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k769f3c2b__nm_init() -> Arc<String> {
return Arc::new(String::from(", levels: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k769f3c2b() -> Arc<String> { __nm_konst(11836611063190089376u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k769f3c2b", k_strata_kernel_debug_types_SettingDef_564e7757_k769f3c2b__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k79bf93fa__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("SettingDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k79bf93fa() -> Arc<String> { __nm_konst(18374207139830100791u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k79bf93fa", k_strata_kernel_debug_types_SettingDef_564e7757_k79bf93fa__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_k88ec2d69__nm_init() -> Arc<String> {
return Arc::new(String::from(", area: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_k88ec2d69() -> Arc<String> { __nm_konst(11570795285079919441u64, "k_strata_kernel_debug_types_SettingDef_564e7757_k88ec2d69", k_strata_kernel_debug_types_SettingDef_564e7757_k88ec2d69__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_kab005df2__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_kab005df2() -> Arc<String> { __nm_konst(1546949441464266829u64, "k_strata_kernel_debug_types_SettingDef_564e7757_kab005df2", k_strata_kernel_debug_types_SettingDef_564e7757_kab005df2__nm_init) }

fn k_strata_kernel_debug_types_SettingDef_564e7757_kb234cb03__nm_init() -> Arc<String> {
return Arc::new(String::from(", description: "));
}

pub fn k_strata_kernel_debug_types_SettingDef_564e7757_kb234cb03() -> Arc<String> { __nm_konst(10623411543016822417u64, "k_strata_kernel_debug_types_SettingDef_564e7757_kb234cb03", k_strata_kernel_debug_types_SettingDef_564e7757_kb234cb03__nm_init) }

pub fn k_strata_kernel_debug_types_SettingLevel_9efa7482(mut a0: Tstrata_types_SettingLevel) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_0 = k_strata_kernel_debug_types_SettingLevel_9efa7482_k0206e3a8();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_0 = k_strata_kernel_debug_types_SettingLevel_9efa7482_k7c114255();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_0 = k_strata_kernel_debug_types_SettingLevel_9efa7482_k13628a36();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_0 = k_strata_kernel_debug_types_SettingLevel_9efa7482_k63c63895();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k0206e3a8__nm_init() -> Arc<String> {
return Arc::new(String::from("Platform"));
}

pub fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k0206e3a8() -> Arc<String> { __nm_konst(2972510395593404181u64, "k_strata_kernel_debug_types_SettingLevel_9efa7482_k0206e3a8", k_strata_kernel_debug_types_SettingLevel_9efa7482_k0206e3a8__nm_init) }

fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k13628a36__nm_init() -> Arc<String> {
return Arc::new(String::from("Team"));
}

pub fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k13628a36() -> Arc<String> { __nm_konst(4547093417949325994u64, "k_strata_kernel_debug_types_SettingLevel_9efa7482_k13628a36", k_strata_kernel_debug_types_SettingLevel_9efa7482_k13628a36__nm_init) }

fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k63c63895__nm_init() -> Arc<String> {
return Arc::new(String::from("Person"));
}

pub fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k63c63895() -> Arc<String> { __nm_konst(12341936666102360556u64, "k_strata_kernel_debug_types_SettingLevel_9efa7482_k63c63895", k_strata_kernel_debug_types_SettingLevel_9efa7482_k63c63895__nm_init) }

fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k7c114255__nm_init() -> Arc<String> {
return Arc::new(String::from("Tenant"));
}

pub fn k_strata_kernel_debug_types_SettingLevel_9efa7482_k7c114255() -> Arc<String> { __nm_konst(12125226390679601633u64, "k_strata_kernel_debug_types_SettingLevel_9efa7482_k7c114255", k_strata_kernel_debug_types_SettingLevel_9efa7482_k7c114255__nm_init) }

pub fn k_strata_kernel_debug_types_SettingType_73ec1b44(mut a0: Tstrata_types_SettingType) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_SettingType_73ec1b44_k239268d6();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_SettingType_73ec1b44_k65814ed0();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_SettingType_73ec1b44_k239268d6__nm_init() -> Arc<String> {
return Arc::new(String::from("SettingType("));
}

pub fn k_strata_kernel_debug_types_SettingType_73ec1b44_k239268d6() -> Arc<String> { __nm_konst(13213618942553614656u64, "k_strata_kernel_debug_types_SettingType_73ec1b44_k239268d6", k_strata_kernel_debug_types_SettingType_73ec1b44_k239268d6__nm_init) }

fn k_strata_kernel_debug_types_SettingType_73ec1b44_k65814ed0__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_SettingType_73ec1b44_k65814ed0() -> Arc<String> { __nm_konst(4850108975681904478u64, "k_strata_kernel_debug_types_SettingType_73ec1b44_k65814ed0", k_strata_kernel_debug_types_SettingType_73ec1b44_k65814ed0__nm_init) }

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

pub fn k_strata_kernel_debug_types_StateRevision_b86e51a4(mut a0: Tstrata_types_StateRevision) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f();
t_1 = k_strata_kernel_debug_u64_e56c4624(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7() -> Arc<String> { __nm_konst(6812051879126834807u64, "k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7", k_strata_kernel_debug_types_StateRevision_b86e51a4_k9bfb28e7__nm_init) }

fn k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f__nm_init() -> Arc<String> {
return Arc::new(String::from("StateRevision("));
}

pub fn k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f() -> Arc<String> { __nm_konst(11898151779782115178u64, "k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f", k_strata_kernel_debug_types_StateRevision_b86e51a4_kad58431f__nm_init) }

pub fn k_strata_kernel_debug_types_StructuredBloc_54014057(mut a0: Tstrata_types_StructuredBlocks) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_StructuredBloc_54014057_k7d4a1de9();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_StructuredBloc_54014057_k845e45be();
return __nm_cat(t_2, &*{t_3});
}

fn k_strata_kernel_debug_types_StructuredBloc_54014057_k7d4a1de9__nm_init() -> Arc<String> {
return Arc::new(String::from("StructuredBlocks("));
}

pub fn k_strata_kernel_debug_types_StructuredBloc_54014057_k7d4a1de9() -> Arc<String> { __nm_konst(2947202653663682072u64, "k_strata_kernel_debug_types_StructuredBloc_54014057_k7d4a1de9", k_strata_kernel_debug_types_StructuredBloc_54014057_k7d4a1de9__nm_init) }

fn k_strata_kernel_debug_types_StructuredBloc_54014057_k845e45be__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_StructuredBloc_54014057_k845e45be() -> Arc<String> { __nm_konst(13765224023573011791u64, "k_strata_kernel_debug_types_StructuredBloc_54014057_k845e45be", k_strata_kernel_debug_types_StructuredBloc_54014057_k845e45be__nm_init) }

pub fn k_strata_kernel_debug_types_TenantOperatio_11a47cee(mut a0: Tstrata_types_TenantOperationLeg) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_TenantOperatio_11a47cee_k38de0578();
t_1 = k_strata_kernel_debug_types_TenantOperatio_580c04e8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TenantOperatio_11a47cee_k1ac74112();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_TenantOperatio_11a47cee_k4ab3abe9();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_option_1f5f57a2_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_TenantOperatio_11a47cee_k50bb573c();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_Expr_8b7b0c49(a0.f_3);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_TenantOperatio_11a47cee_kac8b3981();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k1ac74112__nm_init() -> Arc<String> {
return Arc::new(String::from(", unit: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k1ac74112() -> Arc<String> { __nm_konst(18346203236654997496u64, "k_strata_kernel_debug_types_TenantOperatio_11a47cee_k1ac74112", k_strata_kernel_debug_types_TenantOperatio_11a47cee_k1ac74112__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k4ab3abe9__nm_init() -> Arc<String> {
return Arc::new(String::from(", scope: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k4ab3abe9() -> Arc<String> { __nm_konst(8675522580853770814u64, "k_strata_kernel_debug_types_TenantOperatio_11a47cee_k4ab3abe9", k_strata_kernel_debug_types_TenantOperatio_11a47cee_k4ab3abe9__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k50bb573c__nm_init() -> Arc<String> {
return Arc::new(String::from(", amount: "));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_k50bb573c() -> Arc<String> { __nm_konst(7493641023756404783u64, "k_strata_kernel_debug_types_TenantOperatio_11a47cee_k50bb573c", k_strata_kernel_debug_types_TenantOperatio_11a47cee_k50bb573c__nm_init) }

fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_kac8b3981__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TenantOperatio_11a47cee_kac8b3981() -> Arc<String> { __nm_konst(16369544717094592065u64, "k_strata_kernel_debug_types_TenantOperatio_11a47cee_kac8b3981", k_strata_kernel_debug_types_TenantOperatio_11a47cee_kac8b3981__nm_init) }

pub fn k_strata_kernel_debug_types_TenantOperatio_3a465b53(mut a0: Tstrata_types_TenantOperationDef) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationSubject| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Arc<String>>);
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationCondition| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>>);
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>);
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<dyn Fn(Tstrata_types_AgentPolicy) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_AgentPolicy| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AgentPolicy) -> Arc<String>>);
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_kb6b59a04();
t_1 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_kdd7ff7c8();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_kc59ddf58();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_6d7a2f55(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_array_6462ce2f_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_kae015838();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_TenantOperatio_641e3090(a0.f_3);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_k54d6d7ca();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationSubject| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_163660c2(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Arc<String>>) };
t_19 = k_strata_kernel_debug_option_4ee7440e_u(t_18, a0.f_4);
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_kfcea1fbe();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_5e95271f(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>>) };
t_24 = k_strata_kernel_debug_array_8d4bb1d4_u(t_23, a0.f_5);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_k96a09379();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>) };
t_29 = k_strata_kernel_debug_array_83cba083_u(t_28, a0.f_6);
t_30 = __nm_cat(t_27, &*{t_29});
t_31 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_k16095bcd();
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = { (Arc::new(move |_a0: Tstrata_types_AgentPolicy| -> Arc<String> { k_strata_kernel_debug_types_AgentPolicy_52f85771(_a0) }) as Arc<dyn Fn(Tstrata_types_AgentPolicy) -> Arc<String>>) };
t_34 = k_strata_kernel_debug_option_cbf2c7e4_u(t_33, a0.f_7);
t_35 = __nm_cat(t_32, &*{t_34});
t_36 = k_strata_kernel_debug_types_TenantOperatio_3a465b53_kf12e9e66();
return __nm_cat(t_35, &*{t_36});
}

pub fn k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a(mut a0: Tstrata_types_TenantOperationStep) -> Arc<String> {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>);
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut v_17: Arc<String> = Arc::new(String::new());
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_35: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>);
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut v_39: Arc<String> = Arc::new(String::new());
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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
let mut v_54: Arc<String> = Arc::new(String::new());
let mut v_55: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_56: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_57: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Arc<String> = Arc::new(String::new());
let mut v_60: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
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
let mut t_74: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>);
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
let mut t_87: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>);
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut v_91: Arc<String> = Arc::new(String::new());
let mut v_92: Arc<String> = Arc::new(String::new());
let mut v_93: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut v_111: Arc<String> = Arc::new(String::new());
let mut v_112: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_113: Arc<String> = Arc::new(String::new());
let mut v_114: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationLeg| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Arc<String>>);
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>);
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut v_133: Arc<String> = Arc::new(String::new());
let mut v_134: Arc<String> = Arc::new(String::new());
let mut v_135: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut v_153: Arc<String> = Arc::new(String::new());
let mut v_154: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_155: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_156: Arc<String> = Arc::new(String::new());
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
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut v_173: Arc<String> = Arc::new(String::new());
let mut v_174: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_175: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_176: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>);
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>);
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut v_195: Arc<String> = Arc::new(String::new());
let mut v_196: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_197: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_198: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut r_215: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
t_3 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k963ba196();
t_4 = k_strata_kernel_debug_str_366768f8(v_0);
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k8f5176ce();
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_1);
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kc7b7f58f();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_map_dd8188b6_u(t_12, t_13, v_2);
t_15 = __nm_cat(t_11, &*{t_14});
t_16 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_15, &*{t_16});
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
v_20 = __f3;
t_21 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k598272d5();
t_22 = k_strata_kernel_debug_str_366768f8(v_17);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k8f5176ce();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_18);
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7505550c();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_19);
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kc7b7f58f();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_35 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_36 = k_strata_kernel_debug_map_dd8188b6_u(t_34, t_35, v_20);
t_37 = __nm_cat(t_33, &*{t_36});
t_38 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_37, &*{t_38});
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_39 = __f0;
v_40 = __f1;
v_41 = __f2;
t_42 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kf2ab17a5();
t_43 = k_strata_kernel_debug_str_366768f8(v_39);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k8f5176ce();
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_40);
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7505550c();
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_41);
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_52, &*{t_53});
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_54 = __f0;
v_55 = __f1;
v_56 = __f2;
v_57 = __f3;
v_58 = __f4;
v_59 = __f5;
v_60 = __f6;
t_61 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k5c999275();
t_62 = k_strata_kernel_debug_str_366768f8(v_54);
t_63 = __nm_cat(t_61, &*{t_62});
t_64 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kfdc1424d();
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = k_strata_kernel_debug_types_TenantOperatio_580c04e8(v_55);
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kfba615fd();
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_56);
t_71 = __nm_cat(t_69, &*{t_70});
t_72 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k5ef9db99();
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_75 = k_strata_kernel_debug_option_1f5f57a2_u(t_74, v_57);
t_76 = __nm_cat(t_73, &*{t_75});
t_77 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ke5fb5ffd();
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_58);
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kd16fac44();
t_82 = __nm_cat(t_80, &*{t_81});
t_83 = k_strata_kernel_debug_str_366768f8(v_59);
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k3da1b12b();
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_88 = k_strata_kernel_debug_option_1f5f57a2_u(t_87, v_60);
t_89 = __nm_cat(t_86, &*{t_88});
t_90 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_89, &*{t_90});
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_91 = __f0;
v_92 = __f1;
v_93 = __f2;
v_94 = __f3;
t_95 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k2191876c();
t_96 = k_strata_kernel_debug_str_366768f8(v_91);
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k33bc82c7();
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = k_strata_kernel_debug_str_366768f8(v_92);
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k3da1b12b();
t_103 = __nm_cat(t_101, &*{t_102});
t_104 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_93);
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kd16fac44();
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = k_strata_kernel_debug_str_366768f8(v_94);
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_109, &*{t_110});
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_111 = __f0;
v_112 = __f1;
v_113 = __f2;
v_114 = __f3;
t_115 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k19b3ae34();
t_116 = k_strata_kernel_debug_str_366768f8(v_111);
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k14c11177();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationLeg| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_11a47cee(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Arc<String>>) };
t_121 = k_strata_kernel_debug_array_0976565c_u(t_120, v_112);
t_122 = __nm_cat(t_119, &*{t_121});
t_123 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kd16fac44();
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = k_strata_kernel_debug_str_366768f8(v_113);
t_126 = __nm_cat(t_124, &*{t_125});
t_127 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k3da1b12b();
t_128 = __nm_cat(t_126, &*{t_127});
t_129 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<String> { k_strata_kernel_debug_types_Expr_8b7b0c49(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<String>>) };
t_130 = k_strata_kernel_debug_option_1f5f57a2_u(t_129, v_114);
t_131 = __nm_cat(t_128, &*{t_130});
t_132 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_131, &*{t_132});
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_133 = __f0;
v_134 = __f1;
v_135 = __f2;
v_136 = __f3;
t_137 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k36061643();
t_138 = k_strata_kernel_debug_str_366768f8(v_133);
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kb750012f();
t_141 = __nm_cat(t_139, &*{t_140});
t_142 = k_strata_kernel_debug_str_366768f8(v_134);
t_143 = __nm_cat(t_141, &*{t_142});
t_144 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k3da1b12b();
t_145 = __nm_cat(t_143, &*{t_144});
t_146 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_135);
t_147 = __nm_cat(t_145, &*{t_146});
t_148 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kd16fac44();
t_149 = __nm_cat(t_147, &*{t_148});
t_150 = k_strata_kernel_debug_str_366768f8(v_136);
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_151, &*{t_152});
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_153 = __f0;
v_154 = __f1;
v_155 = __f2;
v_156 = __f3;
t_157 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ka5bb6b20();
t_158 = k_strata_kernel_debug_str_366768f8(v_153);
t_159 = __nm_cat(t_157, &*{t_158});
t_160 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k8f5176ce();
t_161 = __nm_cat(t_159, &*{t_160});
t_162 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_154);
t_163 = __nm_cat(t_161, &*{t_162});
t_164 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k7d78a031();
t_165 = __nm_cat(t_163, &*{t_164});
t_166 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_155);
t_167 = __nm_cat(t_165, &*{t_166});
t_168 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k55a89ffb();
t_169 = __nm_cat(t_167, &*{t_168});
t_170 = k_strata_kernel_debug_str_366768f8(v_156);
t_171 = __nm_cat(t_169, &*{t_170});
t_172 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_171, &*{t_172});
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_173 = __f0;
v_174 = __f1;
v_175 = __f2;
v_176 = __f3;
t_177 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k9f121c00();
t_178 = k_strata_kernel_debug_str_366768f8(v_173);
t_179 = __nm_cat(t_177, &*{t_178});
t_180 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k0a18b6f5();
t_181 = __nm_cat(t_179, &*{t_180});
t_182 = k_strata_kernel_debug_types_BranchTest_e9c46891(v_174);
t_183 = __nm_cat(t_181, &*{t_182});
t_184 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k0a0c305b();
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>) };
t_187 = k_strata_kernel_debug_array_83cba083_u(t_186, v_175);
t_188 = __nm_cat(t_185, &*{t_187});
t_189 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k33f73b04();
t_190 = __nm_cat(t_188, &*{t_189});
t_191 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Arc<String> { k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>) };
t_192 = k_strata_kernel_debug_array_83cba083_u(t_191, v_176);
t_193 = __nm_cat(t_190, &*{t_192});
t_194 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_193, &*{t_194});
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_195 = __f0;
v_196 = __f1;
v_197 = __f2;
v_198 = __f3;
t_199 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_ke38d7c18();
t_200 = k_strata_kernel_debug_str_366768f8(v_195);
t_201 = __nm_cat(t_199, &*{t_200});
t_202 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k994d34ee();
t_203 = __nm_cat(t_201, &*{t_202});
t_204 = k_strata_kernel_debug_types_SettingId_649eb2b6(v_196);
t_205 = __nm_cat(t_203, &*{t_204});
t_206 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kbc100dd6();
t_207 = __nm_cat(t_205, &*{t_206});
t_208 = k_strata_kernel_debug_types_OperationSetti_36ca4ed5(v_197);
t_209 = __nm_cat(t_207, &*{t_208});
t_210 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_k245b49e9();
t_211 = __nm_cat(t_209, &*{t_210});
t_212 = k_strata_kernel_debug_types_Expr_8b7b0c49(v_198);
t_213 = __nm_cat(t_211, &*{t_212});
t_214 = k_strata_kernel_debug_types_TenantOperatio_6a6a6c8a_kaf22c95b();
r_215 = __nm_cat(t_213, &*{t_214});
}
_ => {
__nm_trap();
}
}
}
return r_215;
}

pub fn k_strata_kernel_debug_types_TokenDecl_343cbc14(mut a0: Tstrata_types_TokenDecl) -> Arc<String> {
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
t_0 = k_strata_kernel_debug_types_TokenDecl_343cbc14_k22c9e73c();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_TokenDecl_343cbc14_kad57ef5e();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_Expression_c139f414(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_TokenDecl_343cbc14_k24fe9989();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_TokenDecl_343cbc14_ka1dd1477();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_TokenDecl_343cbc14_k22c9e73c__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("TokenDecl { ")), &*{Arc::new(String::from("name: "))});
}

pub fn k_strata_kernel_debug_types_TokenDecl_343cbc14_k22c9e73c() -> Arc<String> { __nm_konst(6079518616009344765u64, "k_strata_kernel_debug_types_TokenDecl_343cbc14_k22c9e73c", k_strata_kernel_debug_types_TokenDecl_343cbc14_k22c9e73c__nm_init) }

fn k_strata_kernel_debug_types_TokenDecl_343cbc14_k24fe9989__nm_init() -> Arc<String> {
return Arc::new(String::from(", fallback: "));
}

pub fn k_strata_kernel_debug_types_TokenDecl_343cbc14_k24fe9989() -> Arc<String> { __nm_konst(6615411081345734983u64, "k_strata_kernel_debug_types_TokenDecl_343cbc14_k24fe9989", k_strata_kernel_debug_types_TokenDecl_343cbc14_k24fe9989__nm_init) }

fn k_strata_kernel_debug_types_TokenDecl_343cbc14_ka1dd1477__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_TokenDecl_343cbc14_ka1dd1477() -> Arc<String> { __nm_konst(16806005383183487766u64, "k_strata_kernel_debug_types_TokenDecl_343cbc14_ka1dd1477", k_strata_kernel_debug_types_TokenDecl_343cbc14_ka1dd1477__nm_init) }

fn k_strata_kernel_debug_types_TokenDecl_343cbc14_kad57ef5e__nm_init() -> Arc<String> {
return Arc::new(String::from(", expression: "));
}

pub fn k_strata_kernel_debug_types_TokenDecl_343cbc14_kad57ef5e() -> Arc<String> { __nm_konst(17896101244483615634u64, "k_strata_kernel_debug_types_TokenDecl_343cbc14_kad57ef5e", k_strata_kernel_debug_types_TokenDecl_343cbc14_kad57ef5e__nm_init) }

pub fn k_strata_kernel_debug_types_UiAction_503ccc76(mut a0: Tstrata_types_UiAction) -> Arc<String> {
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
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<dyn Fn(Tstrata_types_UiWhenRefused) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_UiWhenRefused| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiWhenRefused) -> Arc<String>>);
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_UiAction_503ccc76_kf7c69fe3();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiAction_503ccc76_k1daa6978();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_UiAction_503ccc76_kf2870b8d();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_UiAction_503ccc76_k45a33c20();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_14 = k_strata_kernel_debug_option_efd61121_u(t_13, a0.f_3);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_kernel_debug_types_UiAction_503ccc76_k6ac08cdb();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_19 = k_strata_kernel_debug_option_efd61121_u(t_18, a0.f_4);
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = k_strata_kernel_debug_types_UiAction_503ccc76_k44bc380e();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_25 = k_strata_kernel_debug_map_5a23b334_u(t_23, t_24, a0.f_5);
t_26 = __nm_cat(t_22, &*{t_25});
t_27 = k_strata_kernel_debug_types_UiAction_503ccc76_kffc1f63f();
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_30 = k_strata_kernel_debug_option_efd61121_u(t_29, a0.f_6);
t_31 = __nm_cat(t_28, &*{t_30});
t_32 = k_strata_kernel_debug_types_UiAction_503ccc76_k4044ffea();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_debug_types_UiOutcome_22e4217a(a0.f_7);
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = k_strata_kernel_debug_types_UiAction_503ccc76_k1ee8d77c();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6(a0.f_8);
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = k_strata_kernel_debug_types_UiAction_503ccc76_k5aef35e8();
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = { (Arc::new(move |_a0: Tstrata_types_UiWhenRefused| -> Arc<String> { k_strata_kernel_debug_types_UiWhenRefused_046b46d0(_a0) }) as Arc<dyn Fn(Tstrata_types_UiWhenRefused) -> Arc<String>>) };
t_43 = k_strata_kernel_debug_option_150f0175_u(t_42, a0.f_9);
t_44 = __nm_cat(t_41, &*{t_43});
t_45 = k_strata_kernel_debug_types_UiAction_503ccc76_k506b2864();
return __nm_cat(t_44, &*{t_45});
}

fn k_strata_kernel_debug_types_UiAction_503ccc76_k1daa6978__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k1daa6978() -> Arc<String> { __nm_konst(7564980318542631822u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k1daa6978", k_strata_kernel_debug_types_UiAction_503ccc76_k1daa6978__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k1ee8d77c__nm_init() -> Arc<String> {
return Arc::new(String::from(", on_error: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k1ee8d77c() -> Arc<String> { __nm_konst(7925083350462650728u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k1ee8d77c", k_strata_kernel_debug_types_UiAction_503ccc76_k1ee8d77c__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k4044ffea__nm_init() -> Arc<String> {
return Arc::new(String::from(", on_success: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k4044ffea() -> Arc<String> { __nm_konst(17024553727345724219u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k4044ffea", k_strata_kernel_debug_types_UiAction_503ccc76_k4044ffea__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k44bc380e__nm_init() -> Arc<String> {
return Arc::new(String::from(", arguments: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k44bc380e() -> Arc<String> { __nm_konst(15923252305008320172u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k44bc380e", k_strata_kernel_debug_types_UiAction_503ccc76_k44bc380e__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k45a33c20__nm_init() -> Arc<String> {
return Arc::new(String::from(", form: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k45a33c20() -> Arc<String> { __nm_konst(7443349241698102389u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k45a33c20", k_strata_kernel_debug_types_UiAction_503ccc76_k45a33c20__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k506b2864__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k506b2864() -> Arc<String> { __nm_konst(3324899553241414720u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k506b2864", k_strata_kernel_debug_types_UiAction_503ccc76_k506b2864__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k5aef35e8__nm_init() -> Arc<String> {
return Arc::new(String::from(", when_refused: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k5aef35e8() -> Arc<String> { __nm_konst(7640912009097416396u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k5aef35e8", k_strata_kernel_debug_types_UiAction_503ccc76_k5aef35e8__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_k6ac08cdb__nm_init() -> Arc<String> {
return Arc::new(String::from(", row: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_k6ac08cdb() -> Arc<String> { __nm_konst(5101454574903080689u64, "k_strata_kernel_debug_types_UiAction_503ccc76_k6ac08cdb", k_strata_kernel_debug_types_UiAction_503ccc76_k6ac08cdb__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_kf2870b8d__nm_init() -> Arc<String> {
return Arc::new(String::from(", operation: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_kf2870b8d() -> Arc<String> { __nm_konst(1478698011617721356u64, "k_strata_kernel_debug_types_UiAction_503ccc76_kf2870b8d", k_strata_kernel_debug_types_UiAction_503ccc76_kf2870b8d__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_kf7c69fe3__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiAction { ")), &*{Arc::new(String::from("screen: "))});
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_kf7c69fe3() -> Arc<String> { __nm_konst(3498829468234711872u64, "k_strata_kernel_debug_types_UiAction_503ccc76_kf7c69fe3", k_strata_kernel_debug_types_UiAction_503ccc76_kf7c69fe3__nm_init) }

fn k_strata_kernel_debug_types_UiAction_503ccc76_kffc1f63f__nm_init() -> Arc<String> {
return Arc::new(String::from(", confirm: "));
}

pub fn k_strata_kernel_debug_types_UiAction_503ccc76_kffc1f63f() -> Arc<String> { __nm_konst(10572384592363608846u64, "k_strata_kernel_debug_types_UiAction_503ccc76_kffc1f63f", k_strata_kernel_debug_types_UiAction_503ccc76_kffc1f63f__nm_init) }

pub fn k_strata_kernel_debug_types_UiAuth_a202f85b(mut a0: Tstrata_types_UiAuth) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiAuth::C0 => {
r_0 = k_strata_kernel_debug_types_UiAuth_a202f85b_k9d1117f9();
}
__nm_Tstrata_types_UiAuth::C1 => {
r_0 = k_strata_kernel_debug_types_UiAuth_a202f85b_k8836bd0f();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiAuth_a202f85b_k8836bd0f__nm_init() -> Arc<String> {
return Arc::new(String::from("Session"));
}

pub fn k_strata_kernel_debug_types_UiAuth_a202f85b_k8836bd0f() -> Arc<String> { __nm_konst(7956292505846148849u64, "k_strata_kernel_debug_types_UiAuth_a202f85b_k8836bd0f", k_strata_kernel_debug_types_UiAuth_a202f85b_k8836bd0f__nm_init) }

fn k_strata_kernel_debug_types_UiAuth_a202f85b_k9d1117f9__nm_init() -> Arc<String> {
return Arc::new(String::from("Anyone"));
}

pub fn k_strata_kernel_debug_types_UiAuth_a202f85b_k9d1117f9() -> Arc<String> { __nm_konst(7700159714613465808u64, "k_strata_kernel_debug_types_UiAuth_a202f85b_k9d1117f9", k_strata_kernel_debug_types_UiAuth_a202f85b_k9d1117f9__nm_init) }

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781(mut a0: Tstrata_types_UiControl) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiControl::C0 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_ka8edc78c();
}
__nm_Tstrata_types_UiControl::C1 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_k4c1900e7();
}
__nm_Tstrata_types_UiControl::C2 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_kee857bad();
}
__nm_Tstrata_types_UiControl::C3 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_k08af6760();
}
__nm_Tstrata_types_UiControl::C4 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_k58977f79();
}
__nm_Tstrata_types_UiControl::C5 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_ke88e32ff();
}
__nm_Tstrata_types_UiControl::C6 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_k204837e3();
}
__nm_Tstrata_types_UiControl::C7 => {
r_0 = k_strata_kernel_debug_types_UiControl_fd9ea781_kba9cb080();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiControl_fd9ea781_k08af6760__nm_init() -> Arc<String> {
return Arc::new(String::from("Checkbox"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_k08af6760() -> Arc<String> { __nm_konst(16373446386235718451u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_k08af6760", k_strata_kernel_debug_types_UiControl_fd9ea781_k08af6760__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_k204837e3__nm_init() -> Arc<String> {
return Arc::new(String::from("Date"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_k204837e3() -> Arc<String> { __nm_konst(8077864831431065902u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_k204837e3", k_strata_kernel_debug_types_UiControl_fd9ea781_k204837e3__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_k4c1900e7__nm_init() -> Arc<String> {
return Arc::new(String::from("Textarea"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_k4c1900e7() -> Arc<String> { __nm_konst(11874297113293938989u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_k4c1900e7", k_strata_kernel_debug_types_UiControl_fd9ea781_k4c1900e7__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_k58977f79__nm_init() -> Arc<String> {
return Arc::new(String::from("Select"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_k58977f79() -> Arc<String> { __nm_konst(6404223483779437106u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_k58977f79", k_strata_kernel_debug_types_UiControl_fd9ea781_k58977f79__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_ka8edc78c__nm_init() -> Arc<String> {
return Arc::new(String::from("Text"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_ka8edc78c() -> Arc<String> { __nm_konst(17979899628992723399u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_ka8edc78c", k_strata_kernel_debug_types_UiControl_fd9ea781_ka8edc78c__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_kba9cb080__nm_init() -> Arc<String> {
return Arc::new(String::from("Number"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_kba9cb080() -> Arc<String> { __nm_konst(5386778665542910978u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_kba9cb080", k_strata_kernel_debug_types_UiControl_fd9ea781_kba9cb080__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_ke88e32ff__nm_init() -> Arc<String> {
return Arc::new(String::from("Radio"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_ke88e32ff() -> Arc<String> { __nm_konst(7274082490573094779u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_ke88e32ff", k_strata_kernel_debug_types_UiControl_fd9ea781_ke88e32ff__nm_init) }

fn k_strata_kernel_debug_types_UiControl_fd9ea781_kee857bad__nm_init() -> Arc<String> {
return Arc::new(String::from("Password"));
}

pub fn k_strata_kernel_debug_types_UiControl_fd9ea781_kee857bad() -> Arc<String> { __nm_konst(14117786438563632270u64, "k_strata_kernel_debug_types_UiControl_fd9ea781_kee857bad", k_strata_kernel_debug_types_UiControl_fd9ea781_kee857bad__nm_init) }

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

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9(mut a0: Tstrata_types_UiElement) -> Arc<String> {
let mut v_0: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut v_20: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_UiElement_3d9adec9_kae46a3dd();
t_2 = k_strata_kernel_debug_types_UiScreen_b28a84f4(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371();
r_30 = __nm_cat(t_3, &*{t_4});
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_debug_types_UiElement_3d9adec9_kb3e9432c();
t_7 = k_strata_kernel_debug_types_UiForm_737d8006(v_5);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371();
r_30 = __nm_cat(t_8, &*{t_9});
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_debug_types_UiElement_3d9adec9_ka40f58fe();
t_12 = k_strata_kernel_debug_types_UiAction_503ccc76(v_10);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371();
r_30 = __nm_cat(t_13, &*{t_14});
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_debug_types_UiElement_3d9adec9_k58cdf10b();
t_17 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010(v_15);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371();
r_30 = __nm_cat(t_18, &*{t_19});
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2cf81bac();
t_22 = k_strata_kernel_debug_types_UiErrorMessage_453c381e(v_20);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371();
r_30 = __nm_cat(t_23, &*{t_24});
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_debug_types_UiElement_3d9adec9_k9829d9aa();
t_27 = k_strata_kernel_debug_types_UiPresentation_6785b2cb(v_25);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371();
r_30 = __nm_cat(t_28, &*{t_29});
}
_ => {
__nm_trap();
}
}
}
return r_30;
}

fn k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371() -> Arc<String> { __nm_konst(14106725448082875232u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371", k_strata_kernel_debug_types_UiElement_3d9adec9_k2057e371__nm_init) }

fn k_strata_kernel_debug_types_UiElement_3d9adec9_k2cf81bac__nm_init() -> Arc<String> {
return Arc::new(String::from("ErrorMessage("));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_k2cf81bac() -> Arc<String> { __nm_konst(14285595023391551117u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_k2cf81bac", k_strata_kernel_debug_types_UiElement_3d9adec9_k2cf81bac__nm_init) }

fn k_strata_kernel_debug_types_UiElement_3d9adec9_k58cdf10b__nm_init() -> Arc<String> {
return Arc::new(String::from("LiveBinding("));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_k58cdf10b() -> Arc<String> { __nm_konst(9689328542429917231u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_k58cdf10b", k_strata_kernel_debug_types_UiElement_3d9adec9_k58cdf10b__nm_init) }

fn k_strata_kernel_debug_types_UiElement_3d9adec9_k9829d9aa__nm_init() -> Arc<String> {
return Arc::new(String::from("Presentation("));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_k9829d9aa() -> Arc<String> { __nm_konst(16995885117027353723u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_k9829d9aa", k_strata_kernel_debug_types_UiElement_3d9adec9_k9829d9aa__nm_init) }

fn k_strata_kernel_debug_types_UiElement_3d9adec9_ka40f58fe__nm_init() -> Arc<String> {
return Arc::new(String::from("Action("));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_ka40f58fe() -> Arc<String> { __nm_konst(3695116090336276055u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_ka40f58fe", k_strata_kernel_debug_types_UiElement_3d9adec9_ka40f58fe__nm_init) }

fn k_strata_kernel_debug_types_UiElement_3d9adec9_kae46a3dd__nm_init() -> Arc<String> {
return Arc::new(String::from("Screen("));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_kae46a3dd() -> Arc<String> { __nm_konst(10748481166477697396u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_kae46a3dd", k_strata_kernel_debug_types_UiElement_3d9adec9_kae46a3dd__nm_init) }

fn k_strata_kernel_debug_types_UiElement_3d9adec9_kb3e9432c__nm_init() -> Arc<String> {
return Arc::new(String::from("Form("));
}

pub fn k_strata_kernel_debug_types_UiElement_3d9adec9_kb3e9432c() -> Arc<String> { __nm_konst(35675534024090590u64, "k_strata_kernel_debug_types_UiElement_3d9adec9_kb3e9432c", k_strata_kernel_debug_types_UiElement_3d9adec9_kb3e9432c__nm_init) }

pub fn k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6(mut a0: Tstrata_types_UiErrorDisplay) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiErrorDisplay::C0 => {
r_0 = k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_kc9734c52();
}
__nm_Tstrata_types_UiErrorDisplay::C1 => {
r_0 = k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_k8f70db80();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_k8f70db80__nm_init() -> Arc<String> {
return Arc::new(String::from("Toast"));
}

pub fn k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_k8f70db80() -> Arc<String> { __nm_konst(9408185693063881614u64, "k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_k8f70db80", k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_k8f70db80__nm_init) }

fn k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_kc9734c52__nm_init() -> Arc<String> {
return Arc::new(String::from("Inline"));
}

pub fn k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_kc9734c52() -> Arc<String> { __nm_konst(2221537575034327635u64, "k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_kc9734c52", k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6_kc9734c52__nm_init) }

pub fn k_strata_kernel_debug_types_UiErrorField_1669fe3f(mut a0: Tstrata_types_UiErrorField) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiErrorField::C0 => {
r_0 = k_strata_kernel_debug_types_UiErrorField_1669fe3f_kab2a7a00();
}
__nm_Tstrata_types_UiErrorField::C1 => {
r_0 = k_strata_kernel_debug_types_UiErrorField_1669fe3f_k9d8947f5();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiErrorField_1669fe3f_k9d8947f5__nm_init() -> Arc<String> {
return Arc::new(String::from("Prefix"));
}

pub fn k_strata_kernel_debug_types_UiErrorField_1669fe3f_k9d8947f5() -> Arc<String> { __nm_konst(11774273420725322197u64, "k_strata_kernel_debug_types_UiErrorField_1669fe3f_k9d8947f5", k_strata_kernel_debug_types_UiErrorField_1669fe3f_k9d8947f5__nm_init) }

fn k_strata_kernel_debug_types_UiErrorField_1669fe3f_kab2a7a00__nm_init() -> Arc<String> {
return Arc::new(String::from("Name"));
}

pub fn k_strata_kernel_debug_types_UiErrorField_1669fe3f_kab2a7a00() -> Arc<String> { __nm_konst(12153995341544594759u64, "k_strata_kernel_debug_types_UiErrorField_1669fe3f_kab2a7a00", k_strata_kernel_debug_types_UiErrorField_1669fe3f_kab2a7a00__nm_init) }

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e(mut a0: Tstrata_types_UiErrorMessage) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<dyn Fn(Tstrata_types_UiErrorField) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_UiErrorField| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiErrorField) -> Arc<String>>);
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_k3b35afc0();
t_1 = k_strata_kernel_debug_types_UiErrorOn_e8348823(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_kfd0661c7();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_array_daa2c553_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9cd1197d();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_k5b5edcf8();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_15 = k_strata_kernel_debug_option_efd61121_u(t_14, a0.f_3);
t_16 = __nm_cat(t_13, &*{t_15});
t_17 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_k98181c67();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = { (Arc::new(move |_a0: Tstrata_types_UiErrorField| -> Arc<String> { k_strata_kernel_debug_types_UiErrorField_1669fe3f(_a0) }) as Arc<dyn Fn(Tstrata_types_UiErrorField) -> Arc<String>>) };
t_20 = k_strata_kernel_debug_option_0264567f_u(t_19, a0.f_4);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_ka66f2030();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_25 = k_strata_kernel_debug_array_daa2c553_u(t_24, a0.f_5);
t_26 = __nm_cat(t_23, &*{t_25});
t_27 = k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9644490d();
return __nm_cat(t_26, &*{t_27});
}

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k3b35afc0__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiErrorMessage { ")), &*{Arc::new(String::from("on: "))});
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k3b35afc0() -> Arc<String> { __nm_konst(5258530535238668456u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_k3b35afc0", k_strata_kernel_debug_types_UiErrorMessage_453c381e_k3b35afc0__nm_init) }

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k5b5edcf8__nm_init() -> Arc<String> {
return Arc::new(String::from(", fallback: "));
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k5b5edcf8() -> Arc<String> { __nm_konst(245600232846183371u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_k5b5edcf8", k_strata_kernel_debug_types_UiErrorMessage_453c381e_k5b5edcf8__nm_init) }

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9644490d__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9644490d() -> Arc<String> { __nm_konst(529323588478937925u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9644490d", k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9644490d__nm_init) }

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k98181c67__nm_init() -> Arc<String> {
return Arc::new(String::from(", field: "));
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k98181c67() -> Arc<String> { __nm_konst(17940629373884097674u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_k98181c67", k_strata_kernel_debug_types_UiErrorMessage_453c381e_k98181c67__nm_init) }

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9cd1197d__nm_init() -> Arc<String> {
return Arc::new(String::from(", text: "));
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9cd1197d() -> Arc<String> { __nm_konst(15851648932392991381u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9cd1197d", k_strata_kernel_debug_types_UiErrorMessage_453c381e_k9cd1197d__nm_init) }

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_ka66f2030__nm_init() -> Arc<String> {
return Arc::new(String::from(", applies_to: "));
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_ka66f2030() -> Arc<String> { __nm_konst(15794760732916652183u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_ka66f2030", k_strata_kernel_debug_types_UiErrorMessage_453c381e_ka66f2030__nm_init) }

fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_kfd0661c7__nm_init() -> Arc<String> {
return Arc::new(String::from(", kinds: "));
}

pub fn k_strata_kernel_debug_types_UiErrorMessage_453c381e_kfd0661c7() -> Arc<String> { __nm_konst(10967240147365812091u64, "k_strata_kernel_debug_types_UiErrorMessage_453c381e_kfd0661c7", k_strata_kernel_debug_types_UiErrorMessage_453c381e_kfd0661c7__nm_init) }

pub fn k_strata_kernel_debug_types_UiErrorOn_e8348823(mut a0: Tstrata_types_UiErrorOn) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiErrorOn::C0 => {
r_0 = k_strata_kernel_debug_types_UiErrorOn_e8348823_kae8a8e04();
}
__nm_Tstrata_types_UiErrorOn::C1 => {
r_0 = k_strata_kernel_debug_types_UiErrorOn_e8348823_k883a177e();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiErrorOn_e8348823_k883a177e__nm_init() -> Arc<String> {
return Arc::new(String::from("Error"));
}

pub fn k_strata_kernel_debug_types_UiErrorOn_e8348823_k883a177e() -> Arc<String> { __nm_konst(2823352892394566776u64, "k_strata_kernel_debug_types_UiErrorOn_e8348823_k883a177e", k_strata_kernel_debug_types_UiErrorOn_e8348823_k883a177e__nm_init) }

fn k_strata_kernel_debug_types_UiErrorOn_e8348823_kae8a8e04__nm_init() -> Arc<String> {
return Arc::new(String::from("Check"));
}

pub fn k_strata_kernel_debug_types_UiErrorOn_e8348823_kae8a8e04() -> Arc<String> { __nm_konst(7540501751411203158u64, "k_strata_kernel_debug_types_UiErrorOn_e8348823_kae8a8e04", k_strata_kernel_debug_types_UiErrorOn_e8348823_kae8a8e04__nm_init) }

pub fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b(mut a0: Tstrata_types_UiFieldDisplay) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_6: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<String>>| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>>);
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_8: Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>> = (Arc::new(|_p0: Tstd_Map_f7883c28| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>);
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k33b3ce5a();
t_1 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k58b85f68();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_map_5a23b334(t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_8 = (&*(t_6))(t_7);
t_9 = k_strata_kernel_debug_option_68c0d443_u(t_8, a0.f_1);
t_10 = __nm_cat(t_4, &*{t_9});
t_11 = k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k8491994e();
return __nm_cat(t_10, &*{t_11});
}

fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k33b3ce5a__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiFieldDisplay { ")), &*{Arc::new(String::from("display: "))});
}

pub fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k33b3ce5a() -> Arc<String> { __nm_konst(14506453125828099289u64, "k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k33b3ce5a", k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k33b3ce5a__nm_init) }

fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k58b85f68__nm_init() -> Arc<String> {
return Arc::new(String::from(", props: "));
}

pub fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k58b85f68() -> Arc<String> { __nm_konst(10828456979141817304u64, "k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k58b85f68", k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k58b85f68__nm_init) }

fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k8491994e__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k8491994e() -> Arc<String> { __nm_konst(8266778642851246448u64, "k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k8491994e", k_strata_kernel_debug_types_UiFieldDisplay_cae6408b_k8491994e__nm_init) }

pub fn k_strata_kernel_debug_types_UiField_55290d65(mut a0: Tstrata_types_UiField) -> Arc<String> {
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
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_UiOption| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<String>>);
let mut t_18: Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<String>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_UiOption>>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_UiOption>>) -> Arc<String>>);
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<dyn Fn(u8) -> Arc<String>> = (Arc::new(|_p0: u8| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<String>>);
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_UiField_55290d65_k380b9330();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiField_55290d65_kb166c206();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_UiField_55290d65_kb455808d();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_UiField_55290d65_k601cd088();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_types_UiControl_fd9ea781(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_UiField_55290d65_ke550b1a9();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = { (Arc::new(move |_a0: Tstrata_types_UiOption| -> Arc<String> { k_strata_kernel_debug_types_UiOption_ff7218c7(_a0) }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Arc<String>>) };
t_18 = k_strata_kernel_debug_array_2293952b(t_17);
t_19 = k_strata_kernel_debug_option_c21e8bb1_u(t_18, a0.f_4);
t_20 = __nm_cat(t_16, &*{t_19});
t_21 = k_strata_kernel_debug_types_UiField_55290d65_kb58eafa7();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = { (Arc::new(move |_a0: u8| -> Arc<String> { k_strata_kernel_debug_bool_a84b00b3(_a0) }) as Arc<dyn Fn(u8) -> Arc<String>>) };
t_24 = k_strata_kernel_debug_option_a85a9e3a_u(t_23, a0.f_5);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = k_strata_kernel_debug_types_UiField_55290d65_kdaa89681();
return __nm_cat(t_25, &*{t_26});
}

fn k_strata_kernel_debug_types_UiField_55290d65_k380b9330__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiField { ")), &*{Arc::new(String::from("name: "))});
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_k380b9330() -> Arc<String> { __nm_konst(4298570049558580121u64, "k_strata_kernel_debug_types_UiField_55290d65_k380b9330", k_strata_kernel_debug_types_UiField_55290d65_k380b9330__nm_init) }

fn k_strata_kernel_debug_types_UiField_55290d65_k601cd088__nm_init() -> Arc<String> {
return Arc::new(String::from(", control: "));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_k601cd088() -> Arc<String> { __nm_konst(11172284850095570174u64, "k_strata_kernel_debug_types_UiField_55290d65_k601cd088", k_strata_kernel_debug_types_UiField_55290d65_k601cd088__nm_init) }

fn k_strata_kernel_debug_types_UiField_55290d65_kb166c206__nm_init() -> Arc<String> {
return Arc::new(String::from(", input: "));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_kb166c206() -> Arc<String> { __nm_konst(9098289689036460522u64, "k_strata_kernel_debug_types_UiField_55290d65_kb166c206", k_strata_kernel_debug_types_UiField_55290d65_kb166c206__nm_init) }

fn k_strata_kernel_debug_types_UiField_55290d65_kb455808d__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_kb455808d() -> Arc<String> { __nm_konst(10465136792129114089u64, "k_strata_kernel_debug_types_UiField_55290d65_kb455808d", k_strata_kernel_debug_types_UiField_55290d65_kb455808d__nm_init) }

fn k_strata_kernel_debug_types_UiField_55290d65_kb58eafa7__nm_init() -> Arc<String> {
return Arc::new(String::from(", trim: "));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_kb58eafa7() -> Arc<String> { __nm_konst(7924107436280613461u64, "k_strata_kernel_debug_types_UiField_55290d65_kb58eafa7", k_strata_kernel_debug_types_UiField_55290d65_kb58eafa7__nm_init) }

fn k_strata_kernel_debug_types_UiField_55290d65_kdaa89681__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_kdaa89681() -> Arc<String> { __nm_konst(6706269409796458741u64, "k_strata_kernel_debug_types_UiField_55290d65_kdaa89681", k_strata_kernel_debug_types_UiField_55290d65_kdaa89681__nm_init) }

fn k_strata_kernel_debug_types_UiField_55290d65_ke550b1a9__nm_init() -> Arc<String> {
return Arc::new(String::from(", options: "));
}

pub fn k_strata_kernel_debug_types_UiField_55290d65_ke550b1a9() -> Arc<String> { __nm_konst(5180364246601060887u64, "k_strata_kernel_debug_types_UiField_55290d65_ke550b1a9", k_strata_kernel_debug_types_UiField_55290d65_ke550b1a9__nm_init) }

pub fn k_strata_kernel_debug_types_UiForm_737d8006(mut a0: Tstrata_types_UiForm) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_UiField) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_UiField| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiField) -> Arc<String>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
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
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_27: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<String>>| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<String>>) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>>);
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_29: Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>> = (Arc::new(|_p0: Tstd_Map_f7883c28| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<String>>);
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_UiForm_737d8006_k2ae65016();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiForm_737d8006_kf534956e();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_TenantOperatio_84b3e754(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_UiForm_737d8006_kd5e53616();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Tstrata_types_UiField| -> Arc<String> { k_strata_kernel_debug_types_UiField_55290d65(_a0) }) as Arc<dyn Fn(Tstrata_types_UiField) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_array_18f53501_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_UiForm_737d8006_kb5ec90c3();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_str_366768f8(a0.f_3);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_UiForm_737d8006_k47aa657d();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_debug_types_UiOutcome_22e4217a(a0.f_4);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_debug_types_UiForm_737d8006_k67b2ce21();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_debug_types_UiErrorDisplay_ffb85cc6(a0.f_5);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_UiForm_737d8006_k88ef5a26();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_27 = k_strata_kernel_debug_map_5a23b334(t_26);
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_29 = (&*(t_27))(t_28);
t_30 = k_strata_kernel_debug_option_68c0d443_u(t_29, a0.f_6);
t_31 = __nm_cat(t_25, &*{t_30});
t_32 = k_strata_kernel_debug_types_UiForm_737d8006_k63bd0402();
return __nm_cat(t_31, &*{t_32});
}

fn k_strata_kernel_debug_types_UiForm_737d8006_k2ae65016__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiForm { ")), &*{Arc::new(String::from("screen: "))});
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_k2ae65016() -> Arc<String> { __nm_konst(14762559625054939080u64, "k_strata_kernel_debug_types_UiForm_737d8006_k2ae65016", k_strata_kernel_debug_types_UiForm_737d8006_k2ae65016__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_k47aa657d__nm_init() -> Arc<String> {
return Arc::new(String::from(", on_success: "));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_k47aa657d() -> Arc<String> { __nm_konst(14749083609535788918u64, "k_strata_kernel_debug_types_UiForm_737d8006_k47aa657d", k_strata_kernel_debug_types_UiForm_737d8006_k47aa657d__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_k63bd0402__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_k63bd0402() -> Arc<String> { __nm_konst(1528060082300544879u64, "k_strata_kernel_debug_types_UiForm_737d8006_k63bd0402", k_strata_kernel_debug_types_UiForm_737d8006_k63bd0402__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_k67b2ce21__nm_init() -> Arc<String> {
return Arc::new(String::from(", on_error: "));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_k67b2ce21() -> Arc<String> { __nm_konst(17317428353134861920u64, "k_strata_kernel_debug_types_UiForm_737d8006_k67b2ce21", k_strata_kernel_debug_types_UiForm_737d8006_k67b2ce21__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_k88ef5a26__nm_init() -> Arc<String> {
return Arc::new(String::from(", prefill: "));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_k88ef5a26() -> Arc<String> { __nm_konst(12209671147512569293u64, "k_strata_kernel_debug_types_UiForm_737d8006_k88ef5a26", k_strata_kernel_debug_types_UiForm_737d8006_k88ef5a26__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_kb5ec90c3__nm_init() -> Arc<String> {
return Arc::new(String::from(", submit_label: "));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_kb5ec90c3() -> Arc<String> { __nm_konst(4925061717634819899u64, "k_strata_kernel_debug_types_UiForm_737d8006_kb5ec90c3", k_strata_kernel_debug_types_UiForm_737d8006_kb5ec90c3__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_kd5e53616__nm_init() -> Arc<String> {
return Arc::new(String::from(", fields: "));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_kd5e53616() -> Arc<String> { __nm_konst(1977544553370350383u64, "k_strata_kernel_debug_types_UiForm_737d8006_kd5e53616", k_strata_kernel_debug_types_UiForm_737d8006_kd5e53616__nm_init) }

fn k_strata_kernel_debug_types_UiForm_737d8006_kf534956e__nm_init() -> Arc<String> {
return Arc::new(String::from(", operation: "));
}

pub fn k_strata_kernel_debug_types_UiForm_737d8006_kf534956e() -> Arc<String> { __nm_konst(7102173741504199962u64, "k_strata_kernel_debug_types_UiForm_737d8006_kf534956e", k_strata_kernel_debug_types_UiForm_737d8006_kf534956e__nm_init) }

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010(mut a0: Tstrata_types_UiLiveBinding) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k69b3f362();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kef177f50();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k55149d84();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_10 = k_strata_kernel_debug_array_daa2c553_u(t_9, a0.f_2);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k9994d9bd();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_debug_bool_a84b00b3(a0.f_3);
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kc8dba044();
return __nm_cat(t_15, &*{t_16});
}

fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k55149d84__nm_init() -> Arc<String> {
return Arc::new(String::from(", kinds: "));
}

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k55149d84() -> Arc<String> { __nm_konst(13490205022706269006u64, "k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k55149d84", k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k55149d84__nm_init) }

fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k69b3f362__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiLiveBinding { ")), &*{Arc::new(String::from("screen: "))});
}

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k69b3f362() -> Arc<String> { __nm_konst(3402331489255110403u64, "k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k69b3f362", k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k69b3f362__nm_init) }

fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k9994d9bd__nm_init() -> Arc<String> {
return Arc::new(String::from(", objects: "));
}

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k9994d9bd() -> Arc<String> { __nm_konst(2813068914473387554u64, "k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k9994d9bd", k_strata_kernel_debug_types_UiLiveBinding_9ac97010_k9994d9bd__nm_init) }

fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kc8dba044__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kc8dba044() -> Arc<String> { __nm_konst(17024387866293161518u64, "k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kc8dba044", k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kc8dba044__nm_init) }

fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kef177f50__nm_init() -> Arc<String> {
return Arc::new(String::from(", event: "));
}

pub fn k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kef177f50() -> Arc<String> { __nm_konst(10288727319801149990u64, "k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kef177f50", k_strata_kernel_debug_types_UiLiveBinding_9ac97010_kef177f50__nm_init) }

pub fn k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2(mut a0: Tstrata_types_UiLiveEvent) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiLiveEvent::C0 => {
r_0 = k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_k7c286deb();
}
__nm_Tstrata_types_UiLiveEvent::C1 => {
r_0 = k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_kd09f3e38();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_k7c286deb__nm_init() -> Arc<String> {
return Arc::new(String::from("Notice"));
}

pub fn k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_k7c286deb() -> Arc<String> { __nm_konst(17527371340215477976u64, "k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_k7c286deb", k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_k7c286deb__nm_init) }

fn k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_kd09f3e38__nm_init() -> Arc<String> {
return Arc::new(String::from("SessionEnded"));
}

pub fn k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_kd09f3e38() -> Arc<String> { __nm_konst(13501275155106773527u64, "k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_kd09f3e38", k_strata_kernel_debug_types_UiLiveEvent_f7cb5ca2_kd09f3e38__nm_init) }

pub fn k_strata_kernel_debug_types_UiOption_ff7218c7(mut a0: Tstrata_types_UiOption) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_UiOption_ff7218c7_k7bb79d38();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiOption_ff7218c7_k69428a30();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_str_366768f8(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_UiOption_ff7218c7_k40475d5c();
return __nm_cat(t_6, &*{t_7});
}

fn k_strata_kernel_debug_types_UiOption_ff7218c7_k40475d5c__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiOption_ff7218c7_k40475d5c() -> Arc<String> { __nm_konst(3648439838827500350u64, "k_strata_kernel_debug_types_UiOption_ff7218c7_k40475d5c", k_strata_kernel_debug_types_UiOption_ff7218c7_k40475d5c__nm_init) }

fn k_strata_kernel_debug_types_UiOption_ff7218c7_k69428a30__nm_init() -> Arc<String> {
return Arc::new(String::from(", label: "));
}

pub fn k_strata_kernel_debug_types_UiOption_ff7218c7_k69428a30() -> Arc<String> { __nm_konst(18082233534534750464u64, "k_strata_kernel_debug_types_UiOption_ff7218c7_k69428a30", k_strata_kernel_debug_types_UiOption_ff7218c7_k69428a30__nm_init) }

fn k_strata_kernel_debug_types_UiOption_ff7218c7_k7bb79d38__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiOption { ")), &*{Arc::new(String::from("value: "))});
}

pub fn k_strata_kernel_debug_types_UiOption_ff7218c7_k7bb79d38() -> Arc<String> { __nm_konst(14624252437058727565u64, "k_strata_kernel_debug_types_UiOption_ff7218c7_k7bb79d38", k_strata_kernel_debug_types_UiOption_ff7218c7_k7bb79d38__nm_init) }

pub fn k_strata_kernel_debug_types_UiOutcome_22e4217a(mut a0: Tstrata_types_UiOutcome) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_UiOutcome_22e4217a_k81c3641f();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_2 = k_strata_kernel_debug_option_efd61121_u(t_1, a0.f_0);
t_3 = __nm_cat(t_0, &*{t_2});
t_4 = k_strata_kernel_debug_types_UiOutcome_22e4217a_k39d6e697();
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_7 = k_strata_kernel_debug_option_efd61121_u(t_6, a0.f_1);
t_8 = __nm_cat(t_5, &*{t_7});
t_9 = k_strata_kernel_debug_types_UiOutcome_22e4217a_k3cd96a34();
return __nm_cat(t_8, &*{t_9});
}

fn k_strata_kernel_debug_types_UiOutcome_22e4217a_k39d6e697__nm_init() -> Arc<String> {
return Arc::new(String::from(", navigate: "));
}

pub fn k_strata_kernel_debug_types_UiOutcome_22e4217a_k39d6e697() -> Arc<String> { __nm_konst(835916902506261728u64, "k_strata_kernel_debug_types_UiOutcome_22e4217a_k39d6e697", k_strata_kernel_debug_types_UiOutcome_22e4217a_k39d6e697__nm_init) }

fn k_strata_kernel_debug_types_UiOutcome_22e4217a_k3cd96a34__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiOutcome_22e4217a_k3cd96a34() -> Arc<String> { __nm_konst(11360864960059904302u64, "k_strata_kernel_debug_types_UiOutcome_22e4217a_k3cd96a34", k_strata_kernel_debug_types_UiOutcome_22e4217a_k3cd96a34__nm_init) }

fn k_strata_kernel_debug_types_UiOutcome_22e4217a_k81c3641f__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiOutcome { ")), &*{Arc::new(String::from("toast: "))});
}

pub fn k_strata_kernel_debug_types_UiOutcome_22e4217a_k81c3641f() -> Arc<String> { __nm_konst(13551007394937170556u64, "k_strata_kernel_debug_types_UiOutcome_22e4217a_k81c3641f", k_strata_kernel_debug_types_UiOutcome_22e4217a_k81c3641f__nm_init) }

pub fn k_strata_kernel_debug_types_UiPresentation_6785b2cb(mut a0: Tstrata_types_UiPresentation) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_UiFieldDisplay| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Arc<String>>);
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_UiPresentation_6785b2cb_kaa176207();
t_1 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiPresentation_6785b2cb_k99aaf901();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_38f43224_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_UiPresentation_6785b2cb_kbd9efe6e();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_UiFieldDisplay| -> Arc<String> { k_strata_kernel_debug_types_UiFieldDisplay_cae6408b(_a0) }) as Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Arc<String>>) };
t_12 = k_strata_kernel_debug_map_82f7c0fc_u(t_10, t_11, a0.f_2);
t_13 = __nm_cat(t_9, &*{t_12});
t_14 = k_strata_kernel_debug_types_UiPresentation_6785b2cb_k7ed339a3();
return __nm_cat(t_13, &*{t_14});
}

fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_k7ed339a3__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_k7ed339a3() -> Arc<String> { __nm_konst(7767757928917356761u64, "k_strata_kernel_debug_types_UiPresentation_6785b2cb_k7ed339a3", k_strata_kernel_debug_types_UiPresentation_6785b2cb_k7ed339a3__nm_init) }

fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_k99aaf901__nm_init() -> Arc<String> {
return Arc::new(String::from(", title: "));
}

pub fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_k99aaf901() -> Arc<String> { __nm_konst(3071104381214295860u64, "k_strata_kernel_debug_types_UiPresentation_6785b2cb_k99aaf901", k_strata_kernel_debug_types_UiPresentation_6785b2cb_k99aaf901__nm_init) }

fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_kaa176207__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiPresentation { ")), &*{Arc::new(String::from("object: "))});
}

pub fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_kaa176207() -> Arc<String> { __nm_konst(16004782798902210720u64, "k_strata_kernel_debug_types_UiPresentation_6785b2cb_kaa176207", k_strata_kernel_debug_types_UiPresentation_6785b2cb_kaa176207__nm_init) }

fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_kbd9efe6e__nm_init() -> Arc<String> {
return Arc::new(String::from(", fields: "));
}

pub fn k_strata_kernel_debug_types_UiPresentation_6785b2cb_kbd9efe6e() -> Arc<String> { __nm_konst(6668384975032689937u64, "k_strata_kernel_debug_types_UiPresentation_6785b2cb_kbd9efe6e", k_strata_kernel_debug_types_UiPresentation_6785b2cb_kbd9efe6e__nm_init) }

pub fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec(mut a0: Tstrata_types_UiScreenKind) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiScreenKind::C0 => {
r_0 = k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k516f308d();
}
__nm_Tstrata_types_UiScreenKind::C1 => {
r_0 = k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k7aae020a();
}
__nm_Tstrata_types_UiScreenKind::C2 => {
r_0 = k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_kc86310cf();
}
__nm_Tstrata_types_UiScreenKind::C3 => {
r_0 = k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k3fd3b3de();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k3fd3b3de__nm_init() -> Arc<String> {
return Arc::new(String::from("Settings"));
}

pub fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k3fd3b3de() -> Arc<String> { __nm_konst(18112943916250445189u64, "k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k3fd3b3de", k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k3fd3b3de__nm_init) }

fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k516f308d__nm_init() -> Arc<String> {
return Arc::new(String::from("List"));
}

pub fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k516f308d() -> Arc<String> { __nm_konst(5199073949272788263u64, "k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k516f308d", k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k516f308d__nm_init) }

fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k7aae020a__nm_init() -> Arc<String> {
return Arc::new(String::from("Detail"));
}

pub fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k7aae020a() -> Arc<String> { __nm_konst(6714382840414421977u64, "k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k7aae020a", k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_k7aae020a__nm_init) }

fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_kc86310cf__nm_init() -> Arc<String> {
return Arc::new(String::from("Editor"));
}

pub fn k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_kc86310cf() -> Arc<String> { __nm_konst(9660915455421017103u64, "k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_kc86310cf", k_strata_kernel_debug_types_UiScreenKind_ae5a2fec_kc86310cf__nm_init) }

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4(mut a0: Tstrata_types_UiScreen) -> Arc<String> {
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
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_UiScreen_b28a84f4_k1a88fd29();
t_1 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UiScreen_b28a84f4_kc418c658();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = k_strata_kernel_debug_types_ViewId_5cadff89(a0.f_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_debug_types_UiScreen_b28a84f4_k59aba250();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_debug_types_UiScreen_b28a84f4_ka043f393();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_types_UiScreenKind_ae5a2fec(a0.f_3);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_UiScreen_b28a84f4_k10c31799();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_debug_types_UiAuth_a202f85b(a0.f_4);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_debug_types_UiScreen_b28a84f4_k2e9d60b0();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_22 = k_strata_kernel_debug_array_daa2c553_u(t_21, a0.f_5);
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = k_strata_kernel_debug_types_UiScreen_b28a84f4_kfe162809();
return __nm_cat(t_23, &*{t_24});
}

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k10c31799__nm_init() -> Arc<String> {
return Arc::new(String::from(", auth: "));
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k10c31799() -> Arc<String> { __nm_konst(6264288904625836517u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_k10c31799", k_strata_kernel_debug_types_UiScreen_b28a84f4_k10c31799__nm_init) }

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k1a88fd29__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UiScreen { ")), &*{Arc::new(String::from("route: "))});
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k1a88fd29() -> Arc<String> { __nm_konst(10862081652226687243u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_k1a88fd29", k_strata_kernel_debug_types_UiScreen_b28a84f4_k1a88fd29__nm_init) }

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k2e9d60b0__nm_init() -> Arc<String> {
return Arc::new(String::from(", query: "));
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k2e9d60b0() -> Arc<String> { __nm_konst(10143302151982873471u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_k2e9d60b0", k_strata_kernel_debug_types_UiScreen_b28a84f4_k2e9d60b0__nm_init) }

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k59aba250__nm_init() -> Arc<String> {
return Arc::new(String::from(", title: "));
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_k59aba250() -> Arc<String> { __nm_konst(4197032086939030008u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_k59aba250", k_strata_kernel_debug_types_UiScreen_b28a84f4_k59aba250__nm_init) }

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_ka043f393__nm_init() -> Arc<String> {
return Arc::new(String::from(", kind: "));
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_ka043f393() -> Arc<String> { __nm_konst(7630577169907400523u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_ka043f393", k_strata_kernel_debug_types_UiScreen_b28a84f4_ka043f393__nm_init) }

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_kc418c658__nm_init() -> Arc<String> {
return Arc::new(String::from(", view: "));
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_kc418c658() -> Arc<String> { __nm_konst(13536402067752957828u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_kc418c658", k_strata_kernel_debug_types_UiScreen_b28a84f4_kc418c658__nm_init) }

fn k_strata_kernel_debug_types_UiScreen_b28a84f4_kfe162809__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UiScreen_b28a84f4_kfe162809() -> Arc<String> { __nm_konst(14130630688728868037u64, "k_strata_kernel_debug_types_UiScreen_b28a84f4_kfe162809", k_strata_kernel_debug_types_UiScreen_b28a84f4_kfe162809__nm_init) }

pub fn k_strata_kernel_debug_types_UiWhenRefused_046b46d0(mut a0: Tstrata_types_UiWhenRefused) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiWhenRefused::C0 => {
r_0 = k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k8cbc998e();
}
__nm_Tstrata_types_UiWhenRefused::C1 => {
r_0 = k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k13c7b0f9();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k13c7b0f9__nm_init() -> Arc<String> {
return Arc::new(String::from("Disable"));
}

pub fn k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k13c7b0f9() -> Arc<String> { __nm_konst(7873351424757646895u64, "k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k13c7b0f9", k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k13c7b0f9__nm_init) }

fn k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k8cbc998e__nm_init() -> Arc<String> {
return Arc::new(String::from("Hide"));
}

pub fn k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k8cbc998e() -> Arc<String> { __nm_konst(16153577673923131435u64, "k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k8cbc998e", k_strata_kernel_debug_types_UiWhenRefused_046b46d0_k8cbc998e__nm_init) }

pub fn k_strata_kernel_debug_types_UniqueDef_281bd872(mut a0: Tstrata_types_UniqueDef) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_debug_types_UniqueDef_281bd872_kbde74104();
t_1 = k_strata_kernel_debug_types_ConstraintId_c5fe2f13(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_debug_types_UniqueDef_281bd872_kca8f8838();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_array_fa74faa7_u(t_5, a0.f_1);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_debug_types_UniqueDef_281bd872_kca15e99b();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_debug_str_366768f8(a0.f_2);
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_debug_types_UniqueDef_281bd872_k07c72a8e();
return __nm_cat(t_11, &*{t_12});
}

fn k_strata_kernel_debug_types_UniqueDef_281bd872_k07c72a8e__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_kernel_debug_types_UniqueDef_281bd872_k07c72a8e() -> Arc<String> { __nm_konst(17894567576523303014u64, "k_strata_kernel_debug_types_UniqueDef_281bd872_k07c72a8e", k_strata_kernel_debug_types_UniqueDef_281bd872_k07c72a8e__nm_init) }

fn k_strata_kernel_debug_types_UniqueDef_281bd872_kbde74104__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("UniqueDef { ")), &*{Arc::new(String::from("id: "))});
}

pub fn k_strata_kernel_debug_types_UniqueDef_281bd872_kbde74104() -> Arc<String> { __nm_konst(18405939499094005252u64, "k_strata_kernel_debug_types_UniqueDef_281bd872_kbde74104", k_strata_kernel_debug_types_UniqueDef_281bd872_kbde74104__nm_init) }

fn k_strata_kernel_debug_types_UniqueDef_281bd872_kca15e99b__nm_init() -> Arc<String> {
return Arc::new(String::from(", message: "));
}

pub fn k_strata_kernel_debug_types_UniqueDef_281bd872_kca15e99b() -> Arc<String> { __nm_konst(11010068843433001825u64, "k_strata_kernel_debug_types_UniqueDef_281bd872_kca15e99b", k_strata_kernel_debug_types_UniqueDef_281bd872_kca15e99b__nm_init) }

fn k_strata_kernel_debug_types_UniqueDef_281bd872_kca8f8838__nm_init() -> Arc<String> {
return Arc::new(String::from(", fields: "));
}

pub fn k_strata_kernel_debug_types_UniqueDef_281bd872_kca8f8838() -> Arc<String> { __nm_konst(2431853995342861804u64, "k_strata_kernel_debug_types_UniqueDef_281bd872_kca8f8838", k_strata_kernel_debug_types_UniqueDef_281bd872_kca8f8838__nm_init) }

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

pub fn k_strata_kernel_model_core_tenant_rule_lan_b91a9241(mut a0: Tstrata_types_EvalError) -> Arc<String> {
return a0.f_0;
}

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

